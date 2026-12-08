#!/bin/sh
# Table "LBR with river buckets and with river re-solving". The "Buckets" columns are rows of
# lbr-streets.sh. The "Re-solved" columns: LBR against the blueprint re-solving the river (200
# iterations), deviating on the river only or on every round after the flop, 50,000 deals (100,000
# hands), seed 9. Made with the code of commit 650af3f; later commits changed how LBR draws its deals,
# so a rerun agrees within the margins, not to the digit. About 1 hour on 12 cores (needs
# lbr-streets.sh's blueprints). Output: trainer/runs/lbr-resolve.txt.
#
# The starred value, 332 ±58 after the flop at 60 million iterations, pools four runs by inverse
# variance: 243 ±97 (seed 9, old code: the run this script repeats), 325 ±98 (seed 9, today's code),
# 395 ±154 (seed 1, 20,000 deals, old code) and 513 ±154 (seed 1, today's code: lbr-turn.sh's
# lbr-turn-0.txt). The last lines below redo the pooling.
set -e
cd "$(dirname "$0")/../../../trainer"
cargo build --release -q
T=./target/release/trainer
for n in 60000000 2000000; do
  for streets in river flop,turn,river; do
    r=$($T lbr --abstraction runs/abstraction-h200.bin --blueprint runs/bp-h200-$n.bin --deals 50000 --seed 9 \
        --streets $streets --resolve-river 200 | grep LBR)
    echo "h200 $n iterations, LBR on $streets, river re-solved: $r"
  done
done | tee runs/lbr-resolve.txt
python3 -c "
runs = [(243, 97), (325, 98), (395, 154), (513, 154)]
w = [1 / (m / 1.96) ** 2 for _, m in runs]
mean = sum(v * x for (v, _), x in zip(runs, w)) / sum(w)
print(f'pooled: {mean:.0f} +-{1.96 * sum(w) ** -0.5:.0f} mbb/hand')
" | tee -a runs/lbr-resolve.txt
