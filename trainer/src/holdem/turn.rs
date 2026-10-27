//! Turn re-solving: when the turn card is dealt, solve the rest of the hand, every river card
//! included, for every pair of hole cards both players could hold, instead of playing the
//! blueprint's turn buckets. Libratus solved the last two betting rounds this way.
//!
//! It is the river re-solver (`resolve`) with one more level: when the turn's betting ends, the
//! river is dealt. Card removal stays exact: a hand that holds the river card is left out of
//! that card's branch, and since every pair of hands that share no card meets exactly 44 of the
//! 48 river cards, each branch counts 1/44.
//!
//! The river's betting tree has the same shape whichever card comes, so the subgame keeps one
//! river tree whose vectors hold every river card side by side (river card major, then hand):
//! 48 times longer vectors instead of 48 copies of the tree, which makes a solve several times
//! faster.
//!
//! The turn keeps all the blueprint's bet sizes. On the river the subgame allows only a
//! pot-sized bet or raise and all-in (`river_actions`): here the river only has to value the
//! turn's actions. When the river comes, it is re-solved again with every size (`resolve`), from
//! the ranges this solution implies.
//!
//! Like `resolve`, this is unsafe re-solving: it trusts the ranges it is given.

use std::collections::HashMap;

use super::abstraction::all_combos;
use super::eval::{score, Card};
use super::game::{Holdem, HoldemState, ALL_IN, BIG_BLIND, CALL, FOLD, RAISE};
use crate::game::{Actions, Game, InfoKey, Turn};

/// Hands are left out of a subgame when both players hold them with less than this share of
/// their likeliest hand's weight.
const HAND_FLOOR: f64 = 1e-3;

/// River cards: the 48 not on a four-card board.
const RIVERS: usize = 48;
/// River cards a pair of hands that share no card can meet: 48 less their four cards.
const RIVERS_PER_PAIR: f64 = 44.0;

enum Kind {
    Decision {
        player: usize,
        actions: Actions,
        children: Vec<usize>,
    },
    /// `folder` loses `lost` big blinds.
    Fold {
        folder: usize,
        lost: f64,
    },
    /// A showdown for `stake` big blinds each (always on the river).
    Showdown {
        stake: f64,
    },
    /// The turn's betting is over: deal the river. The child is on the river.
    Deal {
        child: usize,
    },
}

struct Node {
    kind: Kind,
    /// On the river: vectors hold every river card's hands, `RIVERS · n` long.
    river: bool,
    /// Per action, per entry (action-major); empty except at decisions. Single precision: the
    /// river's vectors are long, and a solve is limited by how fast memory can be read.
    regrets: Vec<f32>,
    sums: Vec<f32>,
}

/// The hands of a turn subgame, and each river card's showdown order among them.
struct Hands {
    combo: Vec<usize>,
    cards: Vec<[Card; 2]>,
    rivers: Vec<River>,
    /// 1 where hand h misses river card r, at r·n + h; 0 where it holds it.
    mask: Vec<f64>,
}

struct River {
    /// Hands that miss this river card, from weakest to strongest on the full board, and the
    /// reverse.
    ascending: Vec<usize>,
    descending: Vec<usize>,
    scores: Vec<u32>,
}

impl Hands {
    fn new(board: &[Card; 4], keep: impl Fn(usize) -> bool) -> Hands {
        let used = board.iter().fold(0u64, |m, c| m | 1 << c);
        let (mut combo, mut cards) = (Vec::new(), Vec::new());
        for (index, hole) in all_combos().into_iter().enumerate() {
            if used & (1 << hole[0] | 1 << hole[1]) == 0 && keep(index) {
                combo.push(index);
                cards.push(hole);
            }
        }
        let n = cards.len();
        let mut mask = vec![0f64; RIVERS * n];
        let rivers = (0..52u8)
            .filter(|c| used & (1 << c) == 0)
            .enumerate()
            .map(|(r, card)| {
                let valid: Vec<bool> = cards.iter().map(|h| h[0] != card && h[1] != card).collect();
                for (h, &ok) in valid.iter().enumerate() {
                    mask[r * n + h] = if ok { 1.0 } else { 0.0 };
                }
                let scores: Vec<u32> = cards
                    .iter()
                    .zip(&valid)
                    .map(|(h, &ok)| {
                        if ok {
                            score(&[h[0], h[1], board[0], board[1], board[2], board[3], card])
                        } else {
                            0
                        }
                    })
                    .collect();
                let mut ascending: Vec<usize> = (0..n).filter(|i| valid[*i]).collect();
                ascending.sort_by_key(|i| scores[*i]);
                let descending = ascending.iter().rev().copied().collect();
                River { ascending, descending, scores }
            })
            .collect::<Vec<_>>();
        assert_eq!(rivers.len(), RIVERS);
        Hands { combo, cards, rivers, mask }
    }

    fn len(&self) -> usize {
        self.combo.len()
    }

    /// How long a node's vectors are.
    fn width(&self, river: bool) -> usize {
        if river {
            RIVERS * self.len()
        } else {
            self.len()
        }
    }

    /// For each hand, the opponent weight on hands that share no card with it.
    fn compatible(&self, opponent: &[f64], out: &mut [f64]) {
        let total: f64 = opponent.iter().sum();
        let mut per_card = [0f64; 52];
        for (w, c) in opponent.iter().zip(&self.cards) {
            per_card[c[0] as usize] += w;
            per_card[c[1] as usize] += w;
        }
        for (i, o) in out.iter_mut().enumerate() {
            *o = total - per_card[self.cards[i][0] as usize] - per_card[self.cards[i][1] as usize]
                + opponent[i];
        }
    }

    /// The value at a fold, per unit lost, for the player who did not fold.
    fn fold_value(&self, river: bool, opponent: &[f64]) -> Vec<f64> {
        let n = self.len();
        let mut out = vec![0f64; self.width(river)];
        if river {
            for r in 0..RIVERS {
                let span = r * n..(r + 1) * n;
                self.compatible(&opponent[span.clone()], &mut out[span.clone()]);
                for (o, m) in out[span.clone()].iter_mut().zip(&self.mask[span]) {
                    *o *= m;
                }
            }
        } else {
            self.compatible(opponent, &mut out);
        }
        out
    }

    /// For each river card and hand that misses it, (opponent weight it beats) − (weight that
    /// beats it), card removal included. `opponent` is zero on hands holding the river card.
    fn showdown(&self, opponent: &[f64]) -> Vec<f64> {
        let n = self.len();
        let mut out = vec![0f64; RIVERS * n];
        for (r, river) in self.rivers.iter().enumerate() {
            let opp = &opponent[r * n..(r + 1) * n];
            let res = &mut out[r * n..(r + 1) * n];
            for descending in [false, true] {
                let order = if descending { &river.descending } else { &river.ascending };
                let m = order.len();
                let (mut total, mut per_card) = (0f64, [0f64; 52]);
                let mut start = 0;
                while start < m {
                    let mut end = start;
                    while end < m && river.scores[order[end]] == river.scores[order[start]] {
                        end += 1;
                    }
                    for &i in &order[start..end] {
                        let weight =
                            total - per_card[self.cards[i][0] as usize] - per_card[self.cards[i][1] as usize];
                        res[i] += if descending { -weight } else { weight };
                    }
                    for &i in &order[start..end] {
                        total += opp[i];
                        per_card[self.cards[i][0] as usize] += opp[i];
                        per_card[self.cards[i][1] as usize] += opp[i];
                    }
                    start = end;
                }
            }
        }
        out
    }

    /// Turn weights copied to every river card, without the hands that hold it.
    fn expand(&self, weights: &[f64]) -> Vec<f64> {
        let n = self.len();
        let mut out = vec![0f64; RIVERS * n];
        for r in 0..RIVERS {
            for h in 0..n {
                out[r * n + h] = weights[h] * self.mask[r * n + h];
            }
        }
        out
    }

    /// River values brought back to the turn: each hand's average over the river cards it can meet.
    fn collapse(&self, values: &[f64]) -> Vec<f64> {
        let n = self.len();
        let mut out = vec![0f64; n];
        for r in 0..RIVERS {
            for h in 0..n {
                out[h] += values[r * n + h];
            }
        }
        for o in out.iter_mut() {
            *o /= RIVERS_PER_PAIR;
        }
        out
    }
}

/// The actions kept at a river decision inside a turn subgame: fold, call, all-in, and one
/// raise, the pot-sized one where there is a choice.
fn river_actions(game: &Holdem, state: &HoldemState) -> Actions {
    let legal = game.legal_actions(state);
    let pot_sized = if legal.contains(&(RAISE + 1)) { RAISE + 1 } else { RAISE };
    let mut out = Actions::new();
    for a in legal {
        if a == FOLD || a == CALL || a == ALL_IN || a == pot_sized {
            out.push(a);
        }
    }
    out
}

/// A solved turn: for every turn decision, each hand's average strategy.
pub struct TurnSolution {
    index: HashMap<InfoKey, usize>,
    nodes: Vec<Node>,
    hand_of_combo: Vec<Option<usize>>,
    hands: usize,
    pub iterations: usize,
    pub decisions: usize,
}

fn node_key(game: &Holdem, state: &HoldemState) -> InfoKey {
    game.info_key_with_bucket(state, 0)
}

fn average(node: &Node, actions: usize, width: usize, entry: usize) -> Vec<f64> {
    let sums: Vec<f64> = (0..actions).map(|a| (node.sums[a * width + entry] as f64).max(0.0)).collect();
    let total: f64 = sums.iter().sum();
    if total > 0.0 {
        sums.iter().map(|s| s / total).collect()
    } else {
        vec![1.0 / actions as f64; actions]
    }
}

impl TurnSolution {
    /// The average strategy of hand `combo` at a turn decision `state`, in the order of the legal
    /// actions, or `None` if `state` is not a turn decision of this subgame or the hand was left
    /// out.
    pub fn probs(&self, game: &Holdem, state: &HoldemState, combo: usize) -> Option<Vec<f64>> {
        if state.street() != 2 {
            return None;
        }
        let node = &self.nodes[*self.index.get(&node_key(game, state))?];
        let hand = self.hand_of_combo[combo]?;
        let Kind::Decision { actions, .. } = &node.kind else { return None };
        Some(average(node, actions.len(), self.hands, hand))
    }

    /// How much the average strategy could be beaten inside this subgame (see
    /// `RiverSolution::exploitability`), in big blinds per unit of joint range weight.
    pub fn exploitability(&self, ranges: [&[f64]; 2], board: &[Card; 4]) -> f64 {
        let hands = Hands::new(board, |c| self.hand_of_combo[c].is_some());
        let r = |p: usize| -> Vec<f64> { hands.combo.iter().map(|c| ranges[p][*c]).collect() };
        let (r0, r1) = (r(0), r(1));
        let mut total = 0.0;
        for (me, mine, theirs) in [(0, &r0, &r1), (1, &r1, &r0)] {
            let best = self.best_response(0, me, theirs, &hands);
            total += best.iter().zip(mine.iter()).map(|(v, w)| v * w).sum::<f64>();
        }
        let mut compatible = vec![0f64; hands.len()];
        hands.compatible(&r1, &mut compatible);
        let mass: f64 = compatible.iter().zip(&r0).map(|(c, w)| c * w).sum();
        if mass > 0.0 {
            total / (2.0 * mass)
        } else {
            0.0
        }
    }

    fn best_response(&self, at: usize, me: usize, opponent: &[f64], hands: &Hands) -> Vec<f64> {
        let node = &self.nodes[at];
        let width = hands.width(node.river);
        match &node.kind {
            Kind::Fold { folder, lost } => {
                let sign = if *folder == me { -lost } else { *lost };
                hands.fold_value(node.river, opponent).into_iter().map(|w| sign * w).collect()
            }
            Kind::Showdown { stake } => hands.showdown(opponent).into_iter().map(|w| stake * w).collect(),
            Kind::Deal { child } => {
                hands.collapse(&self.best_response(*child, me, &hands.expand(opponent), hands))
            }
            Kind::Decision { player, actions, children } => {
                if *player == me {
                    let mut best = vec![f64::NEG_INFINITY; width];
                    for &child in children {
                        for (b, v) in best.iter_mut().zip(self.best_response(child, me, opponent, hands)) {
                            *b = b.max(v);
                        }
                    }
                    best
                } else {
                    let mut value = vec![0f64; width];
                    for (a, &child) in children.iter().enumerate() {
                        let reach: Vec<f64> = (0..width)
                            .map(|e| opponent[e] * average(node, actions.len(), width, e)[a])
                            .collect();
                        for (v, x) in value.iter_mut().zip(self.best_response(child, me, &reach, hands)) {
                            *v += x;
                        }
                    }
                    value
                }
            }
        }
    }
}

/// Solves the subgame that starts at `root` (a state on the turn, before anyone acts) for
/// `iterations` rounds of discounted CFR. `board` holds the four cards out; `ranges[p][combo]`
/// is how likely player `p` is to hold each pair of hole cards, up to a constant.
pub fn solve(
    game: &Holdem,
    root: &HoldemState,
    board: &[Card; 4],
    ranges: [&[f64]; 2],
    iterations: usize,
) -> TurnSolution {
    assert_eq!(root.street(), 2, "turn re-solving starts on the turn");
    // Hands neither player holds to any real degree change little; leaving them out makes the
    // vectors shorter.
    let floor: [f64; 2] = std::array::from_fn(|p| HAND_FLOOR * ranges[p].iter().copied().fold(0.0, f64::max));
    let hands = Hands::new(board, |c| ranges[0][c] > floor[0] || ranges[1][c] > floor[1]);
    let n = hands.len();
    let mut nodes = Vec::new();
    let mut index = HashMap::new();
    build(game, root, false, &mut nodes, &mut index, &hands);
    let decisions = nodes.iter().filter(|node| matches!(node.kind, Kind::Decision { .. })).count();
    let mut hand_of_combo = vec![None; 1326];
    for (h, c) in hands.combo.iter().enumerate() {
        hand_of_combo[*c] = Some(h);
    }
    let reach: [Vec<f64>; 2] = std::array::from_fn(|p| hands.combo.iter().map(|c| ranges[p][*c]).collect());
    let mut solver = Solver { nodes, hands: &hands };
    for t in 1..=iterations {
        for traverser in 0..2 {
            solver.walk(0, traverser, &reach[traverser], &reach[1 - traverser]);
        }
        solver.discount(t as f64);
    }
    TurnSolution { index, nodes: solver.nodes, hand_of_combo, hands: n, iterations, decisions }
}

fn build(
    game: &Holdem,
    state: &HoldemState,
    river: bool,
    nodes: &mut Vec<Node>,
    index: &mut HashMap<InfoKey, usize>,
    hands: &Hands,
) -> usize {
    let bb = BIG_BLIND as f64;
    let at = nodes.len();
    let all_in_showdown = matches!(game.turn(state), Turn::Terminal) && state.folder().is_none();
    if !river && (state.street() == 3 || all_in_showdown) {
        nodes.push(Node { kind: Kind::Deal { child: 0 }, river, regrets: Vec::new(), sums: Vec::new() });
        let child = build(game, state, true, nodes, index, hands);
        nodes[at].kind = Kind::Deal { child };
        return at;
    }
    let kind = match game.turn(state) {
        Turn::Terminal => match state.folder() {
            Some(folder) => Kind::Fold { folder, lost: state.committed(folder) as f64 / bb },
            None => Kind::Showdown { stake: state.committed(0).min(state.committed(1)) as f64 / bb },
        },
        Turn::Chance => unreachable!("the cards are dealt"),
        Turn::Player(player) => {
            let actions =
                if state.street() == 3 { river_actions(game, state) } else { game.legal_actions(state) };
            Kind::Decision { player, actions, children: Vec::new() }
        }
    };
    let width = match &kind {
        Kind::Decision { actions, .. } => actions.len() * hands.width(river),
        _ => 0,
    };
    nodes.push(Node { kind, river, regrets: vec![0.0; width], sums: vec![0.0; width] });
    if let Kind::Decision { actions, .. } = &nodes[at].kind {
        let actions = *actions;
        if !river {
            index.insert(node_key(game, state), at);
        }
        let children: Vec<usize> =
            actions.iter().map(|a| build(game, &game.apply(state, *a), river, nodes, index, hands)).collect();
        if let Kind::Decision { children: slot, .. } = &mut nodes[at].kind {
            *slot = children;
        }
    }
    at
}

struct Solver<'a> {
    nodes: Vec<Node>,
    hands: &'a Hands,
}

impl Solver<'_> {
    /// Discounted CFR after iteration `t`, as in `resolve`.
    fn discount(&mut self, t: f64) {
        let positive = t.powf(1.5) / (t.powf(1.5) + 1.0);
        let average = (t / (t + 1.0)).powi(2);
        for node in &mut self.nodes {
            let (positive, average) = (positive as f32, average as f32);
            for r in node.regrets.iter_mut() {
                *r *= if *r > 0.0 { positive } else { 0.5 };
            }
            for x in node.sums.iter_mut() {
                *x *= average;
            }
        }
    }

    /// The traverser's counterfactual value of each entry (hand, or river card and hand) at `at`.
    fn walk(&mut self, at: usize, traverser: usize, own: &[f64], opponent: &[f64]) -> Vec<f64> {
        let river = self.nodes[at].river;
        let m = self.hands.width(river);
        if opponent.iter().all(|w| *w == 0.0) {
            return vec![0.0; m];
        }
        let (player, actions, children) = match &self.nodes[at].kind {
            Kind::Fold { folder, lost } => {
                let sign = if *folder == traverser { -lost } else { *lost };
                let mut v = self.hands.fold_value(river, opponent);
                v.iter_mut().for_each(|x| *x *= sign);
                return v;
            }
            Kind::Showdown { stake } => {
                let mut v = self.hands.showdown(opponent);
                v.iter_mut().for_each(|x| *x *= stake);
                return v;
            }
            Kind::Deal { child } => {
                let child = *child;
                let (own_r, opponent_r) = (self.hands.expand(own), self.hands.expand(opponent));
                let v = self.walk(child, traverser, &own_r, &opponent_r);
                return self.hands.collapse(&v);
            }
            Kind::Decision { player, actions, children } => (*player, actions.len(), children.clone()),
        };
        // Regret matching, entry by entry.
        let mut strategy = vec![0f64; actions * m];
        {
            let regrets = &self.nodes[at].regrets;
            let mut total = vec![0f64; m];
            for a in 0..actions {
                for (t, r) in total.iter_mut().zip(&regrets[a * m..(a + 1) * m]) {
                    *t += (*r as f64).max(0.0);
                }
            }
            let uniform = 1.0 / actions as f64;
            for a in 0..actions {
                let row = &regrets[a * m..(a + 1) * m];
                for (e, s) in strategy[a * m..(a + 1) * m].iter_mut().enumerate() {
                    *s = if total[e] > 0.0 { (row[e] as f64).max(0.0) / total[e] } else { uniform };
                }
            }
        }
        let mut value = vec![0f64; m];
        if player == traverser {
            let mut values = Vec::with_capacity(actions);
            for (a, &child) in children.iter().enumerate() {
                let s = &strategy[a * m..(a + 1) * m];
                let reach: Vec<f64> = own.iter().zip(s).map(|(o, p)| o * p).collect();
                let v = self.walk(child, traverser, &reach, opponent);
                for ((x, y), p) in value.iter_mut().zip(&v).zip(s) {
                    *x += p * y;
                }
                values.push(v);
            }
            let node = &mut self.nodes[at];
            for (a, v) in values.iter().enumerate() {
                let s = &strategy[a * m..(a + 1) * m];
                let regrets = &mut node.regrets[a * m..(a + 1) * m];
                for ((r, y), x) in regrets.iter_mut().zip(v).zip(&value) {
                    *r += (y - x) as f32;
                }
                let sums = &mut node.sums[a * m..(a + 1) * m];
                for ((x, o), p) in sums.iter_mut().zip(own).zip(s) {
                    *x += (o * p) as f32;
                }
            }
        } else {
            for (a, &child) in children.iter().enumerate() {
                let s = &strategy[a * m..(a + 1) * m];
                let reach: Vec<f64> = opponent.iter().zip(s).map(|(o, p)| o * p).collect();
                for (x, y) in value.iter_mut().zip(self.walk(child, traverser, own, &reach)) {
                    *x += y;
                }
            }
        }
        value
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::holdem::abstraction::CategoryBuckets;
    use crate::holdem::eval::parse;
    use std::sync::Arc;

    /// A hand checked through to the turn, with the given board.
    fn turn_root(game: &Holdem, board: &[Card; 5]) -> HoldemState {
        let holes: [[Card; 2]; 2] = [[48, 49], [50, 51]]; // the four aces, on no test board
        let mut s = game.deal(holes, board);
        while s.street() < 2 {
            s = game.apply(&s, CALL);
        }
        s
    }

    fn uniform(board: &[Card; 4]) -> Vec<f64> {
        let used = board.iter().fold(0u64, |m, c| m | 1 << c);
        all_combos()
            .into_iter()
            .map(|h| if used & (1 << h[0] | 1 << h[1]) == 0 { 1.0 } else { 0.0 })
            .collect()
    }

    #[test]
    fn solving_longer_leaves_less_to_exploit() {
        let game = Holdem::new(Arc::new(CategoryBuckets));
        let c = parse("Kh 9d 5c 2s");
        let board = [c[0], c[1], c[2], c[3]];
        // The fifth card only fills the state's showdown scores, which the subgame does not use.
        let root = turn_root(&game, &[c[0], c[1], c[2], c[3], 0]);
        let range = uniform(&board);
        let short = solve(&game, &root, &board, [&range, &range], 10);
        let long = solve(&game, &root, &board, [&range, &range], 150);
        let (a, b) =
            (short.exploitability([&range, &range], &board), long.exploitability([&range, &range], &board));
        assert!(b < a / 2.0, "10 iterations {a}, 150 iterations {b}");
        assert!(b < 0.12, "exploitability {b} big blinds");
    }

    #[test]
    fn every_pair_of_hands_meets_44_river_cards() {
        let c = parse("Kh 9d 5c 2s");
        let hands = Hands::new(&[c[0], c[1], c[2], c[3]], |_| true);
        let (i, j) = (0, hands.len() - 1);
        assert!(hands.cards[i].iter().all(|x| !hands.cards[j].contains(x)));
        let n = hands.len();
        let both = (0..RIVERS).filter(|r| hands.mask[r * n + i] * hands.mask[r * n + j] == 1.0).count();
        assert_eq!(both as f64, RIVERS_PER_PAIR);
    }
}

#[cfg(test)]
mod size {
    use super::*;
    use crate::holdem::abstraction::CategoryBuckets;
    use crate::holdem::eval::parse;
    use std::sync::Arc;

    #[test]
    #[ignore]
    fn print_size_and_speed() {
        let game = Holdem::new(Arc::new(CategoryBuckets));
        let c = parse("Kh 9d 5c 2s");
        let board = [c[0], c[1], c[2], c[3]];
        let mut s = game.deal([[48, 49], [50, 51]], &[c[0], c[1], c[2], c[3], 0]);
        while s.street() < 2 {
            s = game.apply(&s, CALL);
        }
        let used = board.iter().fold(0u64, |m, c| m | 1 << c);
        let range: Vec<f64> = all_combos()
            .into_iter()
            .map(|h| if used & (1 << h[0] | 1 << h[1]) == 0 { 1.0 } else { 0.0 })
            .collect();
        let t = std::time::Instant::now();
        for iterations in [25, 50, 100] {
            let samples = 0;
            let t = std::time::Instant::now();
            let solution = solve(&game, &s, &board, [&range, &range], iterations);
            println!(
                "samples {samples}: {:?} for {iterations} iterations, exploitability {:.4} bb",
                t.elapsed(),
                solution.exploitability([&range, &range], &board)
            );
        }
        let solution = solve(&game, &s, &board, [&range, &range], 1);
        let turn_nodes = solution.index.len();
        let chance = solution.nodes.iter().filter(|n| matches!(n.kind, Kind::Deal { .. })).count();
        println!(
            "nodes {} decisions {} turn decisions {} chance {} hands {} : {:?} for 5 iterations",
            solution.nodes.len(),
            solution.decisions,
            turn_nodes,
            chance,
            solution.hands,
            t.elapsed()
        );
    }
}
