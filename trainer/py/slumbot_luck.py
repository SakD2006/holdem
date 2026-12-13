"""Takes the luck of the cards out of a Slumbot match: the chance terms of AIVAT (Burch et al. 2018).

    cargo run --release -- equity --in runs/slumbot-deep.equity-in.txt --out runs/slumbot-deep.equity.txt
    python3 py/slumbot_luck.py runs/slumbot-deep.jsonl runs/slumbot-deep.equity.txt

(slumbot_breakdown.py writes the equity input; see there.)

Value of a hand at any point: what we would win if it were checked down from there, that is our
equity times the pot minus what we put in. Both players' cards are known after every hand, since
Slumbot reports its own. When cards fall, the change in that value is luck:

  deal:        150 * (equity before the flop - 1/2)
  each round:  2c * (equity after the cards - equity before), c = chips each player had in

Each term has expectation zero whatever either player does: the deal gives each seat a hand of
equity 1/2 on average, and the equity is a martingale over the cards still to come. So the result
minus these terms has the same expectation as the result and, if the terms track the luck, a
smaller variance. AIVAT also corrects our own actions with our agent's action probabilities;
those terms are not included here (they need the agent replayed on every decision).

Slumbot's own baseline (its result with our cards against itself) is a second zero-mean term; the
two can be combined, with the weight on the baseline fitted on one half of the hands and applied
to the other (cross-fitting, so the fit does not bias the result).
"""
import math
import sys

import slumbot_parse as sp


def stats(xs):
    n = len(xs)
    mean = sum(xs) / n
    var = sum((x - mean) ** 2 for x in xs) / (n - 1)
    return mean, 1.96 * math.sqrt(var / n), var


def fmt(xs, base_var=None):
    m, h, v = stats([x * 10 for x in xs])  # chips at a big blind of 100 -> mbb
    extra = f"   variance {100 * (1 - v / base_var):+.0f}% vs raw" if base_var else ""
    return f"{m:+7.1f} ± {h:5.1f} mbb/hand{extra}"


def chance_terms(hand, eq):
    """The luck terms of one hand, in chips: [deal, flop, turn, river] (those that happened)."""
    terms = [150 * (eq[0] - 0.5)]
    for k, c in enumerate(hand["chance_pots"]):
        terms.append(2 * c * (eq[k + 1] - eq[k]))
    return terms


def beta(xs, ys):
    """Least-squares slope of xs on ys."""
    mx, my = sum(xs) / len(xs), sum(ys) / len(ys)
    return sum((x - mx) * (y - my) for x, y in zip(xs, ys)) / sum((y - my) ** 2 for y in ys)


def estimates(hands, equities):
    raw, base, luck = [], [], []
    for h, eq in zip(hands, equities):
        assert len(eq) == 1 + len(h["chance_pots"]), h["hand"]
        raw.append(h["winnings"])
        base.append(h["baseline"])
        luck.append(sum(chance_terms(h, eq)))
    chance = [r - l for r, l in zip(raw, luck)]
    # Cross-fitted weight on Slumbot's baseline, on top of the chance terms.
    combined = [0.0] * len(raw)
    halves = [range(0, len(raw), 2), range(1, len(raw), 2)]
    betas = []
    for fit, apply in ((halves[0], halves[1]), (halves[1], halves[0])):
        b = beta([chance[i] for i in fit], [base[i] for i in fit])
        betas.append(b)
        for i in apply:
            combined[i] = chance[i] - b * base[i]
    return {
        "raw": raw,
        "baseline-adjusted (raw - Slumbot baseline)": [r - b for r, b in zip(raw, base)],
        "chance terms (AIVAT, chance only)": chance,
        "chance terms + fitted baseline": combined,
    }, luck, betas


def main(log, equity_path):
    hands = sp.read(log)
    equities = [[float(x) for x in line.split()] for line in open(equity_path) if line.strip()]
    assert len(equities) == len(hands)
    ests, luck, betas = estimates(hands, equities)
    raw_var = stats([x * 10 for x in ests["raw"]])[2]
    print(f"{len(hands)} hands")
    for name, xs in ests.items():
        print(f"  {name:<44} {fmt(xs, None if name == 'raw' else raw_var)}")
    print(f"  baseline weights fitted on each half: {betas[0]:.2f}, {betas[1]:.2f}")
    print("Check: the luck terms must average zero (within their interval):")
    print(f"  sum of luck terms                            {fmt(luck)}")
    by_term = [[] for _ in range(4)]
    for h, eq in zip(hands, equities):
        for k, t in enumerate(chance_terms(h, eq)):
            by_term[k].append(t)
    for k, name in enumerate(["deal", "flop", "turn", "river"]):
        # Per hand of the match (zero where the round was not reached), so they add up.
        xs = by_term[k] + [0.0] * (len(hands) - len(by_term[k]))
        print(f"  {name:<44} {fmt(xs)}")
    print("By seat:")
    for seat in ("big blind", "button"):
        idx = [i for i, h in enumerate(hands) if h["seat"] == seat]
        for name in ("raw", "chance terms (AIVAT, chance only)"):
            print(f"  {seat:<10} {name:<33} {fmt([ests[name][i] for i in idx])}")


if __name__ == "__main__":
    main(*(sys.argv[1:3] if len(sys.argv) > 2 else ("runs/slumbot-deep.jsonl", "runs/slumbot-deep.equity.txt")))
