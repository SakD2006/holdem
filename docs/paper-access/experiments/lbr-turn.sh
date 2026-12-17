#!/bin/sh
# Checklist S2: LBR after the flop against the blueprint with river search, then with turn and
# river search, on the same 20,000 deals (per-deal results, compared with trainer/py/paired.py).
# About 4 hours on 12 cores.
cd "$(dirname "$0")/../../../trainer"
B="--abstraction runs/abstraction-h200.bin --blueprint runs/bp-h200-60000000.bin --deals 20000 --seed 1 --threads 12 --resolve-river 200"
./target/release/trainer lbr $B --per-deal runs/lbr-turn-0.txt
./target/release/trainer lbr $B --resolve-turn 100 --per-deal runs/lbr-turn-100.txt
python3 py/paired.py runs/lbr-turn-0.txt runs/lbr-turn-100.txt
