#!/bin/sh
# Checklist S3: LBR after the flop against the blueprint with safe turn search (Maxmargin) and river
# search, on the same 20,000 deals as lbr-turn.sh (Table tab:turn), compared deal by deal with the
# unsafe turn search and with river search alone. About 5 hours on 12 cores.
cd "$(dirname "$0")/../../../trainer"
cargo build --release -q
B="--abstraction runs/abstraction-h200.bin --blueprint runs/bp-h200-60000000.bin --deals 20000 --seed 1 --threads 12 --resolve-river 200"
./target/release/trainer lbr $B --resolve-turn 100 --safe-turn yes --per-deal runs/lbr-turn-100-safe.txt
echo "--- safe turn against unsafe turn"
python3 py/paired.py runs/lbr-turn-100.txt runs/lbr-turn-100-safe.txt
echo "--- safe turn against river search alone"
python3 py/paired.py runs/lbr-turn-0.txt runs/lbr-turn-100-safe.txt
