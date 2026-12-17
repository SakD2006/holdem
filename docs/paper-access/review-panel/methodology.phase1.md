## Contract Paraphrase

D1 (methodology_rigor, mandatory, owned by methodology): From a methodology standpoint this dimension asks whether the experimental design can actually answer the questions posed, and whether the evidence is reported so that a reader can judge its precision and reproduce it. For an empirical study of a game-playing agent, that means every headline measurement (exploitability estimates, head-to-head and external benchmark match results, speed and memory figures) carries a stated sample size and a 95% interval, comparisons that can be paired are paired (common seeds, common deals, or duplicate dealing), variance-reduction estimators are named and justified, repeated runs are pooled correctly, seeding is sound for parallel streams, and scripts, seeds, configurations and code/data availability let an independent researcher regenerate the numbers. It also covers handling of incomplete or excluded data (for example unfinished benchmark hands) and results produced with an older version of the code.

D2 (domain_accuracy, mandatory, owned by domain): This dimension concerns whether the domain claims and the representation of prior work are correct. I am not eligible to score it; from a methodology angle I note only that comparisons with published exploitability or match numbers are a point where domain accuracy and measurement validity meet, and I leave the judgement of prior-work fidelity to the domain reviewer.

D3 (argumentative_coherence, mandatory, owned by da, methodology eligible): From a methodology standpoint this dimension asks whether the conclusions follow from the measurements actually taken. I will check that each claim is no stronger than its evidence: that differences lying inside their stated margins are not presented as improvements or regressions, that an exploitability lower bound computed under a restricted best responder (for example postflop-only, or a limited action set) is not read as a full exploitability value, that numbers obtained under different settings are not compared as if like-for-like, and that limitations acknowledged in one place are not contradicted by stronger wording elsewhere (abstract, conclusions, contribution list).

D4 (cross_disciplinary_relevance, high, owned by perspective): This dimension concerns accessibility and substantiation of claims for readers in adjacent fields. I am not eligible to score it; methodologically, it matters only insofar as statistical terms and units should be defined clearly enough for non-specialists to interpret the margins correctly.

D5 (writing_and_structure, normal, owned by eic): This dimension concerns organisation, clarity, figures, tables and venue conventions. I am not eligible to score it; from my seat, tables and figures that report point estimates without intervals or sample sizes would be a methodology concern rather than a writing one.

D6 (venue_fit_and_contribution, mandatory, owned by eic): This dimension concerns fit with the target venue and originality and significance of the contribution. I am not eligible to score it; I note only that a contribution claim resting on a measured improvement depends on that improvement being statistically supported, which I assess under D1 and D3.

## Scoring Plan

### D1: methodology_rigor
dimension_id: D1
what_to_look_for: Stated sample sizes and 95% intervals for every exploitability, match, speed and memory result; paired or common-seed designs where comparisons allow; named and justified variance-reduction estimators (luck adjustment, control variates); correct pooling of repeated best-response runs; sound parallel seeding; explicit treatment of excluded or unfinished hands and of results from older code versions; experiment scripts, seeds, configurations and code/data availability sufficient to regenerate each table.
what_triggers_block: A headline quantitative result is reported without any interval or sample size, or a central comparison relies on an unpaired or under-powered design whose margin is not disclosed, or a key table cannot be traced to a script, seed or configuration, such that the reader cannot verify a main claim.
what_triggers_warn: Intervals and scripts are present for the main results but some secondary results lack them, the variance-reduction or pooling method is under-described, seeding or excluded-data handling is mentioned without enough detail to replicate, or some numbers come from earlier code without a stated check that they still hold.
what_triggers_fatal: The measurement procedure is invalid for the main claim (for example the exploitability estimator or benchmark scoring is computed incorrectly, data are selectively excluded in a way that biases the headline result, or the reported numbers cannot be produced by the described method), so no revision of the presentation could rescue the central evidence.

### D3: argumentative_coherence
dimension_id: D3
what_to_look_for: Whether every claim of improvement, parity or superiority is consistent with its reported margin; whether restricted or lower-bound exploitability measures are described as such wherever they are used; whether comparisons with external or previously published numbers control for differences in settings; whether the abstract, contribution list and conclusions stay within the limits the paper itself states.
what_triggers_block: A main conclusion (in the abstract, contributions or conclusions) asserts an effect that the paper's own reported margins do not support, or treats a restricted lower bound or a differently configured external figure as directly comparable without qualification.
what_triggers_warn: Core conclusions are supported but some secondary statements overstate a difference inside its margin, hedging is inconsistent between sections, or a setting difference in a comparison is disclosed only in a footnote or limitation rather than where the comparison is made.
what_triggers_fatal: The central thesis rests on a result that the paper's own evidence contradicts or cannot distinguish from no effect, so the main argument collapses once the reported margins are taken at face value.

criteria_binding_unavailable

[CONTRACT-ACKNOWLEDGED]
