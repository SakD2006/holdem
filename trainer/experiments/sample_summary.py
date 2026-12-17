"""Summary of `trainer sample-check`: per plan, mean time, exploitability (% of pot) and distance,
and the difference from a baseline plan on the same situations (95% margin) in exploitability and
in distance. A network's plans (0 rivers) have no exploitability: nan.
    python3 experiments/sample_summary.py runs/sample-check.txt [48x100]"""
import sys
from collections import defaultdict
from statistics import mean, stdev
base = sys.argv[2] if len(sys.argv) > 2 else "48x100"
rows = defaultdict(dict)
for line in open(sys.argv[1]).readlines()[1:]:
    i, _, r, n, *v = line.split()
    rows[f"{r}x{n}"][int(i)] = [float(x) for x in v]
def difference(d, column, scale):
    diff = [scale * (v[column] - rows[base][i][column]) for i, v in d.items()]
    if any(x != x for x in diff):
        return "nan"
    return f"{mean(diff):+.3f} ±{1.96 * stdev(diff) / len(diff) ** 0.5:.3f}"


print(f"{'plan':>9} {'n':>4} {'seconds':>8} {'expl. %pot':>10} {'distance':>8}   "
      f"{'expl. - ' + base:>16} {'distance - ' + base:>18}")
for plan, d in rows.items():
    print(f"{plan:>9} {len(d):4} {mean(v[0] for v in d.values()):8.2f} "
          f"{100 * mean(v[1] for v in d.values()):10.3f} {mean(v[2] for v in d.values()):8.4f}   "
          f"{difference(d, 1, 100):>16} {difference(d, 2, 1):>18}")
