"""Summarize a Slumbot match log (one JSON line per hand, from SlumbotMain).

    python3 trainer/py/slumbot.py trainer/runs/slumbot-deep.jsonl

Prints hands played, the bot's result and Slumbot's baseline (how much better the bot did than
Slumbot would have with the same cards in the same seat), each in milli-big-blinds per hand with a
95% interval, overall and by seat.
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
    base = [h["answers"][-1]["baseline_winnings"] for h in hands if "baseline_winnings" in h["answers"][-1]]
    print("raw     ", summary(won))
    print("baseline", summary(base))
    for pos, name in ((0, "big blind"), (1, "button")):
        seat = [h["winnings"] for h in hands if h["answers"][-1]["client_pos"] == pos]
        print(f"  {name:<9}", summary(seat))


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "trainer/runs/slumbot-deep.jsonl")
