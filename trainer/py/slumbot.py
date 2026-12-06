"""Summarize a Slumbot match log (one JSON line per hand, from SlumbotMain).

    python3 trainer/py/slumbot.py trainer/runs/slumbot-deep.jsonl [--curve figures/slumbot.dat]

Prints the bot's result, Slumbot's baseline and the luck-adjusted result, each in milli-big-blinds
per hand with a 95% interval, overall and by seat.

`baseline_winnings` is what Slumbot itself won playing the bot's cards in the bot's seat against
itself, not a luck-adjusted result: it has the same spread as the bot's winnings and is correlated
with them (about 0.6 to 0.7 in our logs). Subtracting it, hand by hand, removes part of the luck of
the cards: winnings - baseline_winnings is the luck-adjusted result.
"""
import json
import math
import sys


def summary(chips):
    n = len(chips)
    if n < 2:
        return f"{n} hands"
    mbb = [c * 10 for c in chips]  # chips at a big blind of 100 -> mbb
    mean = sum(mbb) / n
    sd = math.sqrt(sum((x - mean) ** 2 for x in mbb) / (n - 1))
    return f"{mean:+.0f} ± {1.96 * sd / math.sqrt(n):.0f} mbb/hand over {n} hands"


def curve(hands, out, step=250):
    """Running means (mbb/hand) and the 95% half-width of the adjusted one, every `step` hands."""
    with open(out, "w") as f:
        f.write("hands raw adjusted margin\n")
        n = s_raw = s_adj = q_adj = 0
        for h in hands:
            last = h["answers"][-1]
            if "baseline_winnings" not in last:
                continue
            raw = h["winnings"] * 10
            adj = (h["winnings"] - last["baseline_winnings"]) * 10
            n += 1
            s_raw += raw
            s_adj += adj
            q_adj += adj * adj
            if n % step == 0 and n >= 1000:
                mean = s_adj / n
                sd = math.sqrt(max(0.0, (q_adj - n * mean * mean) / (n - 1)))
                f.write(f"{n} {s_raw / n:.1f} {mean:.1f} {1.96 * sd / math.sqrt(n):.1f}\n")


def main(path, curve_out=None):
    hands = [json.loads(line) for line in open(path) if line.strip()]
    if curve_out:
        curve(hands, curve_out)
    won = [h["winnings"] for h in hands]
    paired = [h for h in hands if "baseline_winnings" in h["answers"][-1]]
    base = [h["answers"][-1]["baseline_winnings"] for h in paired]
    adjusted = [h["winnings"] - h["answers"][-1]["baseline_winnings"] for h in paired]
    print("raw          ", summary(won))
    print("Slumbot alone", summary(base), "(Slumbot's own result with the bot's cards)")
    print("luck-adjusted", summary(adjusted), "(raw minus Slumbot alone, hand by hand)")
    for pos, name in ((0, "big blind"), (1, "button")):
        seat = [h for h in paired if h["answers"][-1]["client_pos"] == pos]
        print(f"  {name:<9} raw", summary([h["winnings"] for h in seat]),
              "| adjusted", summary([h["winnings"] - h["answers"][-1]["baseline_winnings"] for h in seat]))


if __name__ == "__main__":
    args = sys.argv[1:]
    out = None
    if "--curve" in args:
        i = args.index("--curve")
        out = args[i + 1]
        del args[i:i + 2]
    main(args[0] if args else "trainer/runs/slumbot-deep.jsonl", out)
