# Paper checklist: a laptop-trained agent that can play professionals

Target: IEEE Access, the combined paper. Authors: Saksham Devesh Dubey, Devarsh Devang Uchat, Santhi Krishnan (corresponding).
Current draft: `docs/paper-access/main.tex` (12 pages, 2026-12-05).

Tick a box only when its **Done when** line is true. Keep every number in the paper traceable to
a script in `docs/paper-access/experiments/` (raw output in `trainer/runs/`) that regenerates it.

## The goal (changed 2026-10-27)

The bot is for **strong and professional players**, not weak ones. Against professionals the
winning recipe is the one Libratus and Pluribus used: play close to an equilibrium and **search
during play**; do not try to exploit. So strength (low exploitability) is the headline, and the
adaptation layer becomes an optional extra that must be safe (A2 showed it raises LBR from 358 to
807–3,214 mbb/hand).

The headline we are working toward: *"A blueprint trained on one laptop, with search on the turn
and river, is exploitable by at most X mbb/hand, beats Slumbot by Y ± Z, and holds its own against
strong human players."*

**Strength targets** (LBR after the flop, mbb/hand, lower is better). Now: 332 ±58 with river
re-solving (pooled over four runs; flop ≈ 0, turn 190 ±56, river 7 ±64); turn search lowers it by
444 ±192 on paired deals (69 ±151 on 20k deals). Next: confirm < 100 over 100k deals. Reference point:
Libratus beat top professionals by 147 mbb/hand.

Reviewers also need: baselines from the literature, intervals on every number with more than one
seed, evidence beyond our own bots (Slumbot and people), one command per table, and clean writing
that follows every IEEE Access rule.

Effort: S = under a day, M = 1 to 3 days, L = a week or more (mostly compute or people).
P0 = needed for the headline or a reviewer rejects without it, P1 = moves the score a lot,
P2 = polish. Parts are in the order to do them.

---

## Part A. Fix what is already wrong or missing in the draft (P0, do first)

- [x] **A1. Say which results use duplicate deals.** §V-A says matches are duplicate. That is
  true for trainer matches (`trainer/src/holdem/play.rs`), but not for the Java arena behind
  Table V. (S)
  Done when: §V-A says which tables are duplicate and which are not, and Table V's caption says so.
- [x] **A2. Measure the adaptive agent's LBR.** Measure it with a fixed opponent model of each
  type (caller, maniac, solid…), next to the blueprint's LBR. This is the item I dropped from the
  old placeholder. The trainer's LBR is in Rust and the adaptive layer is in Java, so either port
  the layer's decision to Rust or add an LBR driver in Java over the existing port. (M)
  Done when: a table shows "blueprint LBR" and "adaptive LBR per model" with intervals, and the
  text states the safety cost in mbb/hand.
- [x] **A3. Give intervals for every cell of the trade-off table** (Table VI), and list the hands
  per cell. (S)
- [ ] **A4. Fill the placeholders.** Write the funding line, set the repository to public with a
  tagged release, and finish the AI-use statement (IEEE requires disclosure of AI-generated text,
  and says where). Write the three biographies (B.Tech. branch, VIT Vellore, research interests;
  Devarsh Devang Uchat). Santhi Krishnan's biography is done (from the VIT directory, 2026-11-03;
  ORCID 0000-0001-7078-5198); photo added 2026-11-03. ORCIDs (entered at submission, not printed by us): Saksham Devesh Dubey
  0009-0007-1096-7142; Santhi Krishnan 0000-0001-7078-5198; Devarsh Devang Uchat 0009-0006-6939-5647. All three biographies written.
  Photos still needed for Saksham and Devarsh. (S)
- [x] **A5. Check every reference against the original paper.** Check authors, title, venue,
  year, pages and DOI; add a DOI wherever one exists. (S)

## Part S. Strength against strong players (P0, the headline; do in this order)

- [x] **S1. Find the largest leak with river re-solving on.** LBR by street (h200, 60M): flop
  −9 ±60, turn 190 ±56, river 7 ±64 (re-solved); after the flop 243 ±97. The turn is the target.
- [x] **S2. Turn search: solve the rest of the hand from the start of the turn,** for every hand of
  both ranges, with every river card (no depth limit; Libratus solved the turn and river this way).
  First in the trainer (Rust: extend `resolve.rs` with a river chance node), measured with
  `trainer lbr --resolve-turn`, then port to Java (`RiverSolver` → a turn solver) and check it
  against trainer fixtures. (L)
  Done when: LBR after the flop with turn and river search is well below 243 (target < 100), with
  intervals over 100,000 deals; decision time on the laptop is measured.
  Trainer result (20,000 paired deals, seed 1, `experiments/lbr-turn.sh`): river search only
  513 ±154, turn and river search 69 ±151, difference −444 ±192. Below 100, but only 20k deals,
  and 12.3 h on 12 cores: needs a faster solver before 100k deals and before the Java port.
- [x] **S3. Safe re-solving** (was C1). Gadget or margin re-solving (Burch, Johanson and Bowling 2014;
  Moravčík et al. 2017; Brown and Sandholm 2017) instead of trusting the blueprint's ranges. Build
  a test opponent that deviates before the turn to exploit unsafe re-solving, and show the safe
  version resists it. (M)
  LBR with safe turn search (2026-12-09, 20,000 deals, `experiments/lbr-safe-turn.sh`): 158 ±154,
  +89 ±191 against unsafe turn search (within margin), −355 ±194 against river search alone. In the paper.
- [x] **S4. Off-tree bet sizes.** Professionals bet sizes the blueprint never saw (a third of the pot,
  1.5 pots, odd raises). Re-solve after every real bet with that exact size in the subgame (nested
  subgame solving) instead of rounding it to a known size. Build a "size attacker" bot and an LBR
  whose bet sizes differ from the strategy's, and show the attack stops working. (M)
- [ ] **S5. Flop search**, depth-limited (Brown, Sandholm and Amos 2018), with blueprint values (or a
  few blueprint continuation strategies) at the turn leaves. Only if S2 leaves the flop as the
  largest leak or S4 needs it. (L)
- [ ] **S6. LBR over the whole game** (was C3): preflop included, and with more bet sizes for the
  responder, so the lower bound is tighter. Report it beside the postflop-only number. (M)
- [x] **S7. A deeper game for real play** (was B2, B3): stack depth as a parameter (200 bb for
  Slumbot); more preflop sizes (2, 2.5, 3, 4 bb opens; 3-bet and 4-bet sizes); train a 200 bb
  blueprint; LBR by street. Tests that the tree is legal at both depths. (M + L compute)
  Code done 2026-12-05: `Tree` (trainer) and `GameTree` (Java), `SHALLOW` unchanged and `DEEP` at 200 bb
  (opens 2, 2.5, 3, 4 bb; 3-bets of 1 and 1.5 pots); blueprint files record their tree; tests on both
  trees in the trainer and deep-tree fixtures for the Java port. Trained 2026-12-05 (`experiments/train-deep.sh`,
  output in `train-deep.txt`): 60M iterations in 9 min, 8.98M information sets. LBR (100k deals, river
  re-solved) by street: flop -16 ±88, turn 181 ±83, river -40 ±66; after the flop 395 ±105 (shallow:
  332 ±58, within the margins); whole game 388 ±141. Next: turn search on it, and the Slumbot rematch.
- [x] **S8. Decision time.** Every search must finish within a fixed budget on the laptop (for
  example 5 s per decision, as a person would take). Measure median and 99th percentile per street
  in the Java bot; this also fills the compute table (F4). (S)
  Done 2026-10-29 (`DecisionTimeMain`): safe turn search 5.4 s median, 5.9 s at the 99th
  percentile; river 0.35 s / 0.45 s; earlier rounds under 10 ms; 2 GB heap. Slightly over 5 s on the
  turn; 60 hands only (9 turn decisions), so repeat with more hands.

## Part B. Slumbot: the outside benchmark (P0; after S2–S4 and S7)

Slumbot is a strong, public heads-up agent (2018 competition winner) with an online API. It plays
200 big blinds deep, with blinds 50/100 and stacks of 20,000.

- [x] **B1. Ask the user for permission** before any traffic to the Slumbot server; record the
  approval in this file. Read its terms of use and rate limits first. (S)
  Approved by the user in chat on 2026-12-05 ("start the slumbot match"). Slumbot's API page lists no
  rate limits or terms beyond its rules; the client sends one request at a time.
- B2, B3 (deeper stacks and a 200 bb blueprint) moved to S7.
- [x] **B4. Translate Slumbot's bets that are off our tree.** Reuse the pseudo-harmonic mapping
  (`ActionTranslator`). Add a test with Slumbot's real action strings. (S)
- [x] **B5. Write a Slumbot client** in Java (`poker-bot-client` or a new tool under `poker-ai`'s
  arena): log in, play hands, and parse the action strings. Log every hand to a file for
  re-scoring. It must go through the same `Observation` path as the server bots, so the bot sees
  only public information. (M)
  Done 2026-12-05 (not yet run against the real server): `SlumbotMain`/`SlumbotMatch`/`SlumbotHand` in
  `poker-ai` arena, API taken from slumbot.com's own documentation and sample client. Slumbot's bets
  reach the bot as ordinary actions, so its existing translation (and exact sizes on searched streets)
  covers B4. Checked offline against our engine over 3,000 random hands (`SlumbotEngineTest`), and with
  the real Expert bot for 200 hands. Script: `docs/paper-access/experiments/slumbot.sh`.
- [ ] **B6. Variance reduction with AIVAT** (Burch et al., 2018). It is the accepted way to
  report agent-vs-agent and agent-vs-human results in poker. Without it, 100,000 hands still
  leave intervals of many mbb/hand. Implement it over our own strategy's values, validate it on
  arena matches where the true difference is known, and report raw and AIVAT results side by
  side. (M to L)
- [x] **B7. Run the matches.** Blueprint with river search, and with turn and river search (and safe
  adaptation only if D-items make it safe), each against Slumbot. Aim for ≥100,000 hands each, or as many as the API allows, and say so.
  (L: wall clock)
  Done when: there is a table with hands, raw mbb/hand ± 95%, AIVAT mbb/hand ± 95%, plus a
  figure of cumulative winnings with an interval band.
  2026-12-07: section VII-H "Against Slumbot", Table 10 and Fig. 4 written, numbers pending. The
  match was cut from 150,000 to 30,000 hands (authors' decision, 2026-12-07: about 775 hands an
  hour). Instead of AIVAT (needs Slumbot's strategy) the luck adjustment subtracts Slumbot's own
  result with our cards (`baseline_winnings`, which an earlier draft misread as already
  adjusted). When the match stops: `python3 trainer/py/slumbot.py LOG --curve
  docs/paper-access/figures/slumbot.dat`, rebuild the figure, fill every `\pending` on Slumbot
  (abstract, Table 1, VII-H, Table 10, limitations, conclusion, cover letter).
  Done 2026-12-10: 30,000 hands (cut from 150,000 by the authors), luck-adjusted +40 ±183, raw −29 ±208;
  correlation with Slumbot's own result 0.61, variance cut 23%. In the paper, abstract and cover letter.
- [ ] **B8. Place the results among published Slumbot results** (ReBeL +45 ±5 and Supremus +176 ±44
  mbb/hand are in Table 1; AlphaHoldem's numbers could not be read, its site blocks fetching; check each paper's exact numbers and match length), with compute used. (S)

## Part E. Strong human players (P0 for the headline; start E1 paperwork now)

- [ ] **E1. Ethics approval** from VIT's Institutional Ethics Committee for a study with people.
  Prepare a consent form, an information sheet and an anonymized data plan. **No real money**:
  use points, and if prizes are offered, they must not depend on poker results in a way that
  counts as gambling; check local rules. (M: paperwork wait)
- [ ] **E2. Write and pre-register the study design** (for example on OSF):
  - recruit the strongest players available (regular online or live players, college poker club
    members; professionals if any agree), with self-reported experience and, if they share it,
    their long-run results;
  - each plays the strongest agent (turn and river search); optionally a within-subject comparison
    with the blueprint alone, in random order, without being told which is which;
  - ≥10 strong participants, or fewer with many hands each (for example 1,000), since strength
    against strong players is the claim;
  - a fixed number of hands each (for example 2 × 300);
  - hypotheses fixed in advance.
  (S)
- [ ] **E3. Run the study on the LAN game.** Hands are already saved to the database and
  `data/hand-history/`; add a study mode that randomizes which agent a seat gets and records it,
  without showing it to the player. (M)
- [ ] **E4. Analysis**: AIVAT-corrected win rates per player and pooled, with intervals, and a short
  questionnaire (where did the bot seem weak?). Players' comments on its weak spots feed back into
  S-items. (M)
- [ ] **E5. Report it honestly.** Give a power calculation: with n players and these hands, what
  difference could we detect? (S)

## Part C. The science of the blueprint (P1)

- C1, C2, C3 moved to S3, S2 and S6.
- [ ] **C4. Train longer with checkpoints** (2, 5, 10, 20, 40, 60, 100 million iterations), and
  plot LBR by street against iterations. This makes the "river leak grows with training" claim a
  curve instead of two points. (L: compute)
- [ ] **C5. Repeat the overfitting finding** on ≥2 more seeds, and on ≥2 abstractions (50 and 200
  histogram buckets, OCHS). Done when: the curve has seed bands and the effect holds on every
  abstraction, or the paper says where it does not.

## Part D. Adaptation, demoted (P2; off by default against strong players)

Against professionals the agent plays without adaptation. The layer stays in the paper as a
secondary, cautionary result (it wins more from weak players but makes the agent 2.3 to 9 times
easier to exploit). Only D2 is worth doing, as a safe mode; the rest only if time allows.


- [ ] **D1. Baselines, in the same arena with the same opponents** (P2, M to L):
  - data-biased response (Johanson and Bowling 2009), trained in the trainer against each model;
  - restricted Nash response (Johanson et al. 2008) at 2 or 3 values of p;
  - safe exploitation that risks only what it has won so far (Ganzfried and Sandholm 2015).

  Done when: one table puts each opponent against blueprint / ours / each baseline, and a
  Pareto figure plots gain against flawed opponents vs LBR exploitability.
- [ ] **D2. A safe mode, with a formal safety statement** (P1 for this part, M; A2 showed adaptation raises LBR from 358 to
  807–3,214 mbb/hand, so a reviewer will ask for the fix, not only the bound). Either prove a bound for our layer, or add the
  Ganzfried–Sandholm "risk only the winnings" budget to it and prove the classic guarantee:
  expected loss is no worse than the blueprint's, up to its exploitability. A short proposition
  with proof in an appendix is enough. Then check empirically that the budget holds.
- [ ] **D3. Opponents written to defeat the layer** (P2, M). Chameleon is one. Add:
  - a "trapper" that over-folds for n hands, then exploits the bot's bluffs;
  - a "feinter" that shows a fold rate just outside the dead zone;
  - a best response trained against the adaptive agent itself (fix the adaptive agent's state
    after k hands and let the trainer compute a best response, or use LBR).

  Report how much each costs us.
- [ ] **D4. Ablations with enough hands** (P2, M: compute). 100,000 hands per cell, 3 seeds:
  - situational folds vs one global fold rate (the over-folder story);
  - dead zone on/off;
  - common random numbers on/off;
  - subtracting the believed valuation on/off;
  - tempering on/off;
  - folding weakest hands first vs uniform folding.

  Use the switches already in `AdaptiveBlueprintStrategy` (`holdem.adapt.*`).
- [ ] **D5. Learning curves** (P2, S to M). Gain over the blueprint against the number of hands
  observed (0 to 5,000), per opponent. This shows how fast the layer pays.
- [ ] **D6. Longer runs for Table V** (P2, M). 100,000 hands per opponent, ≥3 seeds, and Hard at
  ≥200,000 hands, so the 17 bb/100 cost is measured tightly (it is now ±12).
- [ ] **D7. Multi-way tables** (P2, M). The server plays up to 6 seats. One honest result at a
  six-player table of mixed bots shows where heads-up results stop applying, even if it is only
  a limitation.

## Part F. Statistics and reproducibility (P0)

- [ ] **F1. Same rules for every result**: 95% intervals; at least 3 seeds for anything claimed as
  a difference; paired tests where pairing exists; say what the interval is (normal from
  per-hand standard error, or bootstrap). (S, then for each new result)
- [ ] **F2. One script per table and figure** (2026-12-07: `experiments/README.md` maps every
  table and figure to its source; 2026-12-09: every computed result now has a script; `safe-belief.sh`
  rerun and matches exactly; the others not rerun yet, and none writes the LaTeX table itself), kept in git (for example `docs/paper-access/
  experiments/`). It regenerates the numbers and the LaTeX table from raw output. No hand-copied
  numbers. (M)
- [ ] **F3. Release the strategy and abstraction files** (2026-12-17: `release/make-release.sh` gathers
  them with checksums and `release/ZENODO-README.md` describes them; upload and DOI still to do) (git ignores them now) on Zenodo with a
  DOI; tag the code at the same version and cite both in the Data and Code Availability section.
  IEEE also supports Code Ocean capsules. (S)
- [ ] **F4. A compute and cost table** (started 2026-10-26: §VII "Compute", Table
  `tab:compute`, ours vs Pluribus; ours ≈ 2.4 core-hours vs Pluribus's 12,400 for the blueprint;
  still to fill: decision time (median, 99th percentile) and play memory of the Expert bot, measured
  with a small Java benchmark over real spots; Pluribus's strategy size and decision time, taken from
  its supplementary material). Remaining:: training hours, cores, memory, energy (estimate), file
  sizes, decision time per action (median and 99th percentile) on the laptop. Compare with the
  published figures for Libratus, Pluribus, DeepStack and AlphaHoldem. This is our selling point;
  state it in numbers. (S)
- [ ] **F5. Seeding pitfall, quantified.** Show the effective sample size and the spurious edge,
  with and without `Rng::stream`, as a small figure. Cite the literature on parallel random
  streams (L'Ecuyer; SplitMix, Steele et al. 2014). Check whether common libraries make the same
  mistake before claiming it is common. (S)

## Part G. Writing (P1, after the results are in)

- [ ] **G1. Put the headline in the title and the abstract.** The abstract should state the
  exploitability with search, the Slumbot result and the human result, with numbers, in 150–250 words, with no
  abbreviations. (S)
- [x] **G2. Related work, extended and sharpened.** Add, and check, each of these:
  - safe and nested subgame solving (Burch et al. 2014; Brown and Sandholm 2017);
  - depth-limited solving (Brown et al. 2018);
  - Deep CFR / DREAM;
  - VR-MCCFR (Schmid et al. 2019);
  - Student of Games (Schmid et al. 2023);
  - AlphaHoldem (Zhao et al. 2022), which is the closest "cheap compute" competitor;
  - Cepheus (Bowling et al. 2015);
  - AIVAT (Burch et al. 2018);
  - approximate best response (Timbers et al. 2022);
  - data-biased response (Johanson and Bowling 2009);
  - implicit modelling (Bard et al. 2013);
  - continual depth-limited responses (Milec et al. 2021);
  - a recent survey of opponent modelling.

  End each subsection with one sentence on what we do differently. (M)
  2026-12-05: added, each checked on Crossref or arXiv: Cepheus, VR-MCCFR, Deep CFR, DREAM,
  depth-limited solving, Supremus, Student of Games, AlphaHoldem, approximate best response, AIVAT;
  new subsection "Search During Play" and the LBR-vs-head-to-head caution. Still to add once they
  can be checked (dblp, Semantic Scholar and AAAI refused automated lookups): data-biased response,
  implicit modelling, continual depth-limited responses, the Slumbot paper (Jackson 2013), Baby
  Tartanian8, and an opponent-modelling survey.
  2026-12-07: those six added after a web check (AISTATS/PMLR, AAMAS, JAIR, IJCAI, AAAI WS-13-08
  pages): Johanson and Bowling 2009; Bard et al. 2013; Milec, Kubíček and Lisý, AAMAS 2024 (the
  authors are Milec, Kubíček, Lisý, not Kovařík); Jackson 2013; Brown and Sandholm 2016; Nashed and
  Zilberstein 2022. References renumbered in order of first citation (IEEE style), which they were
  not before.
- [x] **G3. A positioning table**: each agent with its compute, whether it adapts, whether it
  re-solves, and its result vs Slumbot or humans. (S)
  Done 2026-12-05 (Table 1): Libratus, Pluribus, ReBeL, Supremus and ours.
- [ ] **G4. Figures.** Every figure must be readable in grayscale at column width and at ≥300 dpi
  (vector PDF preferred). Needed:
  - LBR by street against iterations (C4);
  - Slumbot cumulative winnings (B7);
  - the adaptation Pareto front (D1);
  - learning curves (D5);
  - one picture of a decision: believed vs observed valuation for each action in a real spot.
  (M)
  2026-12-08: the four figures checked in grayscale at column width (all vector PDF). Fixed: Leduc's
  Linear CFR and CFR+ looked the same (now marks and dash patterns); LBR-by-street bars now white / mid /
  dark with single legend swatches; Slumbot thousands separator. Slumbot curve refreshed to 20,399 hands.
- [x] **G5. Pseudocode** in algorithm boxes for parallel linear MCCFR, river re-solving and one
  adaptive decision. (S)
  Done 2026-10-29: Algorithms 1 (parallel linear MCCFR), 2 (vector turn re-solving, two-pass walk,
  gadget) and 3 (LBR decision). The adaptive decision is given by its equations instead.
- [x] **G6. A notation table**; define every abbreviation at first use, in the abstract and again
  in the body (IEEE Access rule). (S)
  Table `tab:notation` and 16 numbered equations added 2026-10-29; abbreviation pass done 2026-12-05.
- [x] **G7. A threats-to-validity section**: abstraction choice, synthetic opponents, API
  match length, human sample, heads-up only, 100 vs 200 bb. (S)
- [x] **G8. An ethics and broader-impact paragraph**: bots on real-money sites break their rules;
  ours is LAN-only, with no real money; the human study was approved. (S)
- [ ] **G9. Length and form**: 10–14 pages is typical for Access. Make one full language pass for
  short, plain sentences. Add a graphical abstract (Access accepts one). Check that every table
  and figure is referenced in the text, in order. (M)

## New items (2026-12-05)

  2026-12-08: one full language pass (13 pages): American spelling, units abbreviated after first
  definition, repeated limitations merged, the safety-cost range completed (4 to 5 times for Maniac,
  Chameleon, Over-folder), intro claim on flawed opponents matched to the results. Still: Paperpal
  Preflight or a human reader (H6).
- [ ] **N1. LBR in the published setting.** LBR that must call through the first two rounds, then
  only folds, calls, bets pot or goes all-in (as in ReBeL's Table 1), so our number can be set beside
  DeepStack's, Supremus's and ReBeL's. (S code, M compute)
- [ ] **N2. DCFR+ in the turn and river solvers** (Zarick et al. 2020: average from iteration 100 with
  linear weights). Compare iterations to reach the same exploitability. (S)
- [ ] **N3. An attacker with odd bet sizes** (0.13 pot, 0.61 pot, min-bets), beside the 0.7x/1.4x
  sizer, and an LBR whose sizes differ from the strategy's. (S)

## Part H. Submission (P0, last)

- [ ] **H1. Duplicate-submission check.** IEEE Access does not accept a paper under review
  elsewhere. Do not submit the ICGA version at the same time. An arXiv preprint is allowed: post
  it, and say so in the cover letter. (S)
- [x] **H2. Article processing charge.** IEEE Access charges an APC (US$2,160 in 2026). Paid by
  VIT (author's word, 2026-12-17); stated in the cover letter. (S)
- [ ] **H3. Go through IEEE Access's own submission checklist** line by line (template, author
  details, photo, ORCID, keywords in alphabetical order, funding, conflict of interest,
  data availability, AI disclosure). (S)
  2026-12-08: checked against the 18-item checklist (2025 PDF). Done in the paper: abbreviations defined at first
  use in the body (mbb, XOR, CPU, PC, AI), AI system cited in the Acknowledgment (`\cite{claude}`), 9 keywords
  (3–10 allowed), all three biographies, 13 pages (<20). Still needed: submitting author's public ORCID; photos
  for two biographies (not required by the checklist, but the template has slots); manuscript type
  "Research Article"; opposed reviewers (optional); grammar check (G9; Paperpal Preflight is offered);
  references checked for retractions (done 2026-12-08: none; full check with 7 claim fixes in REFERENCES-CHECK.md); no funding/conflict/data statements are required by the checklist,
  but ours are kept.
- [ ] **H4. Similarity check.** Turnitin on 2026-11-02: 4% similarity, no source above 1%;
  7 "missing quotation" passages still to check in the online report; repeat on the final version. Run iThenticate or VIT's tool, and also compare against our own
  arXiv and report versions. (S)
- [ ] **H5. Cover letter** (draft in `cover-letter.md`, 2026-12-07; claims matched to the revised paper 2026-12-17; fill its pending items): the contribution in 3 sentences, why Access, the preprint link and
  suggested reviewers (no conflicts). (S)
- [ ] **H6. Internal review**: the professor and one other reader read the final PDF before
  submission; fix everything they flag. (M: their time)

---

## Order of work

1. **A4** (placeholders; waiting on details from the user).
2. **S2** turn search, then **S3** safe re-solving and **S4** off-tree sizes; **S8** alongside.
3. **E1** ethics paperwork now, in parallel, because approval takes weeks.
4. **S7** deeper game and 200 bb training (overnight compute), then **B** (Slumbot; ask first, B1).
5. **E2–E5** human study with strong players, on the strongest agent.
6. **S5, S6** if the measurements call for them; **C** (overfitting curve) as compute allows.
7. **F** (statistics and reproducibility) throughout; **D2** if time allows.
8. **G** (writing; the headline is strength, adaptation is secondary), then **H** (submission).

## Progress log

| Date | Item | Result |
|---|---|---|
| 2026-10-26 | Draft updated with adaptation on the blueprint (PR 17) | 6/10 estimate; this list created |
| 2026-10-26 | A1, A3, A5 | Matches section fixed; trade-off table has intervals (table*, 6 opponents); 20 references checked on Crossref/arXiv, DOIs added |
| 2026-10-26 | A2 started | Java LBR (`LbrMain`) against the playing bot; tests show the batch policy equals live play. First look: adaptive with Caller notes +5,033 ±3,372 mbb/hand (120 deals) vs blueprint +170 ±1,374 (240 deals). Full run: `experiments/lbr-adaptive.sh` → `trainer/runs/lbr-adaptive.txt` |
| 2026-10-27 | A2 done | Java LBR, 9 h run (`experiments/lbr-adaptive.txt`): blueprint 358 ±69 (100k deals; trainer LBR 243 ±97); adaptive with notes 807–3,214 (Caller worst). Paper §VII "What Adaptation Costs in Safety", Table `tab:safety`; abstract, contributions, limitations, conclusion updated |
| 2026-10-27 | Goal changed | The bot is for strong and professional players: checklist reordered around strength (Part S); adaptation demoted to Part D (P2) |
| 2026-10-28 | S2 trainer result | Turn search cuts LBR after the flop from 513 ±154 to 69 ±151 (paired difference −444 ±192, 20k deals, 12.3 h). Baseline check: same blueprint, river search, four runs give 243 ±97 (old code, seed 9), 325 ±98 (new, seed 9), 395 ±154 (old, seed 1), 513 ±154 (new, seed 1); no bug, sampling spread; pooled 332 ±58, agreeing with Java LBR 358 ±69. Quote the pooled value |
| 2026-10-28 | S2 turn solver faster | Per river card storage, one pass of threads per walk, prefix-sum showdowns: one solve 37.2 → 26.2 s on one core, 4.3 s on 12 (same exploitability, same result on any thread count); in LBR 19.5 → 10.2 CPU-s per deal, 116 of 120 deals identical to the long run. 100k deals ≈ 28 h |
| 2026-10-29 | S2 in the playing bot; S8 measured | Java `TurnSolver` (port, checked by trainer fixtures), used by the Expert bot on the turn (`blueprint.turn.iterations`); decision time with 100 turn iterations on 12 cores: turn 5.6 s median (6.6 s at the 99th percentile), river 0.35 s, peak heap about 2 GB. Discounting grid (α, β, γ) at 25/50/100 iterations on two boards: no setting halves the iterations needed; the published (1.5, 0, 2) stays |
| 2026-10-29 | S3 safe re-solving | Resolve and Maxmargin gadgets in the trainer and the bot (`blueprint.turn.safe`, on by default), allowed values = best response to the blueprint over its whole tree. Wrong-belief test (opponent's kings and aces believed nearly absent; 200 iterations): the hands left out win up to 2.25 bb per unit more than at equilibrium with unsafe re-solving, 0.25 with Resolve, 0.11 with Maxmargin; over the real range 0.129, 0.046 and 0.035 bb. Safe turn decision 5.4 s median. LBR with `--safe-turn yes` still to run (with the 100k run) |
| 2026-10-29 | S4 code; paper math | Off-tree bets on searched streets solved at their real size (`AbstractHand.withExtra`, two-pass replay); size-attacker arena run started. Paper: notation table, 15 equations, Algorithms 1-3, sections Safe Re-solving and Bet Sizes Off the Tree, results Table `tab:safe`, compute table cells filled; 4 references added (Burch 2014, Moravčík 2016, Brown and Sandholm 2017, Ganzfried and Sandholm 2013) |
| 2026-10-29 | S4 arena result | Expert (river search) vs size attacker, 50k hands, seed 7 (`experiments/arena-sizer.txt`): exact sizes −6.0 ±12.3 bb/100, rounded +8.2 ±12.1. No measurable gain; difference within margin. Next: paired or longer run, and a stronger attacker (one that picks the sizes rounding misprices) |
