#!/bin/sh
# Finer card abstraction: 500 buckets on the flop, turn and river (against 200), deep tree.
# 1. Build the 500-bucket abstraction (histogram k-means, river by strength, as for h200).
# 2. Train the deep blueprint on it, 300 million iterations (about 2.5 infosets' worth of the
#    60 million that bp-deep.bin had at 200 buckets), table of 2^25 slots (~4.3 GB).
# 3. LBR after the flop, river re-solved, on the same 100,000 deals (seed 1, 12 threads) as
#    runs/lbr-pf-deep.txt, so the difference from the 200-bucket blueprint is paired deal by deal.
# Output: runs/buckets-500.txt (summary). Runs from a frozen copy of the binary
# (runs/trainer-b500) so source edits during the run do not change it.
set -e
cd "$(dirname "$0")/.."
cargo build --release -q
cp target/release/trainer runs/trainer-b500
T=./runs/trainer-b500
A=runs/abstraction-h500.bin
OUT=runs/buckets-500.txt
echo "started $(date)" > $OUT
[ -f $A ] || $T abstraction --out $A --buckets 500 2>&1 | tee runs/abstraction-h500.log
echo "abstraction built $(date)" >> $OUT
[ -f runs/bp-deep-h500.bin ] || $T holdem --abstraction $A --tree deep --iterations 300000000 \
    --table-bits 25 --seed 1 --save runs/bp-deep-h500.bin | tee runs/train-deep-h500.txt
tail -1 runs/train-deep-h500.txt >> $OUT
echo "trained $(date)" >> $OUT
$T lbr --abstraction $A --blueprint runs/bp-deep-h500.bin --deals 100000 --seed 1 --threads 12 \
    --streets flop,turn,river --resolve-river 200 --per-deal runs/lbr-pf-deep-h500.txt | tail -1 >> $OUT
echo "LBR after the flop (river re-solved), 500 buckets minus 200 buckets:" >> $OUT
python3 py/paired.py runs/lbr-pf-deep.txt runs/lbr-pf-deep-h500.txt >> $OUT
echo "finished $(date)" >> $OUT
