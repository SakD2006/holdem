# Flop search for the Expert bot (step 5): plan

Status: proposal, not started. Written 2026-12-10 while steps 3 and 4 run
(`trainer/experiments/strength-34.sh`).

## Why

On the turn and river the bot solves during play. Its preflop and flop decisions come straight
from the blueprint, so they inherit the card buckets and the rounding of an opponent's bet sizes
the tree does not have. Libratus searched from the turn; Pluribus searched every round, flop
included, with depth-limited search (Brown, Sandholm and Amos, NeurIPS 2018, `brown2018depth` in
the paper). Search on the flop is the largest change left that does not need neural networks.

## The difficulty

A full solve from the flop to the river is far too large for a laptop in seconds: 47 turn cards
times 46 river cards, each with its own betting, for every pair of hands. The turn solve already
takes about 5 s with 12 cores, and it has only the 48 river cards.

## Design: depth-limited flop search

1. **Subgame.** The flop's betting only, from the current flop decision to the end of the round,
   for every hand both players could hold (ranges from the blueprint, as for the turn), with every
   blueprint size plus the opponent's real bet size (`exactSizes`).
2. **Leaves.** Where the flop's betting ends and the turn card would come. A leaf's value for a
   pair of hands is what they win if, from there, each player plays one of k continuation
   strategies to the end of the hand: the blueprint, and versions of it biased toward folding,
   calling and raising (Pluribus used k = 4). At the leaf each player chooses its continuation as
   one more decision, so the search cannot count on the opponent playing exactly the blueprint.
3. **Leaf values.** The expensive part. For each leaf and each pair of continuations, the value of
   each hand against the opponent's range, over all 47 x 46 run-outs, with the blueprint's turn
   and river buckets. Two ways, to be measured:
   - exact walk of the turn and river trees with range vectors (`WinTable`-style showdowns), per
     solver iteration: exact but likely too slow;
   - sampled run-outs, precomputed once per decision for the hands left after the range floor
     (`HAND_FLOOR`), giving a value matrix per leaf: a few seconds on 12 cores by a rough count,
     with sampling noise to control.
4. **Safety.** The turn search is safe (Maxmargin). The flop search would start unsafe and get
   the same gadget once the unsafe version is measured.

## Work, in order (each step must pass before the next)

1. Rust prototype in the trainer (`src/holdem/flop.rs`), tested on small cases against a full solve
   (a flop with a tiny deck or a single run-out, where depth-limited and full solves can be
   compared exactly).
2. LBR with flop search in the trainer (`--resolve-flop N`), paired against the current bot on
   the same deals. This is the go/no-go measurement; it costs far more than turn-search LBR
   (12 h per 20,000 deals on the laptop), so it wants the college machine.
3. Java port (`FlopSolver`, beside `TurnSolver`), fixtures from the trainer, `TrainerFixturesTest`.
4. Decision time on the laptop (`DecisionTimeMain`): target under about 10 s per flop decision.
5. Only then a new Slumbot match, with the total fixed in advance.

## Cost and expectations

Weeks, not days. Steps 1 and 2 decide whether the rest is worth it. The gain is unknown: Pluribus
reports search as essential, but with neural-free leaves and our buckets, the improvement on the
flop could be small, and LBR finds no flop leak in the blueprint today, which means LBR cannot show
the gain either; the paired test must use LBR after the flop with the full search stack.

## Open questions for the authors

- Go ahead with the prototype now, or after steps 3 and 4 report?
- Is the college machine available for the measurements in step 2?
