contract_role: methodology
## Dimension Scores

### D1: methodology_rigor
score: warn
trigger: "seeding or excluded-data handling is mentioned without enough detail to replicate"

### D2: domain_accuracy
score: not_assessed

### D3: argumentative_coherence
score: warn
trigger: "Core conclusions are supported but some secondary statements overstate a difference inside its margin"

### D4: cross_disciplinary_relevance
score: not_assessed

### D5: writing_and_structure
score: not_assessed

### D6: venue_fit_and_contribution
score: not_assessed

## Review Body

I read this as an empirical study of a game-playing agent. Its main measurements are local best response (LBR) values in mbb/hand, head-to-head and arena win rates in bb/100, one external benchmark against Slumbot, and timing and memory figures. On statistics it is better than most papers in this area. Almost every table gives a 95% interval and a sample size. Comparisons on the same deals use a paired estimator that is written out (Eq. paired). The four repeated LBR runs are reported separately before they are pooled. The Slumbot match states its control variate, the correlation behind it and the variance reduction it gives, and reports raw and adjusted results side by side. A seeding bug that had shrunk the margins is disclosed, fixed and kept as a test. The core empirical claims hold up when I recompute them from the paper's own numbers: the river leak grows with training, river re-solving roughly halves postflop LBR, turn search gives a further reduction, and the Slumbot result is statistically level.

I score D1 warn rather than block for these reasons. The headline results carry intervals and sample sizes. The pooling arithmetic is internally consistent. The gaps can be repaired by revision, without a new study design. The gaps are:
- The code and per-table seeds are not yet available; the availability statement is a placeholder.
- The adaptation layer was tuned on the same opponents and seed it is evaluated on.
- In one table the 100-big-blind column appears to reuse values measured under a different configuration from the one its caption states.
- The by-seat Slumbot analysis and the handling of excluded hands are thinner than the rest.

I score D3 warn because the central claims are supported, but several secondary statements go further than their margins:
- A round-restricted lower bound is read as evidence that the flop is sound.
- The 444 mbb/hand turn-search gain in the abstract comes from the unsafe variant, on the deal set with the highest baseline.
- Several "costs no measurable strength" statements are absence-of-evidence claims whose intervals allow costs of practical size.

**Recomputation notes (outside the bounded procedures; reported as findings where they disagree).** The paper reports no p-values, test statistics, degrees of freedom or discrete-scale means. None of the four bounded procedures therefore applies, and the receipt section below is an attestation. I still checked the following by hand.
- **Pooled river re-solving value.** I take the run sizes as 50,000, 50,000, 20,000 and 20,000 deals. I inferred these by scaling the 20,000-deal margin of ±154, which implies a per-deal SD of about 11.1 bb. They sum to the stated 280,000 hands. The deal-weighted mean of 243, 325, 395 and 513 is 332.6. The inverse-variance mean is 332.3 with margin 1/sqrt(sum 1/m^2) = ±58.2. Both agree with 332±58. Cochran's Q is about 2.40 on 3 df, so the runs are homogeneous, which matches the text.
- **Turn-search differences.** 513−69 = 444, 158−69 = 89 and 513−158 = 355 all match. The unpaired margin for 513 vs 69 would be ±216. The paired ±192 implies a between-run correlation of only about 0.21, so pairing gains little here.
- **Slumbot match.**
  - An SD of 18 bb over 30,000 hands gives ±204 mbb, matching "about ±200". The raw ±208 implies an SD of 18.4 bb.
  - With equal spreads and ρ = 0.61, Var(X−Y) = 2(1−ρ)σ² = 0.78σ², a 22% reduction against the stated 23%. Then 208·sqrt(0.77) = 183, which matches.
  - The seat-weighted means (15,004·(−116) + 14,996·197)/30,000 = 40.5 and (15,004·(−64) + 14,996·6)/30,000 = −29.0 match.
  - The seat margins combine to sqrt(266²+321²)/2 = 208 and sqrt(252²+266²)/2 = 183, both matching. The seat difference 313 ± sqrt(252²+266²) = ±366 matches. The interval bounds −143 and +223 match.
  - Supremus: 44·1.96 = 86 matches.
- **Adaptation ratios.** 1770/243 = 7.28, 643/273 = 2.36 and 367/88 = 4.17 all match.
- **LBR multiples against the plain agent.** 807/358 = 2.25, 1002/358 = 2.80, Over-folder 4.85, Maniac 4.11, Chameleon 3.98 and Caller 8.98 all match. The paper's "2.3" is 2.25 rounded up.
- **Compute.** 263 s + 441 s = 704 s, about 12 minutes. 704 s × 12 cores = 2.35 core-hours. 12,400/2.35 ≈ 5,280. 144/5,280 ≈ 0.027 USD. All match.

Two mismatches are internal-consistency contradictions of the "inconsistent table numbers" kind, which is a reporting-only class: W11 (deals versus hands) and W14 (turn-search compute). W2 is a provenance anomaly.

### S1: Paired comparison on common deals
LBR draws deals from its own stream, so two strategies meet the same cards. The difference estimator and its standard error are written out explicitly, which is the right design for comparing re-solving variants.
**Evidence Anchor**: equation: Eq. (\ref{eq:paired}), Section Evaluation Methodology, Local Best Response by Betting Round

### S2: Repeated runs reported before pooling
All four river re-solving runs are listed with their margins, and the pooled value is described as such. The pooled value reproduces under both deal weighting and inverse-variance weighting, and the runs are homogeneous.
**Evidence Anchor**: text: Section Searching From the Turn, "gave $243\pm97$, $325\pm98$, $395\pm154$ and"

### S3: Named and quantified variance reduction for the external benchmark
The control variate, why its mean is zero, the correlation of 0.61 and the 23% variance reduction are all stated, and raw results are given beside adjusted ones. The arithmetic is internally consistent.
**Evidence Anchor**: text: Section Against Slumbot, "It reduced the variance by"

### S4: Disclosure of a seeding defect, with a regression test
The paper explains the correlated-stream bug, quantifies its effect, and keeps a test that would catch it again. This is valuable for reproducibility in the field.
**Evidence Anchor**: text: Section A Pitfall in Seeding Parallel Generators, "Hashing seed and index together before seeding removes the overlap"

### S5: Duplicate dealing in solver matches and intervals on nearly every table
Every reported win rate or LBR value carries a 95% interval, and the solver head-to-head matches use seat-swapped duplicate deals.
**Evidence Anchor**: text: Section Evaluation Methodology, Matches, "use duplicate deals: every deal is played twice with the"

### S6: Comparison with published LBR numbers declined
The paper explains why its LBR (wins from the agent, the agent's own bet sizes, 100 bb) is not comparable with figures from DeepStack, Supremus or ReBeL, and does not compare them.
**Evidence Anchor**: text: Section Related Work, Measuring Strength, "The numbers are therefore not comparable."

### S7: Solver correctness validated against known values
Hand counts, canonical flop counts and the Kuhn and Leduc reference values are checked before the Hold'em results.
**Evidence Anchor**: table: Table~\ref{tab:validation}, all rows

### W1: Adaptation parameters tuned and evaluated on the same opponents and seed
The footnote of Table tradeoff states that its last row is the agent of Table adapt, and the Caller, Maniac, Chameleon, Over-folder, Solid and Simulation cells are numerically identical in both tables. The cap and dead zone were therefore chosen on the same opponents, the same seed (21) and the same 20,000-hand runs that are then reported as the evaluation. The dead zone is explicitly motivated by "recovering" Over-folder, Solid and Simulation. Many other constants were set the same way, and the text mentions earlier versions that lost:
- the n/(n+20) shrinkage
- the h/(h+30) ramp
- 0.25P
- the price thresholds 0.25 and 0.4
- the baselines 0.27 and 0.55

The reported gains ("2.4 to 7.3", "stays within error") are in-sample. Minimum remedy: re-run the chosen configuration on fresh seeds and report those numbers as the evaluation. Stronger remedy: add at least one held-out opponent not used during development, or a held-out parameterisation of the existing ones, such as a Maniac at a different aggression rate.
**Severity**: Major
**Evidence Anchor**: text: Table tradeoff footnote, "The last row is the agent of"
**Confidence**: 5 (tables can be compared cell by cell)

### W2: 100-big-blind column of Table deep appears to reuse measurements from a different configuration
Table deep's caption says "River Re-solving With 200 Iterations". Its 100 bb Flop (−9) and Turn (190) entries are identical to the 6×10^7 row of Table streets, which measures the blueprint with river buckets and no re-solving. When LBR deviates only on the turn, the agent still plays the river, so a bucketed river and a re-solved river should give different turn-only values. Exact equality of both cells is unlikely unless the values were carried over. Two claims depend on these cells. The first is "Every round is within error of the 100-big-blind strategy". The second, in Section Fixing the River, is "The remaining exploitability is mostly on the turn". Remedy: state the provenance of each cell, and if they were carried over, re-measure flop-only and turn-only LBR against the 100 bb blueprint with river re-solving.
**Severity**: Major
**Evidence Anchor**: table: Table~\ref{tab:deep}, 100 big blinds column, rows Flop and Turn, compared with Table~\ref{tab:streets} row 6x10^7
**Confidence**: 3 (values could coincide, but two identical cells under a configuration change need explanation)

### W3: Headline turn-search gain is for the unsafe variant, on the deal set with the highest baseline
The abstract and the conclusion present "444" as the reduction from turn search. Three problems follow.
1. The deployed agent, including the one that played Slumbot, uses safe (Maxmargin) turn search. Its paired reduction on the same deals is 355±194.
2. The 20,000 deals behind both numbers gave the highest of the four river-only baselines (513, against a pooled 332±58).
3. A 444 reduction from the pooled baseline would put LBR well below zero. If the turn-search level of 69 on these deals is typical, the population reduction is nearer 332−69 ≈ 263 (unpaired margin about ±162). The paper itself says the level "needs more deals".

The paired estimate is unbiased only for the population of deals if this deal set was not chosen after its baseline was seen; the paper does not say. Remedy: quote the safe-variant figure, or both figures, in the abstract and conclusion. Add the paired difference on at least one other deal set, or state the deal-set selection rule.
**Severity**: Major
**Evidence Anchor**: text: Abstract, "solving from the turn as well lowers it by another"
**Confidence**: 4 (follows from the paper's own numbers)

### W4: Round-restricted LBR read as evidence of soundness and as an additive decomposition
Contribution 2 and Section Where the Blueprint Leaks conclude that the flop is played "close to soundly", "close to unexploitable at every length". But LBR wins −109±75 on the flop at 2×10^6 iterations. A best responder cannot lose against a strategy that breaks even against itself, so this shows that the flop-only responder is weak. Its flop win probabilities are sampled, its valuation is check-down, and it values bets without opponent raises. A value near zero from a weak responder bounds flop exploitability only from below and says little about soundness.

The text also states that what LBR wins on one round is "what that round alone gives away". The three single-round values (−9 + 190 + 736 = 917) do not add up to the postflop value (793), so the per-round figures are interacting lower bounds, not shares. Remedy: describe flop results as "no leak found by this responder". Report the flop sample size used for win probabilities. Ideally, add a stronger flop responder, such as LBR with more samples or a few-step lookahead, before calling the flop sound.
**Severity**: Major
**Evidence Anchor**: text: Introduction, contribution 2, "restricted to one betting round shows that our strategies play the flop close to soundly while"
**Confidence**: 4 (LBR is a lower bound by construction)

### W5: Code, configurations and per-table seeds not available at review
The Data and Code Availability statement is a placeholder: the repository is "to be made public". The Slumbot table points to a log and script "in the repository". Seeds are stated for Tables turn, deep and safety (seed 1) and tradeoff (seed 21). They are missing for Tables streets, resolve and adapt, which only says "the same seed", for the Slumbot match, and for the four pooled runs. The second "way of drawing deals" is not described. A reader therefore cannot regenerate any table now. Remedy: release a tagged version with one script per table before review completes, and list the seed and configuration for each table in its footnote or an appendix.
**Severity**: Major
**Evidence Anchor**: text: Data and Code Availability, "(to be made public, with a"
**Confidence**: 5 (the placeholder is in the manuscript)

### W6: Evidence for the overfitting reading comes from a different abstraction
The diagnosis that "the strategy overfits its card abstraction even as it keeps beating less-trained versions of itself" combines two sets of measurements:
- The LBR growth comes from 200-bucket strategies at 2×10^6, 2×10^7 and 6×10^7 iterations.
- The head-to-head wins come from 50-bucket strategies, comparing 2×10^7 against 2×10^6 and 2×10^5.

No head-to-head result is given for the interval where the river leak grows most (2×10^7 to 6×10^7), or for the 200-bucket strategies at all. Each length is also a single training run. Remedy: play the 6×10^7 against the 2×10^7 200-bucket blueprint with duplicate deals. This is cheap at the paper's speeds.
**Severity**: Minor
**Evidence Anchor**: text: Section Where the Blueprint Leaks footnote, "These matches used the earlier 50-bucket abstraction."
**Confidence**: 4

### W7: Absence-of-evidence statements phrased as no cost
Several statements turn an interval that includes zero into a finding of no cost, though each interval allows a cost of practical size:
- "Doubling the stacks therefore costs no measurable strength": the 395−332 difference has an unpaired margin of about ±120, so a cost of up to about 180 mbb/hand is not ruled out.
- "Safe re-solving ... costs no measurable strength": 89±191, so up to 280.
- "Richer river buckets do not help": one OCHS variant, compared without pairing.
- Adaptation "costs little against sound ones": for example Over-folder −7±13 and Hard −17±16.

"No measurable" is literally accurate. But the limitations, abstract and conclusion use these statements to justify design choices, with no equivalence margin. Remedy: report each difference with its interval, and either pre-state a smallest effect of interest or soften the claims to "not distinguishable at this sample size".
**Severity**: Minor
**Evidence Anchor**: text: Section A Deeper Game, "Doubling the stacks therefore costs no measurable"
**Confidence**: 4

### W8: By-seat luck-adjusted Slumbot values are not zero-mean per seat
The control variate has expectation zero only over both seats. Per seat, Slumbot's self-play result in our seat has expectation equal to Slumbot's positional edge against itself, which is not zero in heads-up. The by-seat adjusted values (−116 and +197) are therefore not estimates of the agent's win rate in each seat. Their difference of 313 is biased by twice Slumbot's self-play button edge. The raw seat difference is only 6−(−64) = 70 ± 417. Inferring from the adjusted rows that the unsearched flop play matters most in the big blind is not supported. Remedy: centre the control per seat, for example by subtracting Slumbot's mean self-play result per seat, or interpret only the raw by-seat rows.
**Severity**: Minor
**Evidence Anchor**: text: Section Against Slumbot, "By seat, the agent did better on the button ($+197\pm266$) than"
**Confidence**: 4 (standard control-variate reasoning)

### W9: Control-variate coefficient fixed at 1
Subtracting Y with coefficient 1 reduces variance by 2ρ−1, about 22%. The regression coefficient β = Cov(X,Y)/Var(Y) ≈ 0.61 would reduce it by ρ² ≈ 37%, narrowing the interval from ±183 to about ±165 at no cost; β can be estimated by cross-fitting to stay unbiased. Remedy: report the β-adjusted estimate as a sensitivity check.
**Severity**: Minor
**Evidence Anchor**: text: Section Against Slumbot, "Subtracting it hand by hand is a control"
**Confidence**: 4

### W10: Excluded Slumbot hands and the stopping rule are underspecified
"At most nine" hands were excluded, and the exact count is not given. Network failures and pauses are said to be independent of the cards. But a cut-off is more likely in long hands that reach turn search, which take seconds per decision, so these exclusions may depend on the hand. The one rejected-action hand is untraced. The worst case is small but not negligible against the interval: nine hands × 200 bb / 30,000 ≈ 60 mbb/hand. The paper also does not say whether 30,000 hands was fixed in advance or reached by monitoring the running interval of Fig. slumbot. Remedy: report the exact count, each excluded hand's pot and street at cut-off, a sensitivity analysis scoring them as worst-case or forfeits, and the stopping rule.
**Severity**: Minor
**Evidence Anchor**: text: Section Against Slumbot, "At most nine hands were cut"
**Confidence**: 4

### W11: Deals versus hands inconsistency, and pooled run sizes not stated
Section Where the Blueprint Leaks says each value uses "100,000 deals (200,000 hands)". The footnote of Table resolve gives "100,000 hands per value" for a table whose bucket columns (276, 736, 479, 793) are the same measurements. One of the two is wrong, and the precision of the re-solved columns depends on which. The sizes of the four pooled runs have to be reverse-engineered from their margins (50k, 50k, 20k and 20k deals by my reconstruction). Remedy: correct the unit, and list the deals, seed and drawing method for each pooled run.
**Severity**: Minor
**Evidence Anchor**: text: Table resolve footnote, "iterations; 100\,000 hands per value."
**Confidence**: 4

### W12: Win-rate multiples and adaptation contrasts given without intervals or pairing
The multiples carry no intervals. Rough bounds from the interval endpoints are 6.2–8.7 for Caller, 1.8–3.1 for Maniac, 3.2–5.6 for Chameleon, and 1.5–3.4 for the "2.3×" LBR multiple on Hard. The with/without-adaptation matches use "the same seed" but are compared without pairing; whether the deals stay common once play diverges is not stated. The ablations of single components are dismissed without numbers. Remedy: give intervals for the ratios (delta method or bootstrap), pair the matches where the arena allows, and tabulate the ablations.
**Severity**: Minor
**Evidence Anchor**: text: Section Opponent Adaptation results, "Against the three opponents with large flaws the layer multiplies the win rate: by 7.3 against"
**Confidence**: 4

### W13: Seeding-pitfall margins are not like for like, and the scope of the old generator is unclear
The flawed result is given as a margin across eight seeds (17.7±4.6 bb/100). The corrected one is a per-seed margin (±36 each). Pooled over eight runs, the corrected margin would be about ±12.7, which implies the old margins were understated about 2.8-fold. The paper does not say whether MCCFR training threads used the same seeding, which would affect the blueprints. Nor does it say whether the 50-bucket head-to-head matches predate the fix. Remedy: give the pooled corrected value with its margin, and state which experiments and trained artefacts were regenerated after the fix.
**Severity**: Minor
**Evidence Anchor**: text: Section A Pitfall in Seeding Parallel Generators, "appeared to win $17.7\pm4.6~\bbh$ across eight"
**Confidence**: 4

### W14: Compute figures do not reconcile
12.3 hours on 12 cores over 20,000 deals is about 26.6 core-seconds per deal. The text gives "about 10 core-seconds per hand" and "19.5" per deal for the old solver, which implies about 9 hours. Table compute reports a 12-minute training time labelled 100 bb. The strongest blueprint, the one that played Slumbot, is the 200 bb tree: 263 s + 9 min ≈ 13.4 min, or about 2.7 core-hours, while Table positioning gives 2.4 core-hours for both depths. The 2×10^5 iterations per second in the abstract and conclusion was measured at 50 buckets. Remedy: say whether core-seconds means CPU time or wall time × cores, and give the cost of the 200 bb configuration separately.
**Severity**: Minor
**Evidence Anchor**: text: Section Searching From the Turn, "The run with it took 12.3~hours on twelve cores, about 10 core-seconds"
**Confidence**: 3

### W15: Row-maximum margins in Table streets hide the precision of each cell
Table streets reports one margin per row, the largest. A reader cannot tell which per-round differences are resolved, for example turn 220 against 190, or flop −109 against −10. Remedy: give each cell its own interval, as Tables resolve and deep do. Where the three training lengths share deals, add paired differences between lengths.
**Severity**: Minor
**Evidence Anchor**: text: Table streets footnote, "Margins are the largest 95\% interval in each row."
**Confidence**: 4

### W16: Single training run and single evaluation seed per configuration
Most results come from one seed and one training run per configuration. Variation between training runs, which differs from sampling noise in evaluation, is never estimated, so differences between blueprints mix training luck with real effects. The paper acknowledges this in its limitations. Remedy: for the central overfitting trend, train at least two further blueprints per length with independent streams and report the spread.
**Severity**: Minor
**Evidence Anchor**: text: Limitations, "Most results come from one seed."
**Confidence**: 4

## Arithmetic Receipts

no_recomputable_statistics: the manuscript reports no p-value, test statistic, degrees of freedom, or discrete-scale mean (every result is a continuous mean in mbb/hand or bb/100 with a 95% interval), so none of p_from_test_statistic, grim, grimmer or n_from_df applies; intervals, paired differences, the pooled 332±58, Slumbot variance reduction and seat pooling, ratios and compute totals were checked by hand in the Review Body.
