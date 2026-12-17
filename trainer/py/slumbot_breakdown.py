"""Where a Slumbot match was won and lost: results by kind of hand, and how each side answers bets.

    python3 py/slumbot_breakdown.py runs/slumbot-deep.jsonl [runs/slumbot-deep.equity.txt]
    python3 py/slumbot_breakdown.py runs/slumbot-deep.jsonl --equity-input runs/slumbot-deep.equity-in.txt

With an equity file (from `trainer equity`), each group also shows the result with the luck of the
cards taken out (slumbot_luck.py). A group's result is where the chips moved, not proof of a leak:
the groups are chosen by the players' actions, and those depend on their cards. The tables of
answers to bets are cleaner: a side that folds much more often than the break-even rate of a bet
(risk / (risk + pot)) can be bluffed for profit, one that folds much less pays off too often.
"""
import math
import sys
from collections import defaultdict

import slumbot_parse as sp
from slumbot_luck import chance_terms

STREETS = ["preflop", "flop", "turn", "river"]


def row(name, xs, total_n, adj=None):
    n = len(xs)
    if n < 2:
        return f"  {name:<34} {n:>6}"
    mbb = [x * 10 for x in xs]
    m = sum(mbb) / n
    sd = math.sqrt(sum((x - m) ** 2 for x in mbb) / (n - 1))
    out = f"  {name:<34} {n:>6} {100 * n / total_n:5.1f}%  raw {m:+8.0f} ±{1.96 * sd / math.sqrt(n):5.0f}"
    if adj is not None:
        a = [x * 10 for x in adj]
        ma = sum(a) / n
        sda = math.sqrt(sum((x - ma) ** 2 for x in a) / (n - 1))
        out += f"  luck-free {ma:+7.0f} ±{1.96 * sda / math.sqrt(n):4.0f}  share of total {ma * n / total_n:+6.1f}"
    return out


def preflop_type(h):
    pre = [a for a in h["actions"] if a["street"] == 0]
    raises = sum(1 for a in pre if a["kind"] == "b")
    if raises == 0:
        return "0 limped or walked"
    return {1: "1 single-raised", 2: "2 three-bet", 3: "3 four-bet"}.get(raises, "4 five-bet or more")


def ending(h):
    st = STREETS[min(h["street_reached"], 3)]
    if h["folder"] == "us":
        return f"{st}: we folded"
    if h["folder"] == "slumbot":
        return f"{st}: Slumbot folded"
    return "showdown" + (" (all-in)" if max(h["committed"]) >= sp.STACK else "")


def bucket(f, all_in):
    if all_in:
        return "all-in"
    for hi, name in ((0.4, "<0.4 pot"), (0.75, "0.4-0.75"), (1.25, "0.75-1.25"), (2.5, "1.25-2.5")):
        if f < hi:
            return name
    return ">2.5 pot"


def answers(hands, bettor):
    """How the other side answered the bets and raises of `bettor`, by round and size."""
    table = defaultdict(lambda: [0, 0, 0, 0, 0.0])  # fold, call, raise, n, sum of break-even
    for h in hands:
        acts = h["actions"]
        for i, a in enumerate(acts):
            if a["who"] != bettor or a["kind"] != "b" or i + 1 >= len(acts):
                continue
            nxt = acts[i + 1]
            add = a["add"]  # chips the bettor put in with this bet
            key = (a["street"], bucket(add / a["pot"], a["all_in"]))
            t = table[key]
            t[{"f": 0, "c": 1, "b": 2}[nxt["kind"]]] += 1
            t[3] += 1
            t[4] += add / (add + a["pot"])
    return table


def print_answers(table, title):
    print(f"\n{title}")
    print(f"  {'round':<8} {'size':<10} {'n':>6} {'fold':>6} {'call':>6} {'raise':>6} {'break-even fold':>16}")
    order = ["<0.4 pot", "0.4-0.75", "0.75-1.25", "1.25-2.5", ">2.5 pot", "all-in"]
    for st in range(4):
        for b in order:
            t = table.get((st, b))
            if not t or t[3] < 30:
                continue
            n = t[3]
            print(f"  {STREETS[st]:<8} {b:<10} {n:>6} {100 * t[0] / n:5.0f}% {100 * t[1] / n:5.0f}% "
                  f"{100 * t[2] / n:5.0f}% {100 * t[4] / n:15.0f}%")


def main(args):
    log = args[0]
    if "--equity-input" in args:
        out = args[args.index("--equity-input") + 1]
        with open(out, "w") as f:
            for h in sp.read(log):
                f.write(" ".join(h["ours"] + h["theirs"] + h["board"]) + "\n")
        print(f"wrote {out}; now run: cargo run --release -- equity --in {out} --out <equity file>")
        return
    hands = sp.read(log)
    adj = None
    if len(args) > 1:
        eqs = [[float(x) for x in line.split()] for line in open(args[1]) if line.strip()]
        adj = [h["winnings"] - sum(chance_terms(h, e)) for h, e in zip(hands, eqs)]
    n = len(hands)

    def group(title, key):
        print(f"\n{title}")
        groups = defaultdict(list)
        for i, h in enumerate(hands):
            groups[key(h)].append(i)
        for k in sorted(groups):
            idx = groups[k]
            print(row(k, [hands[i]["winnings"] for i in idx], n, [adj[i] for i in idx] if adj else None))

    print(row("all hands", [h["winnings"] for h in hands], n, adj))
    group("By seat", lambda h: h["seat"])
    group("By preflop raises", preflop_type)
    group("By preflop raises and seat", lambda h: f"{preflop_type(h)[2:]}, {h['seat']}")
    group("By how the hand ended", ending)
    group("By Slumbot's bet sizes (any bet off our tree?)", off_tree_label)

    s_bets = [a for h in hands for a in h["actions"] if a["who"] == "slumbot" and a["kind"] == "b"]
    print("\nSlumbot's bets and raises off our deep tree, by round:")
    for st in range(4):
        b = [a for a in s_bets if a["street"] == st]
        off = sum(1 for a in b if not a["on_tree"])
        if b:
            print(f"  {STREETS[st]:<8} {off:>6} of {len(b):>6} ({100 * off / len(b):.0f}%)")
    pre_sizes = defaultdict(int)
    for h in hands:
        acts = [a for a in h["actions"] if a["street"] == 0]
        if h["seat"] == "big blind" and acts and acts[0]["kind"] == "b":
            pre_sizes[acts[0]["to"]] += 1
    print("Slumbot's opening raises (button), raise-to in big blinds:",
          ", ".join(f"{k / 100:g}: {v}" for k, v in sorted(pre_sizes.items(), key=lambda kv: -kv[1])[:8]))

    print_answers(answers(hands, "slumbot"), "How WE answer Slumbot's bets and raises")
    print_answers(answers(hands, "us"), "How SLUMBOT answers our bets and raises")


def off_tree_label(h):
    off = [a for a in h["actions"] if a["who"] == "slumbot" and a["kind"] == "b" and not a["on_tree"]]
    if not off:
        return "all on tree (or no bets)"
    return f"first off-tree bet: {STREETS[off[0]['street']]}"


if __name__ == "__main__":
    main(sys.argv[1:] or ["runs/slumbot-deep.jsonl"])
