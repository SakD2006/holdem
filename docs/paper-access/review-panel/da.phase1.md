## Contract Paraphrase

D1 (methodology_rigor). From an adversarial stance, this dimension asks whether the empirical design could survive a hostile replication attempt: whether sample sizes are large enough for the variance of the game, whether every reported number comes with an interval and a stated procedure, whether comparisons between agents are paired where pairing is possible, and whether the scripts, seeds and artifacts needed to regenerate each table are actually available. I will not score it (it belongs to the methodology seat), but I will raise challenges wherever a conclusion leans on a measurement that could not be reproduced or whose noise was not quantified.

D2 (domain_accuracy). Adversarially, this dimension asks whether the work misstates what prior systems achieved, uses domain terms (exploitability, best response, re-solving, abstraction) loosely enough to inflate its own result, or compares against prior numbers measured under different conditions. I will not score it (domain seat), but any place where a borrowed number or definition carries argumentative weight is a target for challenge.

D3 (argumentative_coherence). This is my owned dimension. It asks whether the central thesis is one argument rather than a stack of loosely related results, whether each headline claim is entailed by the evidence offered for it, and whether the paper avoids the classic failure modes: reading a difference inside its margin as an effect, generalising from a narrow opponent pool or one benchmark to strength in general, selecting the favourable metric or run, attributing an outcome to a component without an ablation that isolates it, and letting an upbeat framing outrun what was measured. It also applies the "so what?" test: if the strongest counter-explanation for each result is granted, does the contribution still stand.

D4 (cross_disciplinary_relevance). Adversarially, this asks whether a reader from an adjacent field (general machine learning, systems, applied game theory) would be misled by undefined jargon or by implications stated beyond the game studied, such as broad claims about low-cost AI or transfer to other domains that the work does not test. Not mine to score (perspective seat), but overreach in implications feeds my D3 challenges.

D5 (writing_and_structure). Adversarially, this asks whether the organisation hides weaknesses, for example by burying limitations, placing caveats far from the claims they qualify, or presenting tables whose captions overstate what the columns show. Not mine to score (editor seat), but structure that separates a claim from its qualifier is a coherence concern I may raise.

D6 (venue_fit_and_contribution). Adversarially, this asks whether the contribution is genuinely new and significant for the venue's readership, or whether it is an engineering re-implementation of known methods whose novelty rests on cost or hardware framing alone. Not mine to score (editor seat), but if the claimed novelty collapses under the strongest counter-argument, I will say so as a challenge.

## Scoring Plan

### D3: argumentative_coherence
dimension_id: D3
what_to_look_for: Whether each headline claim in abstract, introduction and conclusion is traceable to a specific result with an interval that excludes the null or is honestly reported as inconclusive; whether components are tied into one thesis; whether causal attributions rest on isolating comparisons; whether external-benchmark and exploitability results are framed no more strongly than their margins and opponent pool allow; and whether the strongest counter-explanations are acknowledged.
what_triggers_block: A headline or abstract-level claim that the presented evidence does not support, such as an effect asserted where the reported interval includes zero, a strength claim generalised from one opponent or benchmark, or a component credited with an improvement no isolating comparison tests, requiring substantive rewriting of claims or new evidence.
what_triggers_warn: Localised overstatement or loose linkage that does not sink the thesis, such as hedging that is present but placed far from the claim, a secondary claim framed slightly beyond its margin, a missing counter-explanation for a non-central result, or parts of the paper that read as adjacent results rather than one argument.
what_triggers_fatal: The central thesis is contradicted by the paper's own reported evidence, or depends on a logical error (for example circular evaluation, or a conclusion that requires a difference the paper itself reports as inside the noise) such that no rewording rescues the core contribution.

criteria_binding_unavailable

[CONTRACT-ACKNOWLEDGED]
