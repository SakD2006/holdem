#!/bin/sh
# Table "LBR by the round on which LBR may deviate" and Fig. "What each betting round gives away":
# the 200-bucket histogram abstraction trained for 2, 20 and 60 million iterations, each measured by
# LBR on the flop, turn, river and all three, 100,000 deals, seed 9. The blueprints are also the
# ones every later table uses (bp-h200-60000000.bin above all). The table was made with the code of
# commit 70acb24; later commits changed how LBR draws its deals, so a rerun agrees within the
# margins, not to the digit. About 1 hour on 12 cores. Output: trainer/runs/lbr-streets.txt.
set -e
cd "$(dirname "$0")/../../../trainer"
cargo build --release -q
T=./target/release/trainer
[ -f runs/abstraction-h200.bin ] || $T abstraction --out runs/abstraction-h200.bin --buckets 200 --method histogram
for n in 2000000 20000000 60000000; do
  [ -f runs/bp-h200-$n.bin ] || $T holdem --abstraction runs/abstraction-h200.bin --iterations $n --points 1 \
    --deals 10 --lbr-deals 10 --table-bits 23 --save runs/bp-h200-$n.bin > runs/train-h200-$n.log 2>&1
  echo "== h200, $n iterations"
  $T lbr --abstraction runs/abstraction-h200.bin --blueprint runs/bp-h200-$n.bin --deals 100000 --seed 9 --by-street yes
done | tee runs/lbr-streets.txt
