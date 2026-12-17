# Peer Reviewer 2 (Domain): Phase 2 card

contract_role: domain
## Dimension Scores

### D1: methodology_rigor
score: not_assessed

### D2: domain_accuracy
score: warn
trigger: "overstated wording relative to the evidence or to prior work that is fixable by rephrasing"

### D3: argumentative_coherence
score: not_assessed

### D4: cross_disciplinary_relevance
score: not_assessed

### D5: writing_and_structure
score: not_assessed

### D6: venue_fit_and_contribution
score: not_assessed

## Review Body

I read the manuscript as a specialist in CFR-family solvers, abstraction, subgame solving and poker-agent evaluation. Most of the technical content is right. External-sampling MCCFR with Pluribus-style linear discounting is described correctly. The vector river and turn solvers handle card removal correctly: the 1/44 chance normalisation and the inclusion-exclusion prefix-sum showdown both check out. Johanson et al. 2011 is credited correctly for abstraction overfitting. The Slumbot result is hedged honestly, and the reported intervals and the converted Supremus margin are arithmetically consistent.

I found no factual error that invalidates a core result. I score D2 as warn, not block, for two reasons. First, the paper repeatedly words its claims more strongly than the evidence or the safe-solving literature supports. Three places stand out: what per-round LBR values mean, what the safe turn search protects in the deployed agent, and how much a bet-size-restricted LBR can certify. Second, some prior work is missing credit, most notably endgame solving. All of this can be fixed by rephrasing, adding citations and adding caveats. None of it requires redoing the central work.

On the card's specific questions. Per-round LBR is a useful diagnostic, but it is a small variation on Lisý and Bowling's LBR rather than a new method, and its semantics need stating precisely (W1). Safety holds only for the turn solution in its own abstracted subgame. The deployed turn-plus-river pipeline is not safe, because the river is re-solved unsafely from the turn solution's ranges (W3). The comparison with ReBeL, Supremus and AlphaHoldem is fair and correctly says it cannot separate the agents. DeepStack, however, is discussed but left out of the positioning table (W10).

### S1: Correct credit and framing for abstraction overfitting
**Evidence Anchor**: text: §II-C "a strategy can grow more exploitable in the real game while it converges in its abstraction"
The paper credits Johanson et al. 2011 for the effect and separates it from the Waugh et al. 2009 pathologies. It also states correctly that head-to-head wins between strategies of the same abstraction do not show strength, which is a point often missed in this literature.

### S2: Honest statement that published LBR figures are not comparable
**Evidence Anchor**: text: §II-D "The numbers are therefore not comparable."
The paper correctly explains how its numbers differ from those of DeepStack, Supremus and ReBeL. Those papers report what the agent wins against a restricted LBR. This paper reports what LBR wins from the agent, using the agent's own bet sizes.

### S3: Slumbot comparison hedged correctly
**Evidence Anchor**: text: §VIII Against Slumbot "It cannot separate our agent from ReBeL"
The 95% interval is read correctly. Supremus's one-standard-error margin is converted to a 95% interval. The variance reduction is consistent with the stated correlation: 2(1 - 0.61) ≈ 0.78. The paper says why AIVAT was not used.

### S4: Turn-solver card removal is exact and correctly derived
**Evidence Anchor**: equation: Eq. (7) and Eq. (8), chance-node and prefix-sum showdown values
Two hands meet on exactly 44 of the 46 river cards each could see, so the 1/44 weighting is the correct conditional chance probability. The showdown formula's inclusion and exclusion over c^1 and c^2 is complete. The two-pass deterministic reduction is a sound engineering choice.

### S5: Limitations name the nested-safety gap
**Evidence Anchor**: text: §IX "The turn is re-solved safely, the river not"
The limitation is stated. My concern (W3) is only that the abstract, the contribution list and the conclusion do not carry it.

### W1: Per-round LBR values are given a meaning they do not have
**Severity**: Major
**Evidence Anchor**: text: §V-B "since the strategy against itself breaks even, what LBR then wins is what that round alone gives away"
**Confidence**: 4, from working with LBR and restricted best responses in poker evaluation

A best response that may deviate on one round can never win less than zero, because it can always copy the strategy. The negative flop values (-109, -10, -9 mbb/hand) therefore show only that LBR's check-down heuristic is a weak attacker on the flop. They do not show that the flop is sound, yet the paper writes "close to unexploitable" and "play the flop close to soundly". The per-round values are also not additive: -9 + 190 + 736 = 917, against 793 for postflop. So "what that round alone gives away" is a heuristic attribution, not a decomposition of exploitability.

On novelty, restricting LBR's deviations to a subset of rounds while it otherwise follows a fixed policy is a straightforward variant of Lisý and Bowling (2017), who already varied LBR's preflop behaviour and action sets. The paper should present per-round LBR as a diagnostic variant. It should state that each value is a lower bound on a round-restricted best response, and that a negative value is uninformative.

### W2: An LBR restricted to the agent's own bet sizes cannot see the main weakness of abstraction-based agents
**Severity**: Major
**Evidence Anchor**: text: §V-B "LBR uses the strategy's own bet sizes."
**Confidence**: 4, from knowledge of the LBR results on ACPC agents

Much of the exploitability Lisý and Bowling found in competition agents came from LBR betting sizes the agents did not have, which exposed action translation. An LBR confined to the blueprint's sizes measures exploitability only inside the betting abstraction. This matters most before the turn, where real bets are still rounded by pseudo-harmonic mapping, and on the flop, which the paper calls sound.

The off-tree test (0.7x and 1.4x resizing by an attacker that unbalances itself) is acknowledged as weak and does not fill this gap. The headline claims about where the strategy leaks should say they hold within the betting abstraction. An LBR with the standard Lisý and Bowling action set (fold, call, pot, all-in) on the flop would address this directly.

### W3: Safety claims are stated for the deployed agent, but only the turn solution is safe
**Severity**: Major
**Evidence Anchor**: text: §XI Conclusion "with a Maxmargin gadget the turn solution keeps the hands a wrong belief leaves out close to their equilibrium values"
**Confidence**: 5, from familiarity with Burch et al. 2014, Moravčík et al. 2016 and Brown and Sandholm 2017

Safe nested solving guarantees safety for the whole agent only if every nested re-solve is itself safe, or uses values consistent with the parent solution. In the deployed agent, the river is re-solved unsafely, from ranges the turn solution implies and with the full blueprint bet sizes. A river subgame solved against a wrong belief can still be exploited, and Table VII does not measure the river re-solve at all. In addition, a(c) is computed over the blueprint's full tree, while the turn subgame's river keeps four actions. So even the turn guarantee holds only with respect to a different action abstraction.

The Limitations section admits both points. The abstract, contribution 3, the conclusion, and the sentence "Safe re-solving is therefore the default", however, present safety without these conditions. The fix is to scope every safety statement to "the turn solution, within its subgame abstraction". The stronger fix is to make the river re-solve safe as well, using the turn solution's counterfactual values as a(c), as in Libratus-style nested solving.

### W4: Endgame solving is not credited, and "unsafe re-solving" is attributed to the wrong source
**Severity**: Minor
**Evidence Anchor**: text: §IV-E "This is unsafe re-solving~\cite{brown2018}: it trusts the opponent's range."
**Confidence**: 5, from knowledge of the subgame-solving literature

Solving the river in real time from Bayesian ranges derived from the blueprint is Ganzfried and Sandholm's endgame solving (AAMAS 2015), used in Tartanian7 and Claudico. That work already showed that it improves on a bucketed blueprint river. It should be cited where river re-solving is introduced and in contribution 3. The term "unsafe subgame solving" and its analysis come from Brown and Sandholm 2017 (\cite{brown2017safe}), not from the Libratus Science paper.

### W5: The seeding pitfall is presented as a contribution, though it is known in the parallel-RNG literature
**Severity**: Minor
**Evidence Anchor**: text: §I contribution 4 "seeding parallel random number generators by combining a seed with a thread index makes streams that are shifted copies of each other"
**Confidence**: 4, from general knowledge of parallel pseudorandom generation

Correlated streams from naive seed and index combinations are a documented hazard. Splittable generators (including SplitMix's own split operation, from the paper cited) and counter-based generators (Salmon et al. 2011) exist for exactly this reason, and surveys such as L'Ecuyer et al. 2017 discuss it. The observation is useful as a reproducibility warning for game-AI evaluation. It should be framed that way, with credit, rather than as a research contribution in the abstract.

### W6: The convergence statement ignores imperfect recall and lock-free updates
**Severity**: Minor
**Evidence Anchor**: text: §IV-C "occasional lost updates add little to the sampling noise~\cite{recht2011}"
**Confidence**: 4, from knowledge of CFR convergence theory

The paper says the average strategy "converges to an equilibrium", citing Zinkevich 2007 and Lanctot 2009. Those guarantees assume perfect recall. The abstraction here forgets earlier buckets, and CFR's guarantees for imperfect-recall abstractions hold only for restricted classes (Lanctot et al. 2012, well-formed and skew well-formed games). Hogwild!'s analysis covers sparse stochastic gradient descent with convex objectives, not regret matching, so citing it supports an analogy rather than a result. Both statements should be reworded as empirical expectations about convergence in the abstract game.

### W7: The Maxmargin gadget is normalised differently from the published one
**Severity**: Minor
**Evidence Anchor**: equation: Eq. (10), margin m(c) divided by M(c)
**Confidence**: 3, from familiarity with Maxmargin formulations, without having seen the implementation

Moravčík et al. and Brown and Sandholm define margins in counterfactual-value units. Dividing by the agent's compatible weight M(c) keeps the sign of each margin, so the non-negativity condition that safety needs is unaffected. It does change which hands bind the max-min objective, though, so the gadget is a variant. It should be labelled as one, and the statement that the believed range "plays no part" should be justified for this normalisation.

### W8: The safety test measures excess over a 200-iteration solution, on one subgame, and is then reported as a bound
**Severity**: Minor
**Evidence Anchor**: table: Table VII (tab:safe), Worst hand and Over the true range columns
**Confidence**: 4, from knowledge of safe-solving evaluation

Safe re-solving guarantees no more exploitability than the blueprint. It does not guarantee closeness to equilibrium, and here a(c) was replaced by best-response values against a 200-iteration solve with the true range. The phrase "win at most 0.11 big blinds more than at equilibrium" in contribution 3 reads as a general bound, but it comes from one board, one line and one constructed belief. It should be worded as a single illustrative case.

### W9: "Bucketing itself" is concluded from a single alternative abstraction
**Severity**: Minor
**Evidence Anchor**: text: §VIII Fixing the River "The leak does not come from what a bucket knows, but from bucketing itself"
**Confidence**: 3, from familiarity with river abstraction studies

Only OCHS with eight clusters was tried, at the same 200 buckets, under imperfect recall. Neither more buckets nor perfect-recall river features were tested. The data support "this richer feature did not reduce the leak". They do not support a general claim about bucketing, and the abstract's phrase "richer river buckets do not help" should be narrowed in the same way.

### W10: Related work and positioning are uneven in places
**Severity**: Minor
**Evidence Anchor**: text: Abstract "Superhuman poker agents compute approximate equilibria on large clusters and do not adapt to opponents."
**Confidence**: 4, from knowledge of the history of poker agents

The paper itself says that Pluribus has no equilibrium guarantee and trained on one 64-core server, which contradicts the abstract's opening sentence. DeepStack is discussed but missing from Table I. "The only one that adapts" holds only within that table: implicit-modelling agents competed in the ACPC (Bard et al. 2013). Slumbot is cited through its 2013 workshop paper, although the opponent faced is the 2018 agent.
