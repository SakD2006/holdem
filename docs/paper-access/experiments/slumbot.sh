#!/bin/sh
# The Expert bot against Slumbot (https://slumbot.com), the 2018 computer poker champion, through
# Slumbot's public API. This sends traffic to an outside server: run it only with the authors' approval.
# Slumbot plays 200 big blinds deep; our blueprint is 100 bb deep until S7, so say so with any result.
# Each hand is appended to trainer/runs/slumbot-*.jsonl; an even number of hands plays each seat equally.
set -e
cd "$(dirname "$0")/../../.."
A=trainer/runs/abstraction-h200.bin
B=trainer/runs/bp-h200-60000000.bin
HANDS=${HANDS:-1000}
./mvnw -q -pl poker-ai -am compile exec:java -Dexec.mainClass=com.saksham.poker.ai.arena.SlumbotMain \
  -Dexec.args="--abstraction $A --blueprint $B --hands $HANDS --resolve 200 --turn 100 --safe yes --seed 1 --log trainer/runs/slumbot-turn.jsonl"
