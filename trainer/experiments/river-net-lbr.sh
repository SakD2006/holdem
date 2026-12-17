#!/bin/sh
# River-value network, stage 1 check: LBR after the flop against the 200 bb h500 blueprint with
# turn search (100 iterations) and river re-solving (200), on the same 20,000 deals, first with
# exact river solving under the turn search, then with the river network (runs/river-net.bin,
# trained by py/value_net.py on runs/rv-0.bin) at the end of the turn. Compared deal by deal.
cd "$(dirname "$0")/.."
B="--abstraction runs/abstraction-h500.bin --blueprint runs/bp-deep-h500.bin --deals 20000 --seed 1 --threads 12 --resolve-river 200 --resolve-turn 100"
/usr/bin/time -p runs/trainer-vn lbr $B --turn-net runs/river-net.bin --per-deal runs/lbr-rnet-net.txt > runs/lbr-rnet-net.out 2>&1
/usr/bin/time -p runs/trainer-vn lbr $B --per-deal runs/lbr-rnet-exact.txt > runs/lbr-rnet-exact.out 2>&1
python3 py/paired.py runs/lbr-rnet-exact.txt runs/lbr-rnet-net.txt
