#!/bin/sh
# Turn solves that visit a few river cards an iteration against all 48: exploitability inside the
# subgame, distance from a 600-iteration exact solve, and time. 100 situations (those of net-check,
# seed 7), one thread a solve; then 12 situations with 12 threads a solve, for time as in play.
set -e
cd "$(dirname "$0")/.."
A="--abstraction runs/abstraction-h500.bin --reference 600"
runs/trainer-sc sample-check $A --samples 100 \
  --plans 48x50,48x100,48x200,24x200,12x200,12x300,12x400,6x400,6x800,4x1200 > runs/sample-check.txt
runs/trainer-sc sample-check $A --samples 12 --jobs 1 --threads 12 \
  --plans 48x50,48x100,24x200,12x200,12x300,12x400,6x800 > runs/sample-check-12t.txt
python3 experiments/sample_summary.py runs/sample-check.txt
python3 experiments/sample_summary.py runs/sample-check-12t.txt
