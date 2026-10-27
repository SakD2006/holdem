"""Compares two LBR runs deal by deal (trainer lbr --per-deal FILE, same seed, deals and threads).

    python3 trainer/py/paired.py runs/lbr-a.txt runs/lbr-b.txt

Prints each run's mean and the difference b - a, in milli-big-blinds per hand, with 95% margins.
The deals are the same in both runs, so the difference is far more precise than either mean.
"""
import math
import sys


def stats(xs):
    n = len(xs)
    mean = sum(xs) / n
    var = sum((x - mean) ** 2 for x in xs) / (n - 1)
    return mean * 1000, 1.96 * math.sqrt(var / n) * 1000


def main():
    a = [float(line) for line in open(sys.argv[1]) if line.strip()]
    b = [float(line) for line in open(sys.argv[2]) if line.strip()]
    if len(a) != len(b):
        sys.exit(f"the runs have {len(a)} and {len(b)} deals; they must match")
    for name, xs in ((sys.argv[1], a), (sys.argv[2], b)):
        m, e = stats(xs)
        print(f"{name}: {m:+.0f} ±{e:.0f} mbb/hand")
    m, e = stats([y - x for x, y in zip(a, b)])
    print(f"difference (second - first): {m:+.0f} ±{e:.0f} mbb/hand over {len(a)} deals")


if __name__ == "__main__":
    main()
