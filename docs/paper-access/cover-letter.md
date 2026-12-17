# Cover letter (draft for IEEE Access)

Dear Editor,

We submit "Finding and Fixing the Leaks of a Heads-Up No-Limit Hold'em Agent Trained on One Laptop" for consideration
as a regular article in IEEE Access.

**The contribution.** We show that one laptop, with no GPU, trains a heads-up
No-Limit Hold'em strategy in minutes, and we measure the agent, with search on the last two
betting rounds, against the 2018 computer poker champion Slumbot: +40 ± 183 milli-big-blinds per
hand (95%, after a luck adjustment) over 30,000 hands, a match too short to tell a level result
from the wins that larger agents report.
We introduce local best response restricted to one betting round, which shows where a strategy
loses rather than only how much, and use it to find a leak that grows as the strategy overfits its
card abstraction. Solving the river during play removes that leak and more than halves
exploitability; solving from the turn as well, with a safe re-solving gadget, lowers it by a
further 355 ± 194 milli-big-blinds per hand on paired deals, in about five seconds a decision. We also measure the cost
in exploitability of an opponent-adaptation layer, and report a seeding pitfall that silently
understates error margins in parallel evaluation.

**Why IEEE Access.** The work is applied and reproducible across computing, games and
decision-making under uncertainty, the breadth Access serves. Its main message, that strong
imperfect-information agents and the tools to diagnose them are within reach of groups without
large computing budgets, suits an open-access, multidisciplinary readership. All code is released
as open source, with a script and seed for every table and figure.

**Statements.**
- The manuscript is original, has not been published, and is not under consideration elsewhere.
  [PENDING: preprint link, if posted.]
- No human participants took part; the only outside system is Slumbot, played through its public
  interface.
- AI-assisted tools were used as described in the Acknowledgment.
- Funding: this work received no external funding. The article processing charge is paid by
  Vellore Institute of Technology.
- Conflicts of interest: none.
- Suggested reviewers (optional): [PENDING: 3 to 5 names with no conflict of interest].

Sincerely,
Santhi Krishnan (corresponding author), on behalf of Saksham Devesh Dubey and Devarsh Devang Uchat
School of Computer Science and Engineering, Vellore Institute of Technology
santhikrishnan@vit.ac.in
