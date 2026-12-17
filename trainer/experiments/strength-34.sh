#!/bin/sh
# Steps 3 and 4 toward a stronger Expert bot (200 big blinds, the Slumbot configuration).
# 3: train the deep blueprint ten times longer (600 million iterations against 60 million) and
#    compare it with bp-deep.bin by LBR after the flop, river re-solved, deal by deal; plus a duel.
# 4: river search with 500 iterations against 200, LBR on the river only, deal by deal.
# Everything on the same 100,000 deals (seed 1, 12 threads), so differences are paired.
# Output: runs/strength-34.txt (summary) and runs/lbr-*.txt (per-deal files). About 4.5 hours.
set -e
cd "$(dirname "$0")/.."
cargo build --release -q
T=./target/release/trainer
A=runs/abstraction-h200.bin
OUT=runs/strength-34.txt
echo "started $(date)" > $OUT
[ -f runs/bp-deep-600m.bin ] || $T holdem --abstraction $A --tree deep --iterations 600000000 \
    --table-bits 24 --seed 1 --save runs/bp-deep-600m.bin | tee runs/train-deep-600m.txt
tail -1 runs/train-deep-600m.txt >> $OUT
for bp in deep deep-600m; do
  $T lbr --abstraction $A --blueprint runs/bp-$bp.bin --deals 100000 --seed 1 --threads 12 \
      --streets flop,turn,river --resolve-river 200 --per-deal runs/lbr-pf-$bp.txt | tail -1 >> $OUT
done
echo "step 3, LBR after the flop (river re-solved), 600m minus 60m:" >> $OUT
python3 py/paired.py runs/lbr-pf-deep.txt runs/lbr-pf-deep-600m.txt >> $OUT
echo "step 3, duel (blueprints only, no search) 600m against 60m:" >> $OUT
$T duel --abstraction $A --a runs/bp-deep-600m.bin --b runs/bp-deep.bin --deals 200000 --seed 1 | tail -2 >> $OUT
for it in 200 500; do
  $T lbr --abstraction $A --blueprint runs/bp-deep.bin --deals 100000 --seed 1 --threads 12 \
      --streets river --resolve-river $it --per-deal runs/lbr-river-$it.txt | tail -1 >> $OUT
done
echo "step 4, LBR on the river, 500 minus 200 re-solving iterations:" >> $OUT
python3 py/paired.py runs/lbr-river-200.txt runs/lbr-river-500.txt >> $OUT
echo "finished $(date)" >> $OUT
