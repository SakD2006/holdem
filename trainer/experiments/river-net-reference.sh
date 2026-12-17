#!/bin/sh
# The river network against exact turn solving, both measured from a 600-iteration exact solve.
# net-check's 200-iteration reference continues its own 100-iteration exact run, so it flatters
# exact solving. Same 100 situations (seed 7).
cd "$(dirname "$0")/.."
runs/trainer-sn sample-check --abstraction runs/abstraction-h500.bin --net runs/river-net-60k.bin \
  --samples 100 --reference 600 --plans 48x100,0x100,0x200,0x400 > runs/net-reference.txt
python3 experiments/sample_summary.py runs/net-reference.txt
