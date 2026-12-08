# Where each table and figure comes from

Run from the repository root unless a line says otherwise. Results files land in `trainer/runs/`
(not in git). Every table and figure with a computed result has a script. Several results were made
with older code; each script's header names the commit, and a rerun with today's code agrees within
the margins, not always to the digit.

| Paper item | Source |
|---|---|
| Table 1 (positioning), Table 2 (notation) | literature; no computation |
| Table 3 (training speed) | `experiments/speed.sh` (last row; earlier rows are older commits, named in the script) |
| Table 4 (checks against published values) | `(cd trainer && cargo test --release)` |
| Fig. 2 (Leduc exploitability) | `python3 trainer/py/compare.py --game leduc --iterations 5000` |
| Table 5, Fig. 3 (LBR by round, 2/20/60 million iterations) | `experiments/lbr-streets.sh` → `lbr-streets.txt` (also trains the blueprints the later tables use) |
| Table 6 (river buckets vs river re-solving) | `experiments/lbr-resolve.sh` → `lbr-resolve.txt` (bucket columns from `lbr-streets.sh`; also redoes the pooled 332 ±58) |
| Table 7 (what a wrong belief gives away, safe re-solving) | `experiments/safe-belief.sh` (reproduces the table exactly) |
| Table 8 (turn search, paired deals) | `experiments/lbr-turn.sh`, then `python3 trainer/py/paired.py` |
| Table 8 safe rows, Section "Safe re-solving" LBR | `experiments/lbr-safe-turn.sh` → `lbr-safe-turn.txt` (needs `lbr-turn.sh`'s per-deal files) |
| Section "Bet sizes off the tree" | `experiments/arena-sizer.sh` → `arena-sizer.txt` |
| Table 9 (100 vs 200 big blinds) | `experiments/train-deep.sh` → `train-deep.txt` |
| Table 10, Fig. 4 (Slumbot) | `experiments/slumbot-long.sh` (outside traffic: authors' approval), then `python3 trainer/py/slumbot.py trainer/runs/slumbot-deep.jsonl --curve docs/paper-access/figures/slumbot.dat` and rebuild `figures/slumbot.tex` |
| Table 11 (compute) | `DecisionTimeMain` (command in `CLAUDE.md`), timings of `train-deep.sh` and the abstraction build |
| Tables 12, 13 (adaptation, cap and dead zone) | `experiments/arena-adapt.sh` → `arena-adapt.txt` (seed 21; compiles Java, so not during a Slumbot match) |
| Table 14 (LBR against the adaptive agent) | `experiments/lbr-adaptive.sh` → `lbr-adaptive.txt` |
