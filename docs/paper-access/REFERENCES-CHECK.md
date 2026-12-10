# Reference check, 2026-12-08

Every reference in `main.tex` was checked twice:
- **The entry:** authors, title, venue, year, volume and pages, and DOI. Checked against Crossref (all 16 DOIs resolved and matched), arXiv, and OpenAlex. DBLP and Semantic Scholar refused automated lookups.
- **The claim:** what the paper says each source shows, checked against the source's own text wherever it could be read.

**Retractions:** Crossref lists no retraction, correction or other update notice for any of the 16 DOIs. OpenAlex marks none of the references as retracted.

## What was wrong, and the fix

| # | Where | Problem | Fix |
|---|---|---|---|
| 1 | Intro, 1st paragraph | Said Libratus *and Pluribus* compute an approximate Nash equilibrium. The Pluribus paper says its methods "are not guaranteed to converge to a Nash equilibrium outside of two-player zero-sum games", and that its goal is not a specific solution concept. | Libratus: approximate equilibrium. Pluribus: self-play strategy with no equilibrium guarantee. |
| 2 | Related work, opponent modeling | Cited Ganzfried and Sandholm 2011 for *safe* exploitation. That paper is deviation-based best response: it mixes an equilibrium with observed frequencies and best-responds. It is not safe. | Safe exploitation now cites only Ganzfried and Sandholm 2015. The 2011 paper is described for what it is (and it is the closest prior work to our adaptation layer). |
| 3 | Intro, Related work, Results | Cited Johanson et al. 2013 for "more exploitable in the real game while converging in the abstraction" (overfitting). That result is Johanson, Waugh, Bowling and Zinkevich, IJCAI 2011, Fig. 6 ("essentially a form of overfitting"). The 2013 paper only cites it. | Added Johanson et al. 2011 and cited it for overfitting. Johanson 2013 stays cited for distribution-aware abstraction and OCHS (8 clusters, its Table 1), which it does contain. |
| 4 | Canonical deals; Table "Checks Against Published Values" | Said 13,960,050 turns is Waugh's published count. Waugh's Table 1 gives 1,286,792 flops (correct) but **55,190,538** turns, because he keeps the turn card apart from the flop. 13,960,050 is right for the board taken as one set, but Waugh never publishes it. | Text and table now say which count is which. Both numbers were checked by Burnside's lemma (`experiments/canonical-counts.py`), which also gives 169 preflop, 123,156,254 river (board as one set) and Waugh's 2,428,287,420. |
| 5 | Slumbot section | Said AIVAT "needs the strategies of both players". AIVAT's abstract says it uses "the explicit strategy of a subset of the agents". Its one-sided version (one player's strategy) still cut the standard deviation by 99.8% in Leduc, and Pluribus used AIVAT against humans whose strategies were unknown. | Now: AIVAT needs only our strategy, plus value estimates at our decisions and chance events, which we have not built. |
| 6 | Slumbot result (pending text) | "ReBeL … and Supremus … over their 150,000 hands". Supremus played 150,000 hands. ReBeL's paper gives no hand count against Slumbot. | The 150,000 is now attached to Supremus only. |
| 7 | Related work | "Baby Tartanian8 won the ACPC 2016". It won the total-bankroll event and placed 3rd in instant runoff. | Now "(total bankroll, 2016)". |

## Entries completed or corrected

- **New DOIs for AAMAS papers.** AAMAS papers now have Crossref DOIs (prefix 10.65109), so these were added: Waugh 2009 (umek3334), Johanson 2013 (iylh7767), Bard 2013 (svvd7775), Ganzfried 2011 (qrfz3633), Milec 2024 (zpwf3614).
- **Brown, Sandholm and Amos 2018:** was arXiv only; now its published version, NeurIPS 31, pp. 7663–7674.
- **Brown et al. 2019 (Deep CFR):** added ICML, PMLR vol. 97, pp. 793–802.
- **Student of Games:** added article number eadg3256.
- **AIVAT:** added pp. 949–956 (OpenAlex; Crossref has no pages).
- **Hogwild!:** author order changed to the paper's own title page, Niu, Recht, Ré, Wright. The NeurIPS index lists Recht, Ré, Wright, Niu.
- **New reference: Lanctot et al. 2019, OpenSpiel,** because the validation table names OpenSpiel's NashConv.
- **Order:** references renumbered in order of first citation. There are now 43.

## All references

✓ means checked and correct. "Abstract" means the claim was checked against the abstract or a secondary source, because the full text was not read.
"Standard" means a textbook fact about the method, checked from knowledge and not against the source this time.

| Key | Entry | Claim in our paper | How checked |
|---|---|---|---|
| brown2018 Libratus | ✓ Crossref | ✓ approximate equilibrium; solves turn and river to the end; unsafe solving at the first turn subgame, then safe; off-tree bets solved in real time; 147 mbb | full text |
| brown2019 Pluribus | ✓ Crossref | ✓ 12,400 core-hours, 8 days, 64 cores, <512 GB; 2 × E5-2695 v3 (28 cores), <128 GB; 1–33 s per search; 20 s per hand; 48 ± 25 (SE); Linear CFR early; depth-limited. Nash wording fixed (#1). | full text |
| lisy2017 LBR | ✓ arXiv (AAAI-17 workshop) | ✓ range tracking, check/call-down assumption; an *approximate* lower bound | full text |
| johanson2011 | ✓ IJCAI 2011 pp. 258–265 | ✓ overfitting, Fig. 6 | full text |
| waugh2009 | ✓ Crossref/OpenAlex, pp. 781–788 | ✓ finer abstraction can be more exploitable | abstract and Johanson 2013's summary |
| johanson2013 | ✓ pp. 271–278 | ✓ distribution-aware abstraction, OCHS with 8 clusters | full text |
| zinkevich2007 | ✓ NIPS 20, pp. 1729–1736 | ✓ CFR | standard |
| tammelin2014 | ✓ arXiv | ✓ CFR+ | standard |
| brown2019dcfr | ✓ Crossref | ✓ DCFR; α=1.5, β=0, γ=2 and the discount formulas | standard |
| bowling2015 | ✓ Crossref | ✓ HULHE essentially solved with CFR+ | standard |
| lanctot2009 | ✓ NIPS 22, pp. 1078–1086 | ✓ MCCFR, external sampling | standard |
| schmid2019 | ✓ Crossref | ✓ baselines | abstract |
| brown2019deep | ✓ arXiv + PMLR | ✓ | abstract |
| steinberger2020 | ✓ arXiv (no venue version) | ✓ | abstract |
| brown2016baby | ✓ IJCAI 2016 pp. 4238–4239 | ✓ tabular, MCCFR, no search; total bankroll (#7) | full text |
| jackson2013 | ✓ AAAI-13 workshop (OpenAlex); tech. rep. number from the 12-07 check, not re-fetched (aaai.org blocks scripts) | ✓ Slumbot; 2018 winner and "no lookahead search" are supported by Zarick et al. | Zarick et al. full text |
| moravcik2017 | ✓ Crossref | ✓ depth-limited search with value nets; reports what DeepStack wins against a restricted LBR | standard; Zarick et al. |
| brown2018depth | ✓ NeurIPS 31 | ✓ | abstract |
| zarick2020 | ✓ arXiv | ✓ 176 ± 44 (SE) over 150,000 hands; DeepStack copy −63 ± 40; LBR results; 85 M subgames (50 + 20 + 5 + 10 M); Slumbot won 2018 and does not search | full text |
| brown2020 ReBeL | ✓ NeurIPS 33, pp. 17057–17069 | ✓ 45 ± 5 (SD); Libratus 147 ± 39; up to 128 machines × 8 GPUs for data generation; LBR restricted to fold/call/pot/all-in | full text |
| schmid2023 | ✓ Crossref | ✓ | abstract |
| zhao2022 AlphaHoldem | ✓ Crossref | ✓ 111.56 ± 16.06 (95%) over 100,000 hands; 8 GPUs, 64 cores, 3 days | full text (supplied by you) |
| burch2014 | ✓ Crossref | ✓ re-solving gadget (Resolve) | standard |
| moravcik2016 | ✓ Crossref | ✓ Maxmargin | standard |
| brown2017safe | ✓ arXiv/NeurIPS 30 pp. 689–699 | ✓ safe and nested solving | standard; Libratus ref. 43 |
| ganzfried2013 | ✓ IJCAI pp. 120–128 | ✓ pseudo-harmonic formula identical to Eq. (translate); rounding exploitable | full text |
| waugh2013 | ✓ (author's copy carries a 2015 AAAI copyright line; listed everywhere as the 2013 workshop) | flop ✓; turn count fixed (#4) | full text |
| timbers2022 | ✓ Crossref | ✓ | abstract |
| burch2018 AIVAT | ✓ Crossref | fixed (#5) | full text (arXiv) |
| billings1998 | ✓ AAAI-98 PDF | ✓ | full text |
| billings2002 | ✓ Crossref | ✓ | standard |
| southey2005 | ✓ arXiv says UAI 2005; pp. 550–558 not checked against a source | ✓ Bayesian modeling | abstract |
| bard2013 | ✓ | ✓ implicit modeling over a portfolio | abstract |
| nashed2022 | ✓ Crossref | ✓ survey | standard |
| johanson2008 | ✓ NIPS 20, pp. 721–728 | ✓ restricted Nash response | standard |
| johanson2009 | ✓ AISTATS, pp. 264–271 | ✓ data-biased response | standard |
| ganzfried2011 | ✓ | fixed (#2) | abstract |
| ganzfried2015 | ✓ Crossref | ✓ safe exploitation | standard |
| milec2024 | ✓ | ✓ | abstract |
| recht2011 | ✓ NIPS 24, pp. 693–701; authors reordered | ✓ lock-free updates | standard |
| steele2014 | ✓ Crossref | ✓ SplitMix | standard |
| lanctot2019 | ✓ arXiv | ✓ | — |
| claude | — | AI disclosure | — |

## Resolved 2026-12-10

- **Burch 2014 and Moravčík 2016:** neither Crossref nor OpenAlex records page numbers, and AAAI's and DBLP's sites put automated visitors behind a bot check, which we do not get around. The entries keep volume, issue and DOI, which identify them uniquely; IEEE style allows omitting pages that the publisher does not assign.
- **Southey 2005:** "pp. 550–558" could not be confirmed (arXiv, Crossref and the PDF give no pages), so it was replaced with arXiv:1207.1411.
- **Leduc first player's value, −0.0856:** no primary source found (the Southey et al. paper that introduced Leduc does not state it). The table now marks it as computed: DCFR, 20,000 iterations, −0.08561 at exploitability 7×10⁻⁶.
