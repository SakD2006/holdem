#!/bin/sh
# The publication-length match: the Expert bot with the 200 big blind blueprint against Slumbot until
# the log holds TARGET hands (150,000, the length of the Supremus match). It sends traffic to
# slumbot.com: run it only with the authors' approval (given 2026-12-06). Run it under caffeinate so
# the computer does not sleep:  caffeinate -i docs/paper-access/experiments/slumbot-long.sh
# A failed run (network, server) is restarted after a minute and continues where the log ends; each
# run gets its own seed. Results come from the whole log: python3 trainer/py/slumbot.py LOG
set -u
cd "$(dirname "$0")/../../.."
TARGET=${TARGET:-150000}
LOG=${LOG:-trainer/runs/slumbot-deep.jsonl}
OUT=${OUT:-trainer/runs/slumbot-deep.out}
run=0
while :; do
  played=$(grep -c '' "$LOG" 2>/dev/null || echo 0)
  left=$((TARGET - played))
  [ "$left" -le 0 ] && break
  run=$((run + 1))
  echo "$(date '+%F %T') run $run: $played hands in the log, $left to go" >> "$OUT"
  ./mvnw -q -pl poker-ai -am compile exec:java -Dexec.mainClass=com.saksham.poker.ai.arena.SlumbotMain \
    -Dexec.args="--abstraction trainer/runs/abstraction-h200.bin --blueprint trainer/runs/bp-deep.bin --hands $left --resolve 200 --turn 100 --safe yes --seed $((1000 + run)) --log $LOG" \
    >> "$OUT" 2>&1 || { echo "$(date '+%F %T') run $run stopped; restarting in 60 s" >> "$OUT"; sleep 60; }
done
echo "$(date '+%F %T') done: $TARGET hands" >> "$OUT"
