#!/bin/sh
# Table "LBR at 100 and 200 big blinds", 100-big-blind column: the 100 bb blueprint (200 histogram
# buckets, 6x10^7 iterations) measured exactly like the 200 bb column of train-deep.sh: LBR by street
# with river re-solving (200 iterations), 100,000 deals, seed 1. Earlier drafts filled the Flop and
# Turn cells from Table "streets" (no re-solving); this run replaces them. About 2.5 hours on 12 cores.
# Output: trainer/runs/lbr-deep100.txt.
set -e
cd "$(dirname "$0")/../../../trainer"
cargo run --release -q -- lbr --abstraction runs/abstraction-h200.bin --blueprint runs/bp-h200-60000000.bin \
  --by-street yes --resolve-river 200 --deals 100000 --seed 1 | tee runs/lbr-deep100.txt
