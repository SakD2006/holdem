# Where each table and figure comes from

Run from the repository root unless a line says otherwise. Results files land in `trainer/runs/`
(not in git). Rows marked **no script yet** were produced with commands recorded in the commit that
added the table; checklist item F2 is to turn each into a script here.

| Paper item | Source |
|---|---|
| Table 1 (positioning), Table 2 (notation) | literature; no computation |
| Table 3 (training speed) | `trainer holdem` runs at each thread count; **no script yet** |
| Table 4 (checks against published values) | `(cd trainer && cargo test --release)` |
| Fig. 2 (Leduc exploitability) | `python3 trainer/py/compare.py --game leduc --iterations 5000` |
| Table 5, Fig. 3 (LBR by round, 2/20/60 million iterations) | `trainer holdem ... --save runs/bp-h200-N.bin`, then `trainer lbr --by-street yes`; **no script yet** |
| Table 6 (river buckets vs river re-solving) | `trainer lbr --resolve-river 200`; **no script yet** |
| Table 7 (what a wrong belief gives away, safe re-solving) | `trainer` turn-solver experiment; **no script yet** |
| Table 8 (turn search, paired deals) | `experiments/lbr-turn.sh`, then `python3 trainer/py/paired.py` |
| Table 8 safe rows, Section "Safe re-solving" LBR | `experiments/lbr-safe-turn.sh` → `lbr-safe-turn.txt` (needs `lbr-turn.sh`'s per-deal files) |
| Section "Bet sizes off the tree" | `experiments/arena-sizer.sh` → `arena-sizer.txt` |
| Table 9 (100 vs 200 big blinds) | `experiments/train-deep.sh` → `train-deep.txt` |
| Table 10, Fig. 4 (Slumbot) | `experiments/slumbot-long.sh` (outside traffic: authors' approval), then `python3 trainer/py/slumbot.py trainer/runs/slumbot-deep.jsonl --curve docs/paper-access/figures/slumbot.dat` and rebuild `figures/slumbot.tex` |
| Table 11 (compute) | `DecisionTimeMain` (command in `CLAUDE.md`), timings of `train-deep.sh` and the abstraction build |
| Tables 12, 13 (adaptation, cap and dead zone) | `ArenaMain` with `--bots blueprint,X` and `blueprint-adaptive,X`, seed 1; **no script yet** |
| Table 14 (LBR against the adaptive agent) | `experiments/lbr-adaptive.sh` → `lbr-adaptive.txt` |
