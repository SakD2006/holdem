# Editorial Decision Package

## Calibration Resolution

`calibration_status: NOT_CALIBRATED`

Current runtime boundary: this package is not upgraded from a candidate or prose-named profile. `PROFILE_MEASURED` remains unavailable until a closed profile artifact and replay validator bind the exact target fields to the actual completed-panel `execution_topology_sha256` (here `ba4de2cf08761c7f478a4d22252e1c234f07e2b96cfc887197ff296a1c11b059`).

## Part 1: Editorial Decision Letter

Dear Author(s),

Thank you for submitting your manuscript titled "Training, Diagnosing and Adapting a Low-Cost No-Limit Hold'em Agent on a Single Laptop" to IEEE Access (regular research article). Your manuscript has been reviewed through 5 role-separated review seats, including a Journal-Fit Reviewer role (EIC), a methodology reviewer (R1), a domain reviewer (R2), a cross-disciplinary perspective reviewer (R3) and a Devil's Advocate (DA). Their execution provenance is reported below and is not reduced to a binary independence claim.

### Review Panel Provenance (#540/#740)

Source artifact: `provenance.json`, `schema_version: review-panel-provenance/1.0`, `panel_id: review-round-1`, contract `reviewer/reviewer_full/v2` (contract_sha256 `e9712090d2469fea15a37b8e22d4e137afbcb2bf38d5789939c5df56738ef7af`), normalized_manifest_sha256 `29c5f336310eb7ad3c71a73894db94cf529f7aeb378985f96f79ce2688d9e851`. Roster: EIC (eic), R1 (methodology), R2 (domain), R3 (perspective), DA (da); every seat `actor_type: model`, model family `claude`, provider `anthropic`, peer outputs not visible.

| Axis | Value |
|---|---|
| role_separated | true |
| blind_to_peer_outputs | true |
| fresh_context | true (scope: `within_panel_attempt_only`; this does not show that any retry or later round used a context new to attempt history) |
| model_family_distinct | false |
| provider_distinct | false |
| human_distinct | false |

`independence_claim: not_computed_from_personas`. The six axes are reported separately and are not combined into any single independence score or claim.

Correlated-error disclosure (required, reason `same_model_family`): All model-executed review seats used one model family; role separation does not remove correlated-error risk.

Practical consequence for the authors: where several seats agree (for example on the abstract's framing), that agreement may partly reflect a shared model prior rather than separate lines of evidence. Treat convergence as a prompt to check, not as proof.

### Decision: Major Revision

### Mechanical scoring (v3.6.2 sprint contract)

Criteria binding: all five cards were produced under an explicitly unbound run (the DA card discloses that criteria binding was unavailable); this synthesis makes no venue-criteria alignment claim beyond the contract's own dimensions.

Step 1, role-scoped scoring matrix (only eligible, assessed seats count; `not_assessed` is excluded from numerator and denominator):

| Dim | Name | Priority | Eligible roles | Assessed eligible scores | Verdict (worst) |
|---|---|---|---|---|---|
| D1 | methodology_rigor | mandatory | methodology | R1 warn | warn |
| D2 | domain_accuracy | mandatory | domain | R2 warn | warn |
| D3 | argumentative_coherence | mandatory | da, methodology | DA block (block_class: repairable), R1 warn | block |
| D4 | cross_disciplinary_relevance | high | perspective | R3 warn | warn |
| D5 | writing_and_structure | normal | eic | EIC warn | warn |
| D6 | venue_fit_and_contribution | mandatory | eic | EIC warn | warn |

No seat declared a fatal block. No dimension is unassessed.

Step 2, failure conditions:

| ID | Severity | Quantifier | Expression | Evaluation | Fired |
|---|---|---|---|---|---|
| F1 | 95 | any | any mandatory dimension has a fatal block | no fatal block on D1, D2, D3, D6 | false |
| F2 | 90 | any | any mandatory dimension scores 'block' | D3: DA scored block (≥1 seat) | true |
| F3 | 70 | majority | two or more mandatory dimensions score 'warn' or worse | D1 (n=1, owner warn) true; D2 (n=1) true; D3 (n=2, both seats warn-or-worse) true; D6 (n=1) true; 4 ≥ 2 | true |
| F4 | 60 | any | any high-priority dimension scores 'block' | D4 = warn | false |
| F5 | 40 | any | any dimension scores 'warn' or worse | all six dimensions warn or worse | true |
| F0 | 10 | all | every dimension scores 'pass' | no dimension passes | false |

Step 3, precedence: highest-severity fired condition is F2 (90), action major revision. F3 (70) carries the same action. The action is not softened.

dimension_verdicts: [D1=warn, D2=warn, D3=block, D4=warn, D5=warn, D6=warn]
fired_conditions: [F2, F3, F5]
da_critical_adjudications: []
editorial_decision=major_revision

DA CRITICAL adjudication: the DA's CRITICAL table is empty (the DA states "No single defect sinks the work, so I raise no Critical"). There is therefore nothing to validate or reject, and no DA-vs-Accept marker applies (the decision is not Accept). The DA's eight MAJOR rows (M1 to M8) are carried into the roadmap below; each is corroborated by at least one non-DA seat except where noted.

### Consensus Analysis

Consensus counts use the four non-DA seats (EIC, R1, R2, R3) as the denominator; silence is not agreement. No sub-claim reached CONSENSUS-4 or CONSENSUS-3: the four seats were assigned different dimensions and largely examined different parts of the paper.

#### Points of Agreement (Consensus)

- No [CONSENSUS-4] items.
- No [CONSENSUS-3] items.
- Corroborated findings (2 of 4 seats, no conflict):
  - SC-1: Code and data availability is a placeholder, so reproducibility claims cannot be checked (EIC W1, R1 W5).
  - SC-7: "Costs little against sound ones" is not reconciled with the Hard result and other small losses (EIC W6, R1 W7); DA M7 makes the same point.
  - SC-14: The flop is called "close to soundly" played on the strength of a negative, round-restricted lower bound (R1 W4, R2 W1).
  - SC-5: "The only one that adapts" overstates the positioning (EIC W4, R2 W10).
  - SC-19: "Richer river buckets do not help" / "bucketing itself" generalises from one OCHS variant (R1 W7, R2 W9); DA M5 makes the same point.
- Single-seat findings that the DA also raised as MAJOR rows: Slumbot "level" framing in the abstract (EIC W2 + DA M6), headline turn-search gain from the unsafe variant (R1 W3 + DA M3), adaptation tuned in-sample (R1 W1 + DA M2), different configurations per section (EIC W3 + DA M8), Over-folder dropped from the abstract's adaptation claim (EIC W5 + DA M1), overfitting evidence from a different abstraction (R1 W6 + DA M4).

#### Points of Disagreement

No seat saw another seat's card, so the Journal-Fit Reviewer could not arbitrate after the fact; the resolutions below are the editor's, made on the paper evidence and on which role's competence the point falls in. Each is recorded with both sides.

- **SC-3, Table I placement of the Slumbot result**: EIC (W2) argues that listing +40±183 in the same column as ReBeL, Supremus and AlphaHoldem invites a parity reading; R2 (S3, review body) holds that the comparison "is fair and correctly says it cannot separate the agents".
  - **Editor's Resolution**: retained as should-fix. The two positions concern different surfaces: R2's praise is for the body text, EIC's concern is the table juxtaposition and the abstract. Both hold. The table can keep the row if a column or footnote makes the interval widths visible.
- **SC-15, per-round LBR as an attribution of exploitability**: R1 (W4) and R2 (W1) argue the per-round values are interacting lower bounds, not shares, citing −9 + 190 + 736 = 917 against 793 postflop; R3 (S1) praises the construction because "what the responder wins is attributable to the stage it was allowed to change".
  - **Editor's Resolution**: upheld as must-fix. The arithmetic is in the paper (Table streets, row 6×10^7: −9, 190, 736, 793), and this is a methodology and domain question on which R1 and R2 have the competence. R3's broader point, that stage-restricted best response is a reusable diagnostic, survives; only the "what that round alone gives away" wording must change.
- **SC-33, the seeding pitfall as a contribution**: R2 (W5) argues it is documented in the parallel-RNG literature and should be framed as a reproducibility warning with credit; EIC (S3) and R3 (S2) value it as a lesson of broad interest.
  - **Editor's Resolution**: should-fix, and the remedies are compatible. Keep the section; reframe it as a cautionary note with credit to the parallel-generator literature R2 names, and drop "a common way" unless evidence of how common it is can be given.
- **SC-40, ethics and misuse**: R3 (W3) argues the ethics section does not weigh what low cost and an open release change about misuse and offers no mitigations; EIC (S6) records ethics and broader impact as addressed.
  - **Editor's Resolution**: should-fix. EIC confirms the required statements are present; R3's point is about their depth, which is within the perspective role. R3 explicitly does not ask for the code to be withheld, only that the release decision be argued.
- **SC-41, glossing poker terms**: R3 (W4) argues the structure of a hand (four betting rounds, button, big blind, range, check-down) is not glossed; EIC's review body says the paper "explains each poker-specific quantity before using it".
  - **Editor's Resolution**: should-fix. EIC's statement concerns quantities and units, which R3 also credits; R3's absence anchor (checked §III, the notation table, §II-D, §V-B, §VII-H) concerns hand structure. A search of the source finds no gloss of the betting rounds. Three or four sentences resolve it.

### Decision Rationale

The decision follows mechanically from the contract: the DA scored argumentative coherence (D3, mandatory) as a repairable block, which fires F2; four mandatory dimensions also sit at warn or worse, which fires F3 with the same action. No seat found a fatal defect, and no seat scored any dimension block on its own grounds other than the DA.

The substance behind the scores is consistent across seats. The core results hold up: R1 recomputed the pooled river re-solving value (332±58), the paired turn-search differences, the Slumbot interval arithmetic, the adaptation ratios and the compute totals from the paper's own numbers and found them consistent, and R2 verified the turn solver's card-removal weighting and the Supremus interval conversion. EIC judges the paper in scope for IEEE Access with an original and useful contribution: an inexpensive, open pipeline, a street-level diagnostic, a measured fix, and a measured cost of adaptation.

What drives the revision is the gap between that hedged body and the abstract, introduction and conclusion, which repeatedly state the favourable reading: the turn-search gain is quoted for the unsafe variant on the highest-baseline deal set; flop soundness is read from a negative lower bound; the Slumbot match is called "level"; adaptation gains are in-sample and drop Over-folder; safety is stated for the deployed agent though only the turn solution is safe; and the bucketing and overfitting mechanisms are generalised from one variant or a different abstraction. Separately, reproducibility depends on a repository that is not yet public and on seeds that are not listed per table, and one table (Table deep, 100 bb column) needs its provenance stated.

Most required items are rewording and scoping. Three need new runs: fresh-seed evaluation of the adaptation setting (R7), provenance or re-measurement of Table deep (R8), and either in-abstraction evidence for the 200-bucket runs or softer wording (R13). A re-review is required.

### Methodology seat's receipt attestation (adjudication note)

The methodology card's `## Arithmetic Receipts` section uses the `no_recomputable_statistics` attestation. Narrowly, its stated basis checks out: the manuscript reports no p-value, test statistic, degrees of freedom or discrete-scale mean (a search of the source finds only "±1.96 standard errors" and a "one standard error" footnote), so none of the four bounded receipt procedures (p_from_test_statistic, grim, grimmer, n_from_df) has an input. The label itself is misleading, however. The paper does report recomputable statistics (95% intervals, a written-out paired estimator, a pooled value, a control-variate variance reduction, seat-pooled means), and the same card recomputed them by hand in its review body. Those hand checks therefore sit outside the deterministic receipt gate and are declaration-only. In particular, the run sizes behind the pooled 332±58 (50k, 50k, 20k, 20k deals) were inferred by R1, not read from the paper, and the W11 and W14 mismatches rest on R1's hand arithmetic. The attestation is acceptable as a statement that the bounded tools do not apply. It should not be read as "nothing in the paper can be recomputed". This note does not change any score or the decision.

### Blocking Issues (0–3, immutable source order)

| Transport ref | Blocking issue | Source reviewer(s) | Evidence anchor | Resolving roadmap item |
|---------------|----------------|--------------------|-----------------|------------------------|
| R1 | Code, strategy files and scripts are not available; reproducibility claims cannot be checked | EIC W1; R1 W5 | text: Data and Code Availability "\pending{https://github.com/SakD2006/holdem (to be made public, with a" | REV-1 |
| R7 | Adaptation settings tuned and evaluated on the same opponents, seed and runs; reported gains are in-sample | R1 W1; DA M2 | text: Table tradeoff footnote "The last row is the agent of" | REV-11 |
| R9 | Abstract and conclusion quote the unsafe turn-search gain (444) on the highest-baseline deal set for the agent that plays safe search (355±194) | R1 W3; DA M3 | text: Abstract "solving from the turn as well lowers it by another" | REV-13 |

---

## Part 2: Revision Roadmap

> The `Sub-Claim(s)` column carries the Step 1b `sub_claim_id` each item traces to. Items are keyed one-to-one to sub-claims (REV-n = SC-n) and kept in immutable source order: EIC findings first, then R1, R2, R3, then DA rows, each sub-claim placed at its first source reference. Seat labels in the Source column: EIC = Journal-Fit Reviewer, R1 = Methodology, R2 = Domain, R3 = Perspective, DA = Devil's Advocate. Severity and confidence are transported from the cards; DA rows carry the DA's section band.

### Required Revisions (Must Fix)

> **Ordinal contract (#576/#670):** `R<n>` follows immutable roadmap source order filtered to `obligation_class == must_fix`; author-selected display order and triage never enter the derivation. The machine artifact is the closed `revision-roadmap/1.0` core, not an author-editable work list.

| Transport ref | Revision Item | Sub-Claim(s) | Severity | Evidence Anchor | Confidence | Source | Obligation class | Cost scope | Bounded consequence |
|---|---|---|---|---|---|---|---|---|---|
| R1 (REV-1) | Make the repository public, tag the release used for the paper, deposit an archived snapshot with a DOI, and include the strategy files or the exact commands to regenerate them | SC-1 | major | text: Data and Code Availability "(to be made public, with a" | 5 (EIC W1); 5 (R1 W5) | EIC W1; R1 W5 | must_fix | section: Data and Code Availability | method_reproducibility_unresolved; target dataset: code and strategy files |
| R2 (REV-2) | In the abstract and conclusion, say the Slumbot match is too short to separate a level result from published wins or a moderate loss; give raw and adjusted values together; say whether the adjustment was fixed before the match; make the paired LBR improvements the headline evidence | SC-2 | major (EIC W2); DA band MAJOR (M6) | text: Abstract "laptop agent is level within the margin" | 4 (EIC W2); 5 (DA M6) | EIC W2; DA M6 | must_fix | sentence: Abstract, Conclusion | claim_scope_unsupported; target claim: Slumbot parity |
| R3 (REV-4) | Add one table naming each agent configuration (stack depth, river-only vs turn search, safe vs unsafe, adaptation on or off) and the experiments that use it; state in the introduction which claim concerns which configuration and which combinations are unmeasured | SC-4 | minor (EIC W3); DA band MAJOR (M8) | text: Section VII-D "and~\ref{sec:results-safety} are for river re-solving"; DA: Limitations "but have not measured turn search or adaptation there with LBR" | 4 (EIC W3); 4 (DA M8) | EIC W3; DA M8 | must_fix | section: start of Section VII; Introduction | reader_traceability_reduced; target manuscript |
| R4 (REV-6) | State the adaptation result for all four flawed opponents, including Over-folder (45 to 38 bb/100); describe Chameleon as a fixed-schedule style switcher, not an opponent that punishes adaptation | SC-6 | minor (EIC W5); DA band MAJOR (M1) | text: Abstract "multiplies the win rate by two to seven against flawed" | 5 (EIC W5); 5 (DA M1) | EIC W5; DA M1 | must_fix | sentence: Abstract, Introduction | claim_scope_unsupported; target claim: adaptation gains |
| R5 (REV-7) | Reconcile "costs little against sound ones" and the stated Goal with the Hard result (about half the blueprint's win over 60,000 hands), the other small losses, and Table safety ("pure risk"): narrow the Goal, or add a test against an opponent that observes and exploits the layer | SC-7 | minor (EIC W6; R1 W7); DA band MAJOR (M7) | table: Table~\ref{tab:adapt}, row "Hard (60\,000 hands)"; text: "so there it is pure risk" | 4 (EIC W6); 4 (R1 W7); 4 (DA M7) | EIC W6; R1 W7; DA M7 | must_fix | sentence: Abstract, Problem Setting (Goal), Conclusion | claim_scope_unsupported; target claim: cost of adaptation against sound opponents |
| R6 (REV-9) | Complete the funding footnote and the AI-use acknowledgment; remove all \pending placeholders | SC-9 | minor | text: Acknowledgment "\pending{Adjust this statement to match actual use; add anyone" | 5 | EIC W8 | must_fix | sentence: funding footnote, Acknowledgment | editorial_conformance_unmet; target section: Acknowledgment |
| R7 (REV-11) | Re-run the chosen adaptation setting (cap, dead zone) on fresh seeds and report those numbers as the evaluation; ideally add a held-out opponent or a held-out parameterisation (e.g. a Maniac at another aggression rate) | SC-11 | major; DA band MAJOR (M2) | text: Table tradeoff footnote "The last row is the agent of" | 5 (R1 W1); 4 (DA M2) | R1 W1; DA M2 | must_fix | re_analysis: Table adapt, Table tradeoff | evidence_gap_remains; target table: tab:adapt |
| R8 (REV-12) | State the provenance of the Table deep 100 bb Flop (−9) and Turn (190) cells; if carried over from Table streets, re-measure flop-only and turn-only LBR against the 100 bb blueprint with river re-solving | SC-12 | major | table: Table~\ref{tab:deep}, 100 big blinds column, rows Flop and Turn, compared with Table~\ref{tab:streets} row 6x10^7 | 3 | R1 W2 | must_fix | re_analysis: Table deep | evidence_gap_remains; target table: tab:deep |
| R9 (REV-13) | Quote the safe-search paired reduction (355±194), or both figures, in the abstract and conclusion; note that the 513 baseline is the highest of the four runs; state the deal-set selection rule or repeat the paired comparison on a second deal set | SC-13 | major; DA band MAJOR (M3) | text: Abstract "solving from the turn as well lowers it by another" | 4 (R1 W3); 4 (DA M3) | R1 W3; DA M3 | must_fix | sentence: Abstract, Conclusion (re_analysis if a second deal set is run) | claim_scope_unsupported; target claim: turn-search gain |
| R10 (REV-14) | Describe flop results as "no leak found by this responder"; state that a negative round-restricted value is uninformative; report the flop win-probability sample size | SC-14 | major | text: Introduction, contribution 2 "restricted to one betting round shows that our strategies play the flop close to soundly while" | 4 (R1 W4); 4 (R2 W1) | R1 W4; R2 W1 | must_fix | sentence: contribution 2; Where the Blueprint Leaks | claim_scope_unsupported; target claim: flop soundness |
| R11 (REV-15) | Reword "what that round alone gives away": each per-round value is a lower bound on a round-restricted best response, and the values are not additive (917 vs 793) | SC-15 | major | text: §V-B "since the strategy against itself breaks even, what LBR then wins is what that round alone gives away" | 4 (R1 W4); 4 (R2 W1) | R1 W4; R2 W1 (R3 S1 disputed; arbitrated, upheld) | must_fix | sentence: §V-B | interpretive_ambiguity_remains; target claim: per-round LBR semantics |
| R12 (REV-16) | List the seed, configuration and deal-drawing method for every table (streets, resolve, adapt, Slumbot match, the four pooled runs, with their deal counts); describe the second way of drawing deals | SC-16 | major | text: Data and Code Availability "(to be made public, with a" | 5 | R1 W5 | must_fix | section: table footnotes or an appendix | method_reproducibility_unresolved; target manuscript |
| R13 (REV-17) | Give in-abstraction evidence for the 200-bucket strategies (e.g. 6×10^7 vs 2×10^7 with duplicate deals) or soften "overfits" to "grows more exploitable"; acknowledge the alternative that earlier-street changes reshape river ranges | SC-17 | minor (R1 W6); DA band MAJOR (M4) | text: Where the Blueprint Leaks footnote "These matches used the earlier 50-bucket abstraction." | 4 (R1 W6); 4 (DA M4) | R1 W6; DA M4 | must_fix | re_analysis: Where the Blueprint Leaks (or sentence, if softened) | evidence_gap_remains; target claim: overfitting diagnosis |
| R14 (REV-19) | Restrict "richer river buckets do not help" and "bucketing itself" to the OCHS variant tested, or test at least one more bucket count or feature | SC-19 | minor (R1 W7; R2 W9); DA band MAJOR (M5) | text: §VIII "The leak does not come from what a bucket knows, but from bucketing itself"; Abstract "and richer river buckets do not help" | 4 (R1 W7); 3 (R2 W9); 4 (DA M5) | R1 W7; R2 W9; DA M5 | must_fix | sentence: Abstract; Fixing the River | claim_scope_unsupported; target claim: bucketing mechanism |
| R15 (REV-30) | State that leak-location claims hold within the betting abstraction (LBR uses the strategy's own bet sizes); optionally add an LBR with the standard action set (fold, call, pot, all-in) on the flop | SC-30 | major | text: §V-B "LBR uses the strategy's own bet sizes." | 4 | R2 W2 | must_fix | sentence: §V-B, Introduction, Conclusion (re_analysis if the extra LBR is run) | claim_scope_unsupported; target claim: where the strategy leaks |
| R16 (REV-31) | Scope every safety statement (abstract, contribution 3, conclusion, "Safe re-solving is therefore the default") to the turn solution within its subgame abstraction; optionally make the river re-solve safe using the turn solution's counterfactual values | SC-31 | major | text: §XI Conclusion "with a Maxmargin gadget the turn solution keeps the hands a wrong belief leaves out close to their equilibrium values" | 5 | R2 W3 | must_fix | sentence: Abstract, contribution 3, Conclusion | claim_scope_unsupported; target claim: safety of the deployed agent |
| R17 (REV-38) | Soften or delete the one-line transfer claim, or add a short discussion naming the transferable mechanisms (stage-restricted best response, gain differencing, abstraction overfitting), the assumptions each needs, and one adjacent-domain example | SC-38 | major | text: §IX Ethics and Broader Impact "The methods also apply to other settings with hidden information" | 4 | R3 W1 | must_fix | section: §IX sentence or a new Discussion subsection | claim_scope_unsupported; target claim: transfer beyond poker |

### Suggested Revisions (Should Fix)

| Transport ref | Revision Item | Sub-Claim(s) | Severity | Evidence Anchor | Confidence | Source | Obligation class | Cost scope | Bounded consequence |
|---|---|---|---|---|---|---|---|---|---|
| S1 (REV-3) | Make interval widths visible in Table I (column or footnote) so the Slumbot row does not read as parity with ReBeL, Supremus and AlphaHoldem | SC-3 | major | text: Abstract "laptop agent is level within the margin" (Table I positioning) | 4 | EIC W2 (R2 S3 disputed; arbitrated) | should_fix | sentence: Table I footnote | interpretive_ambiguity_remains; target table: Table I |
| S2 (REV-5) | Qualify "the only one that adapts" (e.g. "the only one in Table I with an optional adaptation layer, evaluated against synthetic opponents"); note ACPC implicit-modelling agents | SC-5 | minor | text: Section II-F "it is the only one that adapts to opponents" | 4 (EIC W4); 4 (R2 W10) | EIC W4; R2 W10 | should_fix | sentence: Section II-F | claim_scope_unsupported; target claim: positioning |
| S3 (REV-8) | Change "checked against published values" to "published or independently computed values" (Leduc value has no published source) | SC-8 | minor | text: Section I "every component is checked against" | 5 | EIC W7 | should_fix | sentence: Section I | claim_scope_unsupported; target claim: validation |
| S4 (REV-10) | Consider moving secondary passages (Over-folder history, earlier simulation-based layer, first 1,000-hand Slumbot match, parameter grid) to supplementary material | SC-10 | minor | text: Section I "Our contributions are:" | 3 | EIC W9 | consider | section: several | reader_traceability_reduced; target manuscript |
| S5 (REV-18) | Report each "no measurable cost" difference with its interval (stacks, safe search, adaptation), and either pre-state a smallest effect of interest or write "not distinguishable at this sample size" | SC-18 | minor | text: Section A Deeper Game "Doubling the stacks therefore costs no measurable" | 4 | R1 W7 | should_fix | sentence: A Deeper Game, Limitations, Abstract, Conclusion | claim_scope_unsupported; target claim: no-cost statements |
| S6 (REV-20) | Centre the Slumbot control variate per seat, or interpret only the raw by-seat rows; drop the big-blind flop-play inference from the adjusted seat gap | SC-20 | minor | text: Section Against Slumbot "By seat, the agent did better on the button ($+197\pm266$) than" | 4 | R1 W8 | should_fix | re_analysis: Against Slumbot | interpretive_ambiguity_remains; target claim: by-seat result |
| S7 (REV-21) | Report a β-adjusted (cross-fitted) control-variate estimate as a sensitivity check | SC-21 | minor | text: Section Against Slumbot "Subtracting it hand by hand is a control" | 4 | R1 W9 | consider | re_analysis: Against Slumbot | evidence_gap_remains; target claim: Slumbot interval |
| S8 (REV-22) | Give the exact count of excluded Slumbot hands, each one's pot and street at cut-off, a worst-case sensitivity analysis, and the stopping rule for 30,000 hands | SC-22 | minor | text: Section Against Slumbot "At most nine hands were cut" | 4 | R1 W10 | should_fix | section: Against Slumbot | reporting_requirement_unmet; target claim: Slumbot result |
| S9 (REV-23) | Correct the deals-versus-hands unit (100,000 deals / 200,000 hands vs "100,000 hands per value") | SC-23 | minor | text: Table resolve footnote "iterations; 100\,000 hands per value." | 4 | R1 W11 | should_fix | sentence: Table resolve footnote | reporting_requirement_unmet; target table: tab:resolve |
| S10 (REV-24) | Give intervals for win-rate multiples (delta method or bootstrap), pair the with/without-adaptation matches where possible, and tabulate the component ablations | SC-24 | minor | text: Section Opponent Adaptation results "Against the three opponents with large flaws the layer multiplies the win rate: by 7.3 against" | 4 | R1 W12 | should_fix | re_analysis: Opponent Adaptation | evidence_gap_remains; target table: tab:adapt |
| S11 (REV-25) | Report the pooled corrected seeding-pitfall value with its margin; state which experiments and trained artefacts were regenerated after the seeding fix | SC-25 | minor | text: Section A Pitfall in Seeding Parallel Generators "appeared to win $17.7\pm4.6~\bbh$ across eight" | 4 | R1 W13 | should_fix | sentence: Seeding pitfall section | method_reproducibility_unresolved; target section: seeding pitfall |
| S12 (REV-26) | Reconcile the compute figures (core-seconds per deal, CPU vs wall × cores) and give the 200 bb configuration's cost separately | SC-26 | minor | text: Section Searching From the Turn "The run with it took 12.3~hours on twelve cores, about 10 core-seconds" | 3 | R1 W14 | should_fix | section: Table compute, Searching From the Turn | reporting_requirement_unmet; target table: tab:compute |
| S13 (REV-27) | Give each cell of Table streets its own interval and add paired differences between training lengths where deals are shared | SC-27 | minor | text: Table streets footnote "Margins are the largest 95\% interval in each row." | 4 | R1 W15 | consider | re_analysis: Table streets | reader_traceability_reduced; target table: tab:streets |
| S14 (REV-28) | For the central overfitting trend, train further blueprints per length on separate streams and report the spread | SC-28 | minor | text: Limitations "Most results come from one seed." | 4 | R1 W16 | consider | new_data: Where the Blueprint Leaks | evidence_gap_remains; target claim: overfitting trend |
| S15 (REV-29) | Present per-round LBR as a diagnostic variant of Lisý and Bowling's LBR rather than a new method | SC-29 | major | text: §V-B "since the strategy against itself breaks even, what LBR then wins is what that round alone gives away" | 4 | R2 W1 | should_fix | sentence: contribution 2, §II-D | claim_scope_unsupported; target claim: novelty of per-round LBR |
| S16 (REV-32) | Credit Ganzfried and Sandholm's endgame solving where river re-solving is introduced and in contribution 3; cite Brown and Sandholm 2017 for "unsafe subgame solving" | SC-32 | minor | text: §IV-E "This is unsafe re-solving~\cite{brown2018}: it trusts the opponent's range." | 5 | R2 W4 | should_fix | sentence: §IV-E, contribution 3 | claim_scope_unsupported; target section: Related Work |
| S17 (REV-33) | Reframe the seeding pitfall as a reproducibility warning with credit to the parallel-generator literature (splittable and counter-based generators) | SC-33 | minor | text: §I contribution 4 "seeding parallel random number generators by combining a seed with a thread index makes streams that are shifted copies of each other" | 4 | R2 W5 (EIC S3, R3 S2 disputed; arbitrated) | should_fix | sentence: Abstract, contribution 4 | claim_scope_unsupported; target claim: seeding contribution |
| S18 (REV-34) | Reword convergence statements as empirical expectations in the abstract game (imperfect recall; Hogwild! supports an analogy, not a result) | SC-34 | minor | text: §IV-C "occasional lost updates add little to the sampling noise~\cite{recht2011}" | 4 | R2 W6 | should_fix | sentence: §IV-C | claim_scope_unsupported; target claim: convergence |
| S19 (REV-35) | Label the M(c)-normalised Maxmargin gadget as a variant and justify that the believed range "plays no part" under it | SC-35 | minor | equation: Eq. (10), margin m(c) divided by M(c) | 3 | R2 W7 | consider | sentence: §IV (Maxmargin) | interpretive_ambiguity_remains; target section: turn search |
| S20 (REV-36) | Word the 0.11 big-blind safety figure as one illustrative case (one board, one line, one belief, 200-iteration reference), not a general bound | SC-36 | minor | table: Table VII (tab:safe), Worst hand and Over the true range columns | 4 | R2 W8 | should_fix | sentence: contribution 3, Table safe discussion | claim_scope_unsupported; target table: tab:safe |
| S21 (REV-37) | Fix related-work unevenness: the abstract's opening sentence vs Pluribus's single server; add DeepStack to Table I; cite the 2018 Slumbot agent appropriately | SC-37 | minor | text: Abstract "Superhuman poker agents compute approximate equilibria on large clusters and do not adapt to opponents." | 4 | R2 W10 | should_fix | sentence: Abstract, Table I, references | claim_scope_unsupported; target section: Related Work |
| S22 (REV-39) | Add an evaluation block to the compute table (LBR per 100,000 deals with and without turn search, Slumbot match hours, arena throughput) and one total for reproducing the paper | SC-39 | minor | text: §VII-I "What the numbers show is that the full pipeline, including" | 4 | R3 W2 | should_fix | section: Table compute | reporting_requirement_unmet; target table: tab:compute |
| S23 (REV-40) | Argue the release decision in the ethics section: what low cost changes about misuse, whether strategy files are distributed, licence terms, detection signatures, residual risk | SC-40 | major | text: §IX "runs only inside its own game on a local network, with no real money and no connection to" | 3 | R3 W3 (EIC S6 disputed; arbitrated) | should_fix | section: §IX | reporting_requirement_unmet; target section: Ethics and Broader Impact |
| S24 (REV-41) | Gloss the structure of a hand (four betting rounds, button and big blind, range, limp, check-down) in §III or the notation table | SC-41 | minor | absence: §III Problem Setting; checked §III, Table tab:notation, §II-D, §V-B and §VII-H | 4 | R3 W4 (EIC review body disputed; arbitrated) | should_fix | sentence: §III | reader_traceability_reduced; target section: Problem Setting |
| S25 (REV-42) | Measure LBR for two or three adaptation cap settings to give a gain-versus-exposure curve | SC-42 | minor | table: Table tab:safety (single cap 0.6, dead zone 0.1) | 3 | R3 W5 | consider | new_data: What Adaptation Costs in Safety | evidence_gap_remains; target table: tab:safety |
| S26 (REV-43) | Report decision-time distributions from the 30,000-hand Slumbot log and note that the 12 cores are fully occupied during a turn decision | SC-43 | minor | text: Table tab:compute footnote "decision times over 60 hands against the Solid bot" | 3 | R3 W6 | consider | re_analysis: Table compute | evidence_gap_remains; target table: tab:compute |

### Source-Traceability Checklist

> Preserve source order and do not suggest a work order. Author triage is collected later as an explicit, complete sidecar.

- [ ] R1 — obligation `must_fix`: release code, strategy files and an archived snapshot (EIC W1, R1 W5)
- [ ] R2 — obligation `must_fix`: reframe the Slumbot result in abstract and conclusion (EIC W2, DA M6)
- [ ] S1 — obligation `should_fix`: make interval widths visible in Table I (EIC W2)
- [ ] R3 — obligation `must_fix`: configuration table and per-claim configuration statement (EIC W3, DA M8)
- [ ] S2 — obligation `should_fix`: qualify "the only one that adapts" (EIC W4, R2 W10)
- [ ] R4 — obligation `must_fix`: include Over-folder; describe Chameleon accurately (EIC W5, DA M1)
- [ ] R5 — obligation `must_fix`: reconcile "costs little against sound ones" and the Goal with Hard and Table safety (EIC W6, R1 W7, DA M7)
- [ ] S3 — obligation `should_fix`: "published or independently computed values" (EIC W7)
- [ ] R6 — obligation `must_fix`: complete funding and AI-use placeholders (EIC W8)
- [ ] S4 — obligation `consider`: shorten by moving secondary passages (EIC W9)
- [ ] R7 — obligation `must_fix`: fresh-seed (and held-out) evaluation of adaptation (R1 W1, DA M2)
- [ ] R8 — obligation `must_fix`: provenance or re-measurement of Table deep 100 bb cells (R1 W2)
- [ ] R9 — obligation `must_fix`: lead with safe-search gain; baseline position; deal-set rule (R1 W3, DA M3)
- [ ] R10 — obligation `must_fix`: flop "no leak found by this responder" (R1 W4, R2 W1)
- [ ] R11 — obligation `must_fix`: per-round values are lower bounds, not shares (R1 W4, R2 W1)
- [ ] R12 — obligation `must_fix`: per-table seeds, configurations, deal counts (R1 W5)
- [ ] R13 — obligation `must_fix`: in-abstraction evidence for 200-bucket runs or softer wording (R1 W6, DA M4)
- [ ] S5 — obligation `should_fix`: intervals for "no measurable cost" statements (R1 W7)
- [ ] R14 — obligation `must_fix`: restrict bucketing claims to the OCHS variant (R1 W7, R2 W9, DA M5)
- [ ] S6 — obligation `should_fix`: per-seat control variate (R1 W8)
- [ ] S7 — obligation `consider`: β-adjusted estimate (R1 W9)
- [ ] S8 — obligation `should_fix`: excluded hands and stopping rule (R1 W10)
- [ ] S9 — obligation `should_fix`: deals vs hands unit (R1 W11)
- [ ] S10 — obligation `should_fix`: intervals for multiples; ablation table (R1 W12)
- [ ] S11 — obligation `should_fix`: seeding-pitfall margins and regenerated artefacts (R1 W13)
- [ ] S12 — obligation `should_fix`: reconcile compute figures (R1 W14)
- [ ] S13 — obligation `consider`: per-cell intervals in Table streets (R1 W15)
- [ ] S14 — obligation `consider`: training-run spread (R1 W16)
- [ ] S15 — obligation `should_fix`: per-round LBR as a variant of Lisý and Bowling (R2 W1)
- [ ] R15 — obligation `must_fix`: scope leak claims to the betting abstraction (R2 W2)
- [ ] R16 — obligation `must_fix`: scope safety statements to the turn solution (R2 W3)
- [ ] S16 — obligation `should_fix`: credit endgame solving; correct the unsafe-solving citation (R2 W4)
- [ ] S17 — obligation `should_fix`: reframe the seeding pitfall with credit (R2 W5)
- [ ] S18 — obligation `should_fix`: convergence wording (R2 W6)
- [ ] S19 — obligation `consider`: label the Maxmargin variant (R2 W7)
- [ ] S20 — obligation `should_fix`: safety figure as one illustrative case (R2 W8)
- [ ] S21 — obligation `should_fix`: related-work fixes (R2 W10)
- [ ] R17 — obligation `must_fix`: substantiate or soften the transfer claim (R3 W1)
- [ ] S22 — obligation `should_fix`: evaluation cost in the compute table (R3 W2)
- [ ] S23 — obligation `should_fix`: argue the release decision in the ethics section (R3 W3)
- [ ] S24 — obligation `should_fix`: gloss hand structure (R3 W4)
- [ ] S25 — obligation `consider`: adaptation gain-vs-exposure curve (R3 W5)
- [ ] S26 — obligation `consider`: decision times from the Slumbot log (R3 W6)

### Response Letter Template

Please respond to every item above, R1 to R17 and S1 to S26, using the format of `templates/revision_response_template.md` (in the academic-paper-reviewer skill): for each item, quote it, state whether you accepted, partly accepted or declined it, describe the change with its location in the revised manuscript, and give reasons for any decline. Declines remain visible to the re-review panel; they are not forbidden.

---

## Part 3: Reviewer Report Summary (Appendix)

### Journal-Fit Review Report Summary
- Recommendation: preliminary signal "minor-to-major revision" (card's own words) | Confidence: per-finding 3 to 5
- Scores: D5 warn, D6 warn.
- Key Point: In scope and an original contribution for IEEE Access (cheap open pipeline, street-level diagnostic, measured fix, measured cost of adaptation), but the abstract and Table I frame the Slumbot match as parity, sections measure different agent configurations, and the availability, funding and acknowledgment statements are still placeholders.

### Reviewer 1 (Methodology) Summary
- Recommendation: none stated (score-only card) | Confidence: per-finding 3 to 5
- Scores: D1 warn, D3 warn.
- Key Point: Statistics are better than usual for the area and the core numbers recompute correctly, but adaptation settings are evaluated in-sample, the headline turn-search gain is the unsafe variant on the highest baseline, a Table deep column may reuse measurements from another configuration, and seeds and code are not yet available. Receipt path: `no_recomputable_statistics` attestation (see adjudication note in Part 1).

### Reviewer 2 (Domain) Summary
- Recommendation: none stated (score-only card) | Confidence: per-finding 3 to 5
- Scores: D2 warn.
- Key Point: No factual error invalidates a core result; the solvers and the Slumbot hedging are correct, but per-round LBR values, safety of the deployed agent and bet-size-restricted LBR are worded more strongly than the evidence or the safe-solving literature supports, and endgame solving and parallel-RNG work are not credited.

### Reviewer 3 (Perspective) Summary
- Recommendation: none stated (score-only card) | Confidence: per-finding 3 to 4
- Scores: D4 warn.
- Key Point: An unusually honest systems paper with budgetable costs, but its transferable lessons are asserted in one line, the cost accounting omits evaluation, and the ethics section does not argue the release decision for a cheap agent.

### Devil's Advocate Summary
- Recommendation: N/A — findings only
- Scores: D3 block (repairable).
- Key Challenge: No unresolved Critical challenge. The DA raised no CRITICAL; its eight MAJOR rows argue that, taken together, abstract-level claims (adaptation gains, turn-search gain, Slumbot parity, overfitting and bucketing mechanisms, safety) state the favourable reading of hedged results, and that the title's three parts are evaluated on different agents. Two DA prose points not tabled as rows (the "more than halves" comparison of one run with a four-run pool; no check that lower street-LBR means more wins against a strong opponent) are not carried into the roadmap because they do not trace to a DA row or a seat W-finding.

### Step 1b Weakness Sub-Claim Inventory

Positions are listed for seats that raised, corroborated or disputed a sub-claim; every seat not listed for a sub-claim is `not-mentioned` (silence, not opposition). Severity and confidence are transported from the cards. DA rows are listed for traceability and do not count toward consensus.

| sub_claim_id | parent_weakness | reviewer_id | position | evidence_pointer | severity | confidence |
|---|---|---|---|---|---|---|
| SC-1 | EIC W1 / R1 W5 availability | EIC | raised | W1, Data and Code Availability | major | 5 |
| SC-1 | | R1 | corroborated | W5, Data and Code Availability | major | 5 |
| SC-2 | EIC W2 Slumbot framing (abstract) | EIC | raised | W2, Abstract | major | 4 |
| SC-2 | | DA | corroborated | M6 | MAJOR | 5 |
| SC-3 | EIC W2 Slumbot framing (Table I) | EIC | raised | W2, positioning table | major | 4 |
| SC-3 | | R2 | disputed | S3 and review body ("is fair") | — | — |
| SC-4 | EIC W3 configurations | EIC | raised | W3, Section VII-D | minor | 4 |
| SC-4 | | DA | corroborated | M8 | MAJOR | 4 |
| SC-5 | EIC W4 "only one that adapts" | EIC | raised | W4, Section II-F | minor | 4 |
| SC-5 | | R2 | corroborated | W10 | minor | 4 |
| SC-6 | EIC W5 Over-folder in abstract | EIC | raised | W5, Abstract | minor | 5 |
| SC-6 | | DA | corroborated | M1 | MAJOR | 5 |
| SC-7 | EIC W6 Hard / costs little | EIC | raised | W6, Table adapt Hard row | minor | 4 |
| SC-7 | | R1 | corroborated | W7 (Over-folder −7, Hard −17) | minor | 4 |
| SC-7 | | DA | corroborated | M7 | MAJOR | 4 |
| SC-8 | EIC W7 published values | EIC | raised | W7, Section I | minor | 5 |
| SC-9 | EIC W8 placeholders | EIC | raised | W8, Acknowledgment | minor | 5 |
| SC-10 | EIC W9 length | EIC | raised | W9, Section I | minor | 3 |
| SC-11 | R1 W1 adaptation in-sample | R1 | raised | W1, Table tradeoff footnote | major | 5 |
| SC-11 | | DA | corroborated | M2 | MAJOR | 4 |
| SC-12 | R1 W2 Table deep reuse | R1 | raised | W2, Table deep vs Table streets | major | 3 |
| SC-13 | R1 W3 turn-search headline | R1 | raised | W3, Abstract | major | 4 |
| SC-13 | | DA | corroborated | M3 | MAJOR | 4 |
| SC-14 | R1 W4 / R2 W1 flop soundness | R1 | raised | W4, contribution 2 | major | 4 |
| SC-14 | | R2 | corroborated | W1, §V-B | major | 4 |
| SC-15 | R1 W4 / R2 W1 additivity | R1 | raised | W4 (917 vs 793) | major | 4 |
| SC-15 | | R2 | corroborated | W1 (not additive) | major | 4 |
| SC-15 | | R3 | disputed | S1 ("attributable to the stage") | — | — |
| SC-16 | R1 W5 per-table seeds | R1 | raised | W5 | major | 5 |
| SC-17 | R1 W6 overfitting leg | R1 | raised | W6, 50-bucket footnote | minor | 4 |
| SC-17 | | DA | corroborated | M4 | MAJOR | 4 |
| SC-18 | R1 W7 absence of evidence | R1 | raised | W7, A Deeper Game | minor | 4 |
| SC-19 | R1 W7 / R2 W9 bucketing | R1 | raised | W7 bullet "Richer river buckets" | minor | 4 |
| SC-19 | | R2 | corroborated | W9, §VIII | minor | 3 |
| SC-19 | | DA | corroborated | M5 | MAJOR | 4 |
| SC-20 | R1 W8 per-seat CV | R1 | raised | W8 | minor | 4 |
| SC-21 | R1 W9 CV coefficient | R1 | raised | W9 | minor | 4 |
| SC-22 | R1 W10 excluded hands | R1 | raised | W10 | minor | 4 |
| SC-23 | R1 W11 deals vs hands | R1 | raised | W11 | minor | 4 |
| SC-24 | R1 W12 multiples | R1 | raised | W12 | minor | 4 |
| SC-25 | R1 W13 seeding margins | R1 | raised | W13 | minor | 4 |
| SC-26 | R1 W14 compute | R1 | raised | W14 | minor | 3 |
| SC-27 | R1 W15 row-max margins | R1 | raised | W15 | minor | 4 |
| SC-28 | R1 W16 single run | R1 | raised | W16 | minor | 4 |
| SC-29 | R2 W1 novelty | R2 | raised | W1 (variant of Lisý and Bowling) | major | 4 |
| SC-30 | R2 W2 own bet sizes | R2 | raised | W2, §V-B | major | 4 |
| SC-31 | R2 W3 safety scope | R2 | raised | W3, Conclusion | major | 5 |
| SC-32 | R2 W4 endgame credit | R2 | raised | W4, §IV-E | minor | 5 |
| SC-33 | R2 W5 seeding framing | R2 | raised | W5, contribution 4 | minor | 4 |
| SC-33 | | EIC | disputed | S3 ("of broad interest") | — | — |
| SC-33 | | R3 | disputed | S2 ("field-general lesson") | — | — |
| SC-34 | R2 W6 convergence | R2 | raised | W6, §IV-C | minor | 4 |
| SC-35 | R2 W7 Maxmargin | R2 | raised | W7, Eq. (10) | minor | 3 |
| SC-36 | R2 W8 safety test as bound | R2 | raised | W8, Table VII | minor | 4 |
| SC-37 | R2 W10 related work | R2 | raised | W10, Abstract | minor | 4 |
| SC-38 | R3 W1 transfer | R3 | raised | W1, §IX | major | 4 |
| SC-39 | R3 W2 evaluation cost | R3 | raised | W2, §VII-I | minor | 4 |
| SC-40 | R3 W3 ethics | R3 | raised | W3, §IX | major | 3 |
| SC-40 | | EIC | disputed | S6 ("Ethics and broader impact addressed") | — | — |
| SC-41 | R3 W4 glossary | R3 | raised | W4, absence §III | minor | 4 |
| SC-41 | | EIC | disputed | review body ("explains each poker-specific quantity") | — | — |
| SC-42 | R3 W5 safety curve | R3 | raised | W5, Table safety | minor | 3 |
| SC-43 | R3 W6 decision times | R3 | raised | W6, Table compute footnote | minor | 3 |

Dispositions (non-DA counts over 4): corroborated (agree 2, conflict 0): SC-1, SC-5, SC-7, SC-14, SC-19. SPLIT (conflict ≥ 1): SC-3, SC-15, SC-33, SC-40, SC-41. All others: single-reviewer findings (agree 1, conflict 0).

## Attachment: Suggested-Reference Check (advisory, #1001)

Suggested-reference check (script output, not a reviewer finding; #1001)
Seats read: R2, R3 (partial).
Not read:
- R2: the report has no suggested-references block.
- R3: the report has no suggested-references block.
No suggested reference could be read.

## Attachment: Reviewer Claim Check (advisory, #1002)

The judge answered 49 of 49 findings from 5 reviewers: it marked 2 as contradicted, and 1 cannot be checked from the manuscript alone.

The judge marked these findings as contradicted by the manuscript. The script checked only the words of each quote: that they occur in the manuscript, or, for words the finding quotes, that they do not. The judge gave the locations, and the script did not check them. Read each quote to decide:
- Reviewer 1 · W13: Seeding-pitfall margins are not like for like, and the scope of the old generator is unclear
  > “Results in this article use the corrected generator.” (Section V-C, A Pitfall in Seeding Parallel Generators, last sentence)
- Reviewer 2 · W3: Safety claims are stated for the deployed agent, but only the turn solution is safe
  > “Solving the river during play removes the leak and more than halves exploitability after the flop; solving from the turn as well lowers it by another 444 milli-big-blinds per hand.” (Abstract)

The author decides what to do with each row. This check does not change the decision, the consensus counts, or the Revision Roadmap. The judge is the session model; as this judge, the #1002 contrast test passed Claude Opus 5.5 and Claude Fable 5.1 (gpt-6-astra and Gemini 4 Argon passed it in part one, through other transports); other models are untested.

## Attachment: Acronym Check (advisory, #849)

(Run on a pandoc plain-text conversion of manuscript.tex.)

### Acronym check (advisory; no reply needed)
Coverage: body (partial)
Not in this input: English abstract, Chinese abstract.
Not checked:
- Body, line 15: NLHE (the initials before its parentheses do not spell it)
- Body, line 37: MCCFR (the initials before its parentheses do not spell it)
- Body, line 88: CFR (the initials before its parentheses do not spell it)
- Body, line 147: AIVAT (the initials before its parentheses do not spell it)
- Body, line 252: LBR (the initials before its parentheses do not spell it)
- Body, line 1307: IJCAI (the initials before its parentheses do not spell it)
- Body, line 1335: ICML (the initials before its parentheses do not spell it)
- Body, line 1399: AAMAS (the initials before its parentheses do not spell it)
- Body, line 1416: AAAI (the initials before its parentheses do not spell it)
- Body, line 1424: UAI (the initials before its parentheses do not spell it)
- Body, line 1461: OOPSLA (the initials before its parentheses do not spell it)

| Scope | Line | Rule | Acronym | Uses |
|---|---|---|---|---|
| Body | 97 | Not defined | DREAM | 2 |
| Body | 110 | Not defined | ReBeL | 5 |
| Body | 312 | Not defined | MB | 1 |
| Body | 338 | Not defined | WALK | 4 |
| Body | 547 | Not defined | FP | 2 |
| Body | 584 | Not defined | XOR | 2 |
| Body | 1330 | Not defined | VR | 1 |
| Body | 1335 | Not defined | PMLR | 2 |
| Body | 1346 | Not defined | NL | 1 |
| Body | 1349 | Not defined | WS | 1 |
| Body | 1442 | Not defined | ACM | 2 |
