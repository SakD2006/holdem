# Before submitting to IEEE Access

What is left, and who does it. Longer-term work is in `CHECKLIST.md`.

## Authors

- [ ] **Authorship.** All three authors agree on the author list and order, and each can say what
  they contributed (IEEE expects a significant intellectual contribution from each).
- [ ] **AI-use statement** (`main.tex`, Acknowledgment, red text). Agree on wording that covers how
  AI was used for the code, the experiments, the reference checks and the text. The red marker
  stays until then.
- [x] **License**: MIT (`LICENSE`, 2026-12-17), also named in `release/ZENODO-README.md`.
- [ ] **Photos** of Saksham Devesh Dubey and Devarsh Devang Uchat (passport style, about 1 x 1.25 in).
  Put them next to `main.tex` and send the file names; the biographies have empty slots.
- [ ] **ORCIDs** are entered in the submission system, not printed: Saksham 0009-0007-1096-7142,
  Devarsh 0009-0006-6939-5647, Santhi Krishnan 0000-0001-7078-5198 (check they are public).
- [ ] **Not under review elsewhere** (no ICGA or other submission of this work at the same time).
- [ ] **Preprint**: post on arXiv or not; if posted, add the link to the cover letter.
- [ ] **Suggested reviewers** (optional): 3 to 5 names with no conflict of interest.
- [ ] **Professor reads the final PDF** and everything flagged is fixed.
- [x] **Fees**: paid by VIT.
- [x] **Funding**: none (in the paper and the cover letter).

## Release (after the license)

- [ ] Commit and push the paper and code on `paper-part-a`, merge, and tag a release (for example
  `v1.0-ieee-access`).
- [ ] `docs/paper-access/release/make-release.sh` gathers the trained files (about 870 MB) with
  checksums into `trainer/runs/zenodo/`. Upload them to Zenodo (a free account), with the tag
  name in its README, and publish to get a DOI.
- [ ] Put the DOI in `main.tex` (Data and Code Availability, red text) and the cover letter.

## Final checks (after the text is frozen)

- [ ] Rebuild the PDF and read it once more; no red text left.
- [ ] Similarity check (Turnitin or iThenticate through VIT) on the final version.
- [ ] IEEE Access's submission checklist, line by line: template, keywords, author details, data
  availability, AI disclosure, manuscript type "Research Article".
- [ ] Upload `main.tex`, `main.pdf`, the figures and the photos; paste the cover letter.
