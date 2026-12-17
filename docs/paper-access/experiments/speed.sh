#!/bin/sh
# Table "Training speed": iterations a second of the trainer on heads-up NLHE with 50 buckets per
# round, on one core and on all twelve. Only the last row of the table can be measured with today's
# code; the first row is commit b54c04a (first implementation, one core), and the steps between were
# made inside commit bcac35b. Speed depends on the machine: the paper's values are an Apple M3 Pro.
# About 3 minutes.
set -e
cd "$(dirname "$0")/../../../trainer"
cargo build --release -q
[ -f runs/abstraction-50.bin ] || ./target/release/trainer abstraction --out runs/abstraction-50.bin --buckets 50
for threads in 1 12; do
  n=$([ "$threads" = 1 ] && echo 2000000 || echo 20000000)
  echo "== $threads thread(s), $n iterations (iter/s is the third column of the last line)"
  ./target/release/trainer holdem --abstraction runs/abstraction-50.bin --iterations $n --points 1 \
    --deals 10 --lbr-deals 10 --threads $threads | tail -1
done
