#!/bin/sh
# Held-out check of the adaptation settings: the cap (0.6) and dead zone (0.1) were chosen on seed 21
# (arena-adapt.sh). This reruns the chosen setting, plain and adaptive, against every opponent on
# fresh seeds (22 and 23), 20,000 hands per match (Hard also 60,000), same code as arena-adapt.sh.
# Output: trainer/runs/arena-adapt-fresh.txt, lines "seed opponent bot hands result margin".
cd "$(dirname "$0")/../../.."
T=trainer/runs
OUT=$T/arena-adapt-fresh.txt
match() { # seed bot opponent hands
  r=$(./mvnw -q -pl poker-ai -am compile exec:java -Dexec.args="--hands $4 --bots $2,$3 \
      --abstraction $T/abstraction-h200.bin --blueprint $T/bp-h200-60000000.bin --exact no --seed $1" 2>&1 \
      | grep -E "^$2-1 " | awk '{print $2, $3}')
  echo "$1 $3 $2 $4 $r" | tee -a "$OUT"
}
for seed in 22 23; do
  for opponent in caller maniac chameleon overfolder solid easy simulation; do
    match $seed blueprint $opponent 20000
    match $seed blueprint-adaptive $opponent 20000
  done
  match $seed blueprint adaptive 60000
  match $seed blueprint-adaptive adaptive 60000
done
