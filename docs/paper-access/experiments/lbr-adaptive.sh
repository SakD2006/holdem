#!/bin/sh
# Checklist A2: how far LBR beats the Expert bot, plain and adaptive. The adaptive bot first plays
# each opponent for 2,000 hands in the arena; LBR then faces it with those notes held fixed.
# Results are appended to trainer/runs/lbr-adaptive.txt. About 9 hours on 12 cores.
cd "$(dirname "$0")/../../.."
T=trainer/runs
OUT=$T/lbr-adaptive.txt
lbr() {
  ./mvnw -q -pl poker-ai -am compile exec:java -Dexec.mainClass=com.saksham.poker.ai.arena.LbrMain \
    -Dexec.args="--abstraction $T/abstraction-h200.bin --blueprint $T/bp-h200-60000000.bin --seed 1 $*" 2>&1 \
    | grep -E "^lbr|^notes" >> "$OUT"
}
lbr --bot blueprint --deals 100000
for model in caller maniac overfolder chameleon solid simulation adaptive easy; do
  lbr --bot blueprint-adaptive --model "$model" --deals 20000
done
