#!/bin/sh
# Checklist S4: the Expert bot (river re-solving) against a blueprint that bets 0.7x or 1.4x its
# intended sizes, with off-tree bets solved at their real size and with them rounded to the tree.
cd "$(dirname "$0")/../../.."
for exact in yes no; do
  echo "== exact sizes: $exact"
  ./mvnw -q -pl poker-ai -am compile exec:java -Dexec.args="--hands 50000 --bots blueprint,sizer --abstraction trainer/runs/abstraction-h200.bin --blueprint trainer/runs/bp-h200-60000000.bin --seed 7 --exact $exact" 2>&1 | grep -vE "^WARNING|^$"
done
