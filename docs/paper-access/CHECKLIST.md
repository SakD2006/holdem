# Paper checklist: from "major revision" to a clear accept

Target: IEEE Access, the combined paper, sole author Saksham Dubey.
Current draft: `docs/paper-access/main.tex` (7 pages; rated about 6/10, 2026-10-26).

Tick a box only when its **Done when** line is true. Keep every number in the paper traceable to
a script in `trainer/runs/` (or a successor folder in git) that regenerates it.

## What "10/10" means here

No checklist guarantees acceptance, but reviewers accept quickly when a paper has:

1. **One headline result** they can repeat in a sentence. Ours should be: *"A blueprint trained
   on one laptop, plus river re-solving, beats Slumbot by X ± Y mbb/hand, and a safe adaptation
   layer adds Z against flawed opponents at a bounded, measured cost."*
2. **Baselines.** Our methods are compared with the published methods they replace, not only
   with our own earlier versions.
3. **Statistics that leave no doubt.** There are intervals on every number, enough hands that
   the claimed effects are far outside them, and more than one seed.
4. **Evidence beyond our own bots**: Slumbot and people.
5. **Full reproducibility**: one command per table, with released strategy files.
6. **Clean writing** that follows every rule in the IEEE Access checklist.

Effort: S = under a day, M = 1 to 3 days, L = a week or more (mostly compute or people).
The list is in priority order inside each part. P0 = a reviewer will reject without it,
P1 = it moves the score a lot, P2 = polish.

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
  and says where). Write the biography: B.Tech. branch, VIT Vellore, research interests. Add the
  photo and ORCID. (S)
- [x] **A5. Check every reference against the original paper.** Check authors, title, venue,
  year, pages and DOI; add a DOI wherever one exists. (S)

## Part B. Outside strength: Slumbot (P0, the headline)

Slumbot is a strong, public heads-up agent (2018 competition winner) with an online API. It plays
200 big blinds deep, with blinds 50/100 and stacks of 20,000.

- [ ] **B1. Ask the user for permission** before any traffic to the Slumbot server; record the
  approval in this file. Read its terms of use and rate limits first. (S)
- [ ] **B2. Support deeper stacks in the trainer.** Make stack depth a parameter of the Hold'em
  game (now fixed at 100 bb). Add a betting abstraction for 200 bb: more preflop sizes (2, 2.5,
  3, 4 bb opens; 3-bet and 4-bet sizes), and keep {0.5, 1, 2} pot after the flop plus all-in.
  Add tests that the tree is legal at both depths. (M)
- [ ] **B3. Train a 200 bb blueprint** to the same iteration count as the 100 bb one, and give
  its LBR by street, with and without river re-solving. (L: compute; about 1 to 2 nights on 12
  cores)
- [ ] **B4. Translate Slumbot's bets that are off our tree.** Reuse the pseudo-harmonic mapping
  (`ActionTranslator`). Add a test with Slumbot's real action strings. (S)
- [ ] **B5. Write a Slumbot client** in Java (`poker-bot-client` or a new tool under `poker-ai`'s
  arena): log in, play hands, and parse the action strings. Log every hand to a file for
  re-scoring. It must go through the same `Observation` path as the server bots, so the bot sees
  only public information. (M)
- [ ] **B6. Variance reduction with AIVAT** (Burch et al., 2018). It is the accepted way to
  report agent-vs-agent and agent-vs-human results in poker. Without it, 100,000 hands still
  leave intervals of many mbb/hand. Implement it over our own strategy's values, validate it on
  arena matches where the true difference is known, and report raw and AIVAT results side by
  side. (M to L)
- [ ] **B7. Run the matches.** Plain blueprint, blueprint with river re-solving, and adaptive,
  each against Slumbot. Aim for ≥100,000 hands each, or as many as the API allows, and say so.
  (L: wall clock)
  Done when: there is a table with hands, raw mbb/hand ± 95%, AIVAT mbb/hand ± 95%, plus a
  figure of cumulative winnings with an interval band.
- [ ] **B8. Place the results among published Slumbot results** (for example ReBeL and
  AlphaHoldem; check each paper's exact numbers and match length), with compute used. (S)

## Part C. A stronger agent (P1; each item raises the headline number)

- [ ] **C1. Safe re-solving** on the river. Gadget or margin re-solving (Burch, Johanson and
  Bowling 2014; Moravčík et al. 2017; Brown and Sandholm 2017), replacing "unsafe" re-solving.
  Show its LBR, and that an opponent who deviates before the river cannot exploit it the way it
  can the unsafe version (build that test opponent). (M)
- [ ] **C2. Re-solving from the turn**, depth-limited, with the blueprint (or a few blueprint
  variants) at the leaves (Brown, Sandholm and Amos 2018). The river is fixed already, so the
  turn is now the largest leak (verify with LBR by street first). (L)
- [ ] **C3. LBR over the whole game**, preflop included, and with more bet sizes for the
  responder, so the lower bound is tighter. Report it beside the postflop-only number. (M)
- [ ] **C4. Train longer with checkpoints** (2, 5, 10, 20, 40, 60, 100 million iterations), and
  plot LBR by street against iterations. This makes the "river leak grows with training" claim a
  curve instead of two points. (L: compute)
- [ ] **C5. Repeat the overfitting finding** on ≥2 more seeds, and on ≥2 abstractions (50 and 200
  histogram buckets, OCHS). Done when: the curve has seed bands and the effect holds on every
  abstraction, or the paper says where it does not.

## Part D. Adaptation that reviewers cannot wave away (P0/P1)

- [ ] **D1. Baselines, in the same arena with the same opponents** (P0, M to L):
  - data-biased response (Johanson and Bowling 2009), trained in the trainer against each model;
  - restricted Nash response (Johanson et al. 2008) at 2 or 3 values of p;
  - safe exploitation that risks only what it has won so far (Ganzfried and Sandholm 2015).

  Done when: one table puts each opponent against blueprint / ours / each baseline, and a
  Pareto figure plots gain against flawed opponents vs LBR exploitability.
- [ ] **D2. A formal safety statement** (now P0, M; A2 showed adaptation raises LBR from 358 to
  807–3,214 mbb/hand, so a reviewer will ask for the fix, not only the bound). Either prove a bound for our layer, or add the
  Ganzfried–Sandholm "risk only the winnings" budget to it and prove the classic guarantee:
  expected loss is no worse than the blueprint's, up to its exploitability. A short proposition
  with proof in an appendix is enough. Then check empirically that the budget holds.
- [ ] **D3. Opponents written to defeat the layer** (P0, M). Chameleon is one. Add:
  - a "trapper" that over-folds for n hands, then exploits the bot's bluffs;
  - a "feinter" that shows a fold rate just outside the dead zone;
  - a best response trained against the adaptive agent itself (fix the adaptive agent's state
    after k hands and let the trainer compute a best response, or use LBR).

  Report how much each costs us.
- [ ] **D4. Ablations with enough hands** (P1, M: compute). 100,000 hands per cell, 3 seeds:
  - situational folds vs one global fold rate (the over-folder story);
  - dead zone on/off;
  - common random numbers on/off;
  - subtracting the believed valuation on/off;
  - tempering on/off;
  - folding weakest hands first vs uniform folding.

  Use the switches already in `AdaptiveBlueprintStrategy` (`holdem.adapt.*`).
- [ ] **D5. Learning curves** (P1, S to M). Gain over the blueprint against the number of hands
  observed (0 to 5,000), per opponent. This shows how fast the layer pays.
- [ ] **D6. Longer runs for Table V** (P1, M). 100,000 hands per opponent, ≥3 seeds, and Hard at
  ≥200,000 hands, so the 17 bb/100 cost is measured tightly (it is now ±12).
- [ ] **D7. Multi-way tables** (P2, M). The server plays up to 6 seats. One honest result at a
  six-player table of mixed bots shows where heads-up results stop applying, even if it is only
  a limitation.

## Part E. People (P0 for a human claim, otherwise P1)

- [ ] **E1. Ethics approval** from VIT's Institutional Ethics Committee for a study with people.
  Prepare a consent form, an information sheet and an anonymized data plan. **No real money**:
  use points, and if prizes are offered, they must not depend on poker results in a way that
  counts as gambling; check local rules. (M: paperwork wait)
- [ ] **E2. Write and pre-register the study design** (for example on OSF):
  - within-subject; each participant plays the plain and the adaptive Expert agent, in random
    order, without being told which is which;
  - ≥20 participants, grouped by self-reported experience;
  - a fixed number of hands each (for example 2 × 300);
  - hypotheses fixed in advance.
  (S)
- [ ] **E3. Run the study on the LAN game.** Hands are already saved to the database and
  `data/hand-history/`; add a study mode that randomizes which agent a seat gets and records it,
  without showing it to the player. (M)
- [ ] **E4. Analysis**: AIVAT-corrected win rates, paired comparison of plain vs adaptive, and a
  short questionnaire (did the bot seem to adjust to you?). (M)
- [ ] **E5. Report it honestly.** Give a power calculation: with n players and these hands, what
  difference could we detect? (S)

## Part F. Statistics and reproducibility (P0)

- [ ] **F1. Same rules for every result**: 95% intervals; at least 3 seeds for anything claimed as
  a difference; paired tests where pairing exists; say what the interval is (normal from
  per-hand standard error, or bootstrap). (S, then for each new result)
- [ ] **F2. One script per table and figure**, kept in git (for example `docs/paper-access/
  experiments/`). It regenerates the numbers and the LaTeX table from raw output. No hand-copied
  numbers. (M)
- [ ] **F3. Release the strategy and abstraction files** (git ignores them now) on Zenodo with a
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
  Slumbot result and the safe adaptation result with numbers, in 150–250 words, with no
  abbreviations. (S)
- [ ] **G2. Related work, extended and sharpened.** Add, and check, each of these:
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
- [ ] **G3. A positioning table**: each agent with its compute, whether it adapts, whether it
  re-solves, and its result vs Slumbot or humans. (S)
- [ ] **G4. Figures.** Every figure must be readable in grayscale at column width and at ≥300 dpi
  (vector PDF preferred). Needed:
  - LBR by street against iterations (C4);
  - Slumbot cumulative winnings (B7);
  - the adaptation Pareto front (D1);
  - learning curves (D5);
  - one picture of a decision: believed vs observed valuation for each action in a real spot.
  (M)
- [ ] **G5. Pseudocode** in algorithm boxes for parallel linear MCCFR, river re-solving and one
  adaptive decision. (S)
- [ ] **G6. A notation table**; define every abbreviation at first use, in the abstract and again
  in the body (IEEE Access rule). (S)
- [ ] **G7. A threats-to-validity section**: abstraction choice, synthetic opponents, API
  match length, human sample, heads-up only, 100 vs 200 bb. (S)
- [ ] **G8. An ethics and broader-impact paragraph**: bots on real-money sites break their rules;
  ours is LAN-only, with no real money; the human study was approved. (S)
- [ ] **G9. Length and form**: 10–14 pages is typical for Access. Make one full language pass for
  short, plain sentences. Add a graphical abstract (Access accepts one). Check that every table
  and figure is referenced in the text, in order. (M)

## Part H. Submission (P0, last)

- [ ] **H1. Duplicate-submission check.** IEEE Access does not accept a paper under review
  elsewhere. Do not submit the ICGA version at the same time. An arXiv preprint is allowed: post
  it, and say so in the cover letter. (S)
- [ ] **H2. Article processing charge.** IEEE Access charges an APC (about US$2,000; check the
  current amount and whether VIT has an agreement or a waiver). Decide this before submitting.
  (S)
- [ ] **H3. Go through IEEE Access's own submission checklist** line by line (template, author
  details, photo, ORCID, keywords in alphabetical order, funding, conflict of interest,
  data availability, AI disclosure). (S)
- [ ] **H4. Similarity check.** Run iThenticate or VIT's tool, and also compare against our own
  arXiv and report versions. (S)
- [ ] **H5. Cover letter**: the contribution in 3 sentences, why Access, the preprint link and
  suggested reviewers (no conflicts). (S)
- [ ] **H6. Internal review**: the professor and one other reader read the final PDF before
  submission; fix everything they flag. (M: their time)

---

## Suggested order

1. **Part A** (fixes) and **F1–F2** (statistics rules and scripts). After this, every later
   number lands in the right form.
2. **B1** (permission), then **B2–B7** (Slumbot). This is the headline; start the 200 bb training
   early because it takes the longest.
3. While it trains: **D1, D3, D4, D6** (adaptation baselines, attacks, ablations, longer runs) on
   the arena, then **D2** (safety statement).
4. **E1** paperwork as early as possible, because approval takes weeks; then **E2–E5**.
5. **C1–C5** as time allows; C1 (safe re-solving) first, since it also strengthens D2.
6. **G** (writing), then **H** (submission).

## Progress log

| Date | Item | Result |
|---|---|---|
| 2026-10-26 | Draft updated with adaptation on the blueprint (PR 17) | 6/10 estimate; this list created |
| 2026-10-26 | A1, A3, A5 | Matches section fixed; trade-off table has intervals (table*, 6 opponents); 20 references checked on Crossref/arXiv, DOIs added |
| 2026-10-26 | A2 started | Java LBR (`LbrMain`) against the playing bot; tests show the batch policy equals live play. First look: adaptive with Caller notes +5,033 ±3,372 mbb/hand (120 deals) vs blueprint +170 ±1,374 (240 deals). Full run: `experiments/lbr-adaptive.sh` → `trainer/runs/lbr-adaptive.txt` |
| 2026-10-27 | A2 done | Java LBR, 9 h run (`experiments/lbr-adaptive.txt`): blueprint 358 ±69 (100k deals; trainer LBR 243 ±97); adaptive with notes 807–3,214 (Caller worst). Paper §VII "What Adaptation Costs in Safety", Table `tab:safety`; abstract, contributions, limitations, conclusion updated |
