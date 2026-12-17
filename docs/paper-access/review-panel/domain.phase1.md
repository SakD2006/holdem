## Contract Paraphrase

D1 (methodology_rigor, mandatory, owned by methodology): From a domain standpoint this asks whether the experimental design used to measure an imperfect-information game agent would satisfy referees in computational game theory: exploitability or strength estimates reported with confidence intervals, enough samples for the variance of poker outcomes, variance reduction where it is customary, and enough detail (seeds, scripts, hardware, abstraction and training settings) for others to rerun the work. I do not score this dimension; I note it only so that domain-accuracy findings that touch measurement are routed to its owner.

D2 (domain_accuracy, mandatory, owned by me): This is my dimension. It asks whether the manuscript's technical statements about the CFR family, Monte Carlo sampling variants, card abstraction, depth-limited and safe subgame solving, local best response, and benchmark opponents are correct; whether prior systems and their reported results are described faithfully and compared on fair terms; whether credit is given where earlier work established a result; and whether any claimed property (convergence, safety, exploitability bounds) is stated under the conditions that actually hold for the method as used.

D3 (argumentative_coherence, mandatory, owned by the devil's advocate with methodology): This asks whether the central thesis hangs together and whether the evidence presented supports each claim without logical gaps. Domain errors can feed into this, for instance when a claim rests on a misstated guarantee, but scoring coherence is not my seat.

D4 (cross_disciplinary_relevance, high, owned by perspective): This asks whether readers outside poker AI can follow the framing and definitions and whether any claims about wider applicability are supported. I flag this as a known blind spot of my seat and leave it to its owner.

D5 (writing_and_structure, normal, owned by the editor): This covers organisation, clarity, figures and tables, and conformity to the venue's conventions. Where domain terminology is used inconsistently I may mention it under D2, but structure is not mine to score.

D6 (venue_fit_and_contribution, mandatory, owned by the editor): This asks whether the work suits the target venue and is original and significant for its readers. My D2 assessment of novelty relative to prior poker-AI literature is an input the editor may use, but I do not score fit or significance.

## Scoring Plan

### D2: domain_accuracy

dimension_id: D2
what_to_look_for: Correct statements of CFR, CFR+, linear and discounted CFR and MCCFR mechanics and guarantees; correct description of card abstraction and its known overfitting effect with proper credit; correct use of local best response and of its status as a lower bound on exploitability; accurate account of safe subgame solving and gadget constructions, including which guarantees survive when safety is applied to only part of the game; faithful, like-for-like comparison with prior agents and benchmarks (stack depth, abstraction, compute, evaluation protocol, opponent); correct units and sign conventions; novelty claims checked against existing methods so that variations are labelled as such.
what_triggers_block: A substantive factual error about an established algorithm or guarantee, a misrepresentation of a prior system's method or reported result that changes the comparison, a safety or exploitability guarantee asserted outside the conditions under which it holds, or a central contribution presented as new when prior work already established it without credit.
what_triggers_warn: Incomplete or uneven related-work coverage of key systems or results, comparisons that mix incompatible settings without saying so, imprecise or inconsistent domain terminology, overstated wording relative to the evidence or to prior work that is fixable by rephrasing, or missing credit for a known effect that does not undercut a main claim.
what_triggers_fatal: The core technical contribution rests on a demonstrably false domain claim (for example a guarantee that does not hold for the method as used, or a measurement misinterpreted so that the headline strength or exploitability result is invalid), such that no revision short of redoing the central work could repair it.

criteria_binding_unavailable

[CONTRACT-ACKNOWLEDGED]
