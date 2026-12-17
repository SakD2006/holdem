contract_role: eic
## Dimension Scores

### D1: methodology_rigor
score: not_assessed

### D2: domain_accuracy
score: not_assessed

### D3: argumentative_coherence
score: not_assessed

### D4: cross_disciplinary_relevance
score: not_assessed

### D5: writing_and_structure
score: warn
trigger: "parts read as separate studies loosely joined"

### D6: venue_fit_and_contribution
score: warn
trigger: "significance statements that need tempering to match margins"

## Review Body

The manuscript is in scope for IEEE Access (AI and machine learning, game AI) and is written for a technically broad readership: it defines its notation, gives algorithms in pseudocode, and explains each poker-specific quantity before using it. Its contribution, read as a whole, is not a stronger agent than Libratus, Pluribus, ReBeL, Supremus or AlphaHoldem, and the authors say so. It is a cheap, open pipeline plus a diagnostic method (LBR restricted to one betting round) that locates a known pathology (abstraction overfitting) on the river, a fix (river and turn re-solving) whose effect is measured on paired deals, an evaluation pitfall (correlated parallel random streams) of general interest, and an adaptation layer whose safety cost is measured rather than assumed. That is an original and useful contribution for Access readers, and the unifying thread, "what one laptop can do and how to find where it is weak", is present in the title, abstract and conclusion.

The editorial concern with the headline is the one my card anticipated. The external benchmark is level with Slumbot within a 95% interval of about plus or minus 183 mbb/hand, so it cannot distinguish this agent from a clear loss of about 140 or from a Supremus-sized win. The body handles this honestly, but the abstract and the positioning table place the Slumbot number in a row alongside results with intervals two to forty times tighter, and the strongest claims of the paper actually rest on the paired LBR differences, not on Slumbot. The headline still means something, because the paper's case is cost plus diagnosability, but the framing should make clear that the Slumbot match is a sanity check rather than evidence of parity. Hence warn rather than block on D6.

On structure, the paper is coherent but carries five contributions, eleven experimental subsections and about ten thousand words, and the "agent" changes configuration between sections (100 versus 200 big blinds, river-only versus turn search, adaptation on versus off). A reader has to track which agent each table measures. The paper would read as one study rather than several if a single table near the start of Section VII named each configuration and which experiments use it. Several venue-required statements still contain placeholders, which must be resolved before the paper can go to referees, though none is absent outright. Hence warn on D5.

Preliminary signal: minor-to-major revision, driven by framing and submission completeness rather than by any defect in the core results.

### S1: Street-level LBR as a diagnostic tool
Restricting LBR to one betting round turns one exploitability number into a map of where a strategy leaks, and the paper uses that map to find, explain and fix its largest leak. This is the most transferable idea in the paper.
**Evidence Anchor**: text: Section II-D "What we add is LBR by betting round"

### S2: Honest reporting of the external benchmark
The Slumbot result is reported with both raw and luck-adjusted intervals, by seat, with the disconnected hands disclosed, and the text states what the match does and does not rule out.
**Evidence Anchor**: text: Section VII-H "rules out only a loss of more than about 140~\mbb{} or a win of more than about 220"

### S3: An evaluation pitfall of broad interest
The seeding defect, with its symptom (a spurious LBR edge), cause, fix and regression test, is useful well beyond poker to anyone running parallel Monte Carlo evaluations.
**Evidence Anchor**: text: Section I "makes streams that are shifted copies of each other"

### S4: The cost of adaptation is measured, not assumed
The paper measures, with LBR facing the playing agent, how much the adaptation layer raises exploitability for each opponent model, which most opponent-modeling papers do not do.
**Evidence Anchor**: table: Table~\ref{tab:safety}, all rows

### S5: Cost comparison kept separate from strength
The compute comparison with Pluribus is explicitly framed as cost, not strength, which avoids the most tempting overclaim.
**Evidence Anchor**: text: Section VII-I "The comparison is of cost, not of strength."

### S6: Ethics and broader impact addressed
The paper states that no person took part, no real-money site is involved, and the outside server was used through its public interface.
**Evidence Anchor**: text: Section IX "Every match in this article is between programs;"

### W1: Code and data availability is a placeholder
The reproducibility claims ("commands and seeds behind every result") depend on a repository that the statement says is still to be made public, with no fixed release or archive identifier. IEEE Access referees will expect working access at submission. Remedy: make the repository public, tag the release used for the paper, and preferably deposit an archived snapshot with a DOI, including the strategy files or the exact commands to regenerate them.
**Severity**: Major
**Evidence Anchor**: text: Data and Code Availability "\pending{https://github.com/SakD2006/holdem (to be made public, with a"
**Confidence**: 5, direct reading of the statement and Access submission policy

### W2: The Slumbot result is framed beside results it cannot be compared with
The abstract ends on the Slumbot match, and the positioning table lists it in the same column as ReBeL, Supremus and AlphaHoldem, whose intervals are far narrower. The body says the interval cannot separate the agent from any of them, but a reader of the abstract and table alone may take "level" as parity with Slumbot. Remedy: state in the abstract that the match is too short to separate a level result from published wins or from a moderate loss, and give the paired LBR improvements, not the Slumbot number, as the headline evidence.
**Severity**: Major
**Evidence Anchor**: text: Abstract "laptop agent is level within the margin"
**Confidence**: 4, editorial reading of claims against reported intervals

### W3: Different sections measure different agents
Adaptation and its safety cost are measured with river re-solving only at 100 big blinds; the Slumbot match uses the 200-big-blind blueprint with safe turn search and no adaptation; turn search is measured by LBR only at 100 big blinds. No single configuration is evaluated across all measures, so the paper reads in places as several studies sharing a code base. Remedy: add one table listing each agent configuration and the experiments that use it, and say plainly in the introduction which combinations remain unmeasured (the limitations already list some).
**Severity**: Minor
**Evidence Anchor**: text: Section VII-D "and~\ref{sec:results-safety} are for river re-solving"
**Confidence**: 4, cross-reading of experimental setups across Section VII

### W4: "Only one that adapts" overstates the positioning
The positioning claims the agent is the only one in Table I that adapts to opponents, but adaptation was off in the only external benchmark, makes the agent two to nine times easier to exploit, and was evaluated only against opponents the authors wrote. The claim is literally true of the table but invites a comparison the evidence does not support. Remedy: qualify it ("the only one with an optional adaptation layer, evaluated against synthetic opponents").
**Severity**: Minor
**Evidence Anchor**: text: Section II-F "it is the only one that adapts to opponents"
**Confidence**: 4, comparison of the claim with Tables~\ref{tab:adapt} and~\ref{tab:safety}

### W5: Abstract wording on adaptation is looser than the results
The abstract says the layer multiplies the win rate "against flawed opponents", but against Over-folder, one of the four flawed opponents, it does not (38 against 45 bb/100); the introduction correctly says "the three with large flaws". The abstract also says it stays close to the blueprint against sound ones, while against Hard it loses about 17 bb/100.
**Severity**: Minor
**Evidence Anchor**: text: Abstract "multiplies the win rate by two to seven against flawed"
**Confidence**: 5, direct comparison with Table~\ref{tab:adapt}

### W6: The Hard result is not reflected where the adaptive claims are summarised
Against Hard, the one sound opponent that itself adapts, the adaptive agent wins about half what the blueprint wins over 60,000 hands, which is the most realistic test of the layer. The conclusion's "costs little against sound ones in play" should mention it.
**Severity**: Minor
**Evidence Anchor**: table: Table~\ref{tab:adapt}, row "Hard (60\,000 hands)"
**Confidence**: 4, reading of Table~\ref{tab:adapt} against the conclusion

### W7: "Every component is checked against published values" is slightly too strong
The Leduc game value in Table~\ref{tab:validation} has no published source, as its footnote admits. Remedy: say "checked against published or independently computed values".
**Severity**: Minor
**Evidence Anchor**: text: Section I "every component is checked against"
**Confidence**: 5, direct comparison with the table footnote

### W8: Funding and acknowledgment statements still contain placeholders
The funding footnote and the AI-use acknowledgment both carry red placeholder text asking the authors to complete or adjust them. The AI disclosure itself is present and reasonably specific, which meets the intent of Access policy once finalised.
**Severity**: Minor
**Evidence Anchor**: text: Acknowledgment "\pending{Adjust this statement to match actual use; add anyone"
**Confidence**: 5, direct reading of the source

### W9: Length and density
At about ten thousand words with five contributions and many tables, the paper is long for a regular article. Several passages (the Over-folder history, the earlier simulation-based layer, the first 1,000-hand Slumbot match, the parameter grid) could move to supplementary material without loss, which would make the main line easier to follow.
**Severity**: Minor
**Evidence Anchor**: text: Section I "Our contributions are:"
**Confidence**: 3, editorial judgment of length against typical Access regular articles
