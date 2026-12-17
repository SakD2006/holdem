# Strategy and abstraction files for "Finding and Fixing the Leaks of a Heads-Up No-Limit Hold'em Agent Trained on One Laptop"

Saksham Devesh Dubey, Devarsh Devang Uchat and Santhi Krishnan,
School of Computer Science and Engineering, Vellore Institute of Technology.

These are the trained files behind the paper's results. The code that makes and reads them is at
https://github.com/SakD2006/holdem (release `TAG`). Every table's script is listed in
`docs/paper-access/experiments/README.md` there; the scripts expect these files in `trainer/runs/`.

| File | What it is | Used for |
|---|---|---|
| `abstraction-h200.bin` | Card abstraction: 200 histogram buckets per round after the flop | Every result after Table 5 |
| `bp-h200-2000000.bin` | Blueprint, 100 big blinds, 2 million iterations | Tables 6 and 7 |
| `bp-h200-20000000.bin` | Blueprint, 100 big blinds, 20 million iterations | Table 6 |
| `bp-h200-60000000.bin` | Blueprint, 100 big blinds, 60 million iterations | Tables 6 to 9, 13 to 15; the Expert bot |
| `bp-deep.bin` | Blueprint, 200 big blinds (deep tree), 60 million iterations | Tables 10 and 11 (Slumbot) |
| `abstraction-50.bin` | Card abstraction: 50 buckets per round | Table 3 (training speed) |
| `slumbot-deep.jsonl` | Every hand of the Slumbot match, one JSON line each | Table 11, Fig. 4 |
| `SHA256SUMS` | Checksums of the files above | `shasum -a 256 -c SHA256SUMS` |

Every file can also be rebuilt from the code with the commands in the repository's `CLAUDE.md`
and `trainer/README.md`, with the seeds in each script. Training is parallel, so a retrained
blueprint matches these files in strength (within the stated margins), not byte for byte.

Formats: the abstractions start with `HOLDEMAB` and are written and read by
`trainer/src/holdem/abstraction.rs`; the blueprints start with `HOLDEMBP` (100 big blinds) or
`HOLDEMB2` (records its game tree), are written by `trainer/src/solver/parallel.rs` and are read in Java by `poker-ai`'s `BlueprintTable`. All
numbers are little-endian.

License: MIT (the same as the code; see `LICENSE` in the repository).
