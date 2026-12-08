#!/bin/sh
# Tables "Win rates with and without adaptation" and "Exploitation against safety": the Expert bot
# (60-million-iteration blueprint, river re-solving) heads-up in the arena, plain and adaptive,
# 20,000 hands per match, seed 21; Hard (the "adaptive" rule bot) also over 60,000 hands.
# Adaptation settings: cap = holdem.adapt.maxMix (default 0.6), dead zone = holdem.adapt.deadZone
# (default 0.1, which was off when the cap rows were run, so they set it to 0).
# Made with the code of commit 4392b8b. Since commit a8e3433 the bot solves off-tree river bets at
# their real size; --exact no restores the rounding these runs used. Other later changes mean a
# rerun agrees within the margins, perhaps not to the digit. About 3 hours on 12 cores.
# Compiles Java from this checkout: do not run it while a Slumbot match is running from it.
# Output: trainer/runs/arena-adapt.txt, lines "setting opponent bot result margin".
cd "$(dirname "$0")/../../.."
T=trainer/runs
OUT=$T/arena-adapt.txt
match() { # setting(JVM options) bot opponent hands
  r=$(MAVEN_OPTS="$1" ./mvnw -q -pl poker-ai -am compile exec:java -Dexec.args="--hands $4 --bots $2,$3 \
      --abstraction $T/abstraction-h200.bin --blueprint $T/bp-h200-60000000.bin --exact no --seed 21" 2>&1 \
      | grep -E "^$2-1 " | awk '{print $2, $3}')
  echo "${1:-default} $3 $2 $4 $r" | tee -a "$OUT"
}
for opponent in caller maniac chameleon overfolder solid easy simulation adaptive; do
  match "" blueprint $opponent 20000                 # Blueprint column and row
  match "" blueprint-adaptive $opponent 20000        # Adaptive column; cap 0.6, dead zone 0.1 row
done
match "" blueprint adaptive 60000                    # Hard, 60,000 hands
match "" blueprint-adaptive adaptive 60000
for setting in "-Dholdem.adapt.maxMix=0.15 -Dholdem.adapt.deadZone=0" \
               "-Dholdem.adapt.maxMix=0.3 -Dholdem.adapt.deadZone=0" \
               "-Dholdem.adapt.maxMix=0.6 -Dholdem.adapt.deadZone=0"; do
  for opponent in caller maniac chameleon overfolder solid simulation adaptive; do
    match "$setting" blueprint-adaptive $opponent 20000
  done
done
