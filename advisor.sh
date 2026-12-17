#!/bin/sh
# The Expert bot as a typed-in heads-up advisor: games against bots, agreed games, hand review.
cd "$(dirname "$0")" || exit 1
exec ./mvnw -q -pl poker-ai -am compile exec:java \
  -Dexec.mainClass=com.saksham.poker.ai.advisor.AdvisorMain -Dexec.args="$*"
