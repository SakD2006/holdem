"""Summarize a Slumbot match log (one JSON line per hand, from SlumbotMain).

    python3 trainer/py/slumbot.py trainer/runs/slumbot-deep.jsonl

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


def main(path):
    hands = [json.loads(line) for line in open(path) if line.strip()]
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
    main(sys.argv[1] if len(sys.argv) > 1 else "trainer/runs/slumbot-deep.jsonl")
