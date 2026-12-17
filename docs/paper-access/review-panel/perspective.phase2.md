contract_role: perspective
## Dimension Scores

### D1: methodology_rigor
score: not_assessed

### D2: domain_accuracy
score: not_assessed

### D3: argumentative_coherence
score: not_assessed

### D4: cross_disciplinary_relevance
score: warn
trigger: "Transfer beyond poker is mentioned only in passing or left implicit with no stated assumptions"

### D5: writing_and_structure
score: not_assessed

### D6: venue_fit_and_contribution
score: not_assessed

## Review Body

I write as a researcher in AI on modest computing budgets and in applied multi-agent decision-making (negotiation, security games). I may not know every convention of computer poker, so my comments concern what a reader from a neighbouring field can take away, whether the low-cost claim would let another group budget the work, and the practical and ethical side of releasing the agent.

Overall, this is an unusually honest systems paper for an outsider to read. Costs are reported in hours and seconds, not only as iteration counts, the comparison with Pluribus is explicitly framed as one of cost and not strength, and the price of adaptation is measured rather than asserted. Several of its ideas are useful well beyond poker: splitting exploitability by decision stage, the generator-seeding pitfall, and differencing two valuations so that a model's bias does not pass for an opportunity. The paper never says so, though. Its only claim of transfer is one unsupported sentence in the ethics section. The cost accounting covers training and play but not the evaluation that dominates the wall-clock budget. The ethics section stops short of mitigations, even though a cheap, laptop-scale agent is exactly what changes misuse risk. None of this makes the paper unsound in its own domain, so D4 is warn, not block: the generality remark is made in passing rather than claimed as a contribution, the cost figures are not contradicted, only incomplete, and misuse is considered, only briefly.

### Strengths

#### S1: Exploitability split by stage is a reusable diagnostic
**Evidence Anchor**: text: §I contributions, item 2 "A street-level diagnosis of exploitability."
Letting the best responder deviate on one stage only, while the strategy plays itself elsewhere, turns one number into a map of where the losses come from. The same construction works in any sequential game with stages, such as multi-round security patrols or multi-offer negotiation. It needs only that the strategy breaks even against itself, so what the responder wins is attributable to the stage it was allowed to change.

#### S2: The seeding pitfall is a field-general lesson with a test
**Evidence Anchor**: text: §V-C "Hashing seed and index together before seeding removes the overlap"
Any parallel Monte Carlo evaluation (simulation-based security evaluation, multi-agent RL rollouts) can hit this failure. The paper shows its concrete effect, a spurious 17.7 bb/100 edge, and gives a regression test. This is the kind of lesson that adjacent fields can lift directly.

#### S3: Training and play costs are reported in budgetable units
**Evidence Anchor**: table: Table tab:compute (Training and Play Cost of Our Blueprint and of Pluribus)
Core-hours, wall-clock time, memory, file sizes, and median and 99th-percentile decision times are given side by side, with the caveat that cost is not strength. For a lab with a modest budget this is the table that matters, and it is rarely this explicit in the field.

#### S4: The cost of adaptation is measured and stated plainly
**Evidence Anchor**: text: §VII-K "so there it is pure risk"
The authors do not stop at win rates against their own opponents. They measure how much easier the adaptive agent becomes to exploit, and they concede that against sound opponents the layer only adds risk. That framing (gain against flawed opponents, exposure against a knowing one) is the robustness against exploitation trade-off that security-games readers will recognise.

#### S5: The information boundary matches a human player's
**Evidence Anchor**: text: §III "An agent receives exactly what a human player's client receives"
Limiting the agent, and its opponent model, to what a person at the table could see is a fairness constraint with practical value for any deployment where agents and humans share an interface. It is also checked by a test, not only stated.

### Weaknesses

### W1: The reusable lessons beyond poker are asserted in one line and never worked out
**Severity**: Major
**Evidence Anchor**: text: §IX Ethics and Broader Impact "The methods also apply to other settings with hidden information"
**Confidence**: 4 (my own field is the claimed target domain: negotiation and security games)
The only statement of transfer sits in the ethics section, with no assumptions and no argument. What actually carries over is specific and worth stating. (a) Stage-restricted best response requires a stage structure and a cheap local responder. (b) The gain-differencing rule (observed minus believed valuation, Eq. gain) applies wherever the decision model is known to be biased. (c) Overfitting to an abstraction, here card buckets, appears whenever a fixed state aggregation meets an opponent with finer information. Each also has a limit outside poker: in security games the defender usually commits to a strategy, the attacker observes it, and payoffs are not zero-sum, so neither the equilibrium guarantee nor LBR's break-even argument applies directly. Minimum remedy: delete or soften the sentence. Stronger and more valuable: a short discussion subsection naming the two or three transferable mechanisms, the assumptions each needs (two-player zero-sum, stage structure, observable public actions), and one concrete adjacent-domain example. Relevant points of contact include Stackelberg security games (for example the work of Tambe and colleagues) and repeated-negotiation agents with opponent modeling (for example the ANAC competition literature), which the related-work section does not touch.

### W2: Evaluation cost, the dominant wall-clock cost, is left out of the cost accounting
**Severity**: Minor
**Evidence Anchor**: text: §VII-I "What the numbers show is that the full pipeline, including"
**Confidence**: 4 (budgeting compute for replication is my core interest; the figures are taken from the paper itself)
The sentence claims that the whole pipeline, diagnosis included, fits on a student's hardware, but Table tab:compute and the "three cents" figure cover only abstraction and blueprint training (about 12 minutes). The diagnosis is what costs time, as the paper's own figures show: the turn-search LBR run took 12.3 hours on twelve cores, a 100,000-deal run would take about 28 hours, and the 30,000-hand Slumbot match at about 775 hands an hour is roughly 39 hours. All of these still run on one laptop, so the claim survives, but a replicating group needs the total. Remedy: add an "evaluation" block to the compute table (LBR per 100,000 deals with and without turn search, Slumbot match hours, arena throughput) and a single total for reproducing the paper's tables.

### W3: The ethics section does not weigh what low cost changes about misuse, and offers no mitigations
**Severity**: Major
**Evidence Anchor**: text: §IX "runs only inside its own game on a local network, with no real money and no connection to"
**Confidence**: 3 (practical and ethics judgment, not a poker-specific technical claim)
The defence rests on the agent running only in its own local game. However, the paper itself describes a client that turns an outside service's API (Slumbot's) into the agent's own server messages, so connecting to another site is a small adapter, not a barrier. Low cost and an open release are the paper's selling points, and they are exactly what lowers the barrier to bot use on real-money platforms: about 12 minutes of training on a consumer laptop, play level with Slumbot within a wide margin, and an adaptation layer whose largest gains come against weak, recreational-style opponents. The section should weigh this directly. Possible mitigations would make it proportionate: whether trained strategy files are distributed or only code, a licence restricting use on real-money sites, the agent's timing and sizing signatures relative to bot-detection practice, and a statement of the residual risk the authors accept. I am not asking the authors to withhold the code. I am asking that the release decision be argued.

### W4: Core poker terms are not glossed for a broad engineering readership
**Severity**: Minor
**Evidence Anchor**: absence: §III Problem Setting — expected a short gloss of the betting rounds (preflop, flop, turn, river), button and big blind, range, limp and check-down; checked §III, Table tab:notation, §II-D, §V-B and §VII-H
**Confidence**: 4 (I read as a non-poker specialist)
The units (bb/100, mbb/hand) and exploitability are defined carefully, but the structure of a hand is not. A reader outside poker cannot tell that the river is the last of four betting rounds with one card dealt, or why acting first after the flop matters in the seat analysis. Three or four sentences in §III, or a few rows added to the notation table, would make Sections IV to VII readable to IEEE Access's general audience.

### W5: The safety cost of adaptation is measured at one setting only, so no trade-off curve is available
**Severity**: Minor
**Evidence Anchor**: table: Table tab:safety (LBR against the Expert agent with notes, single cap 0.6 and dead zone 0.1 setting)
**Confidence**: 3 (suggestion from robustness and exploitation work; feasibility judged from the paper's stated LBR costs)
Table tab:tradeoff varies the cap and dead zone against win rates, but exploitability is measured only for the final setting. For readers from security and negotiation, the reusable product is the frontier between gain against flawed opponents and exposure to a knowing one: for example, does a cap of 0.15, which already earns half the gain against Caller, cost a fraction of the 9x exposure? Measuring LBR for two or three cap settings, using the batched Java LBR the paper already has, would turn a single cost figure into a design curve, and it would also give the restricted Nash response mentioned in future work a baseline to beat.

### W6: The decision times that underpin the "plays on a laptop" claim come from a small, single-opponent sample
**Severity**: Minor
**Evidence Anchor**: text: Table tab:compute footnote "decision times over 60 hands against the Solid bot"
**Confidence**: 3 (latency matters for real-time deployment in my field; I do not judge the solver internals)
Turn search time depends on range width and on how many off-tree bets force a re-solve, and the Slumbot match (200 bb, varied sizes) is the setting where this would show. Reporting the decision-time distribution from the 30,000-hand Slumbot log, which already exists, would make the per-decision figures representative. A note that the 12 cores are fully occupied during a turn decision would also help: the laptop cannot do much else while it plays.
