#!/bin/sh
# Table "What opponent hands win beyond an equilibrium when the agent's belief about their range is
# wrong": one turn subgame (Kh 9d 5c 2s after a limp and checks) solved with the opponent believed
# to hold almost no king or ace (weight 0.02), unsafely and with the Resolve and Maxmargin gadgets.
# The table's rows are the "200 iterations" lines. The experiment is an ignored test in
# trainer/src/holdem/turn.rs (print_what_a_wrong_belief_costs_with_and_without_safety); its
# companion test safe_solving_protects_the_hands_a_wrong_belief_leaves_out runs with every
# `cargo test`. About a minute.
set -e
cd "$(dirname "$0")/../../../trainer"
cargo test --release -q print_what_a_wrong_belief_costs -- --ignored --nocapture 2>&1 \
  | grep -E "iterations|equilibrium"
