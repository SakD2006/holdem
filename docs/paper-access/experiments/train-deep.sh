#!/bin/sh
# S7: a 200 big blind blueprint on the deep tree (opens to 2, 2.5, 3 and 4 bb; 3-bets of 1 and 1.5
# pots), the 200-bucket abstraction, then LBR by street with river re-solving. The deep tree has more
# information sets than the shallow one, hence the larger table (2^24 slots, about 2.1 GB).
set -e
cd "$(dirname "$0")/../../../trainer"
cargo run --release -- holdem --abstraction runs/abstraction-h200.bin --tree deep \
  --iterations 60000000 --table-bits 24 --seed 1 --save runs/bp-deep.bin | tee runs/train-deep.txt
cargo run --release -- lbr --abstraction runs/abstraction-h200.bin --blueprint runs/bp-deep.bin \
  --by-street yes --resolve-river 200 --deals 100000 --seed 1 | tee runs/lbr-deep.txt
