//! Depth-limited flop search (Brown, Sandholm and Amos, 2018): when the flop is dealt, solve the
//! flop's betting for every pair of hole cards both players could hold, instead of playing the
//! blueprint's flop buckets.
//!
//! The subgame stops where the flop's betting ends. There the bot is assumed to play the
//! blueprint to the end of the hand, and its opponent chooses, hand by hand, one of `k`
//! continuation strategies: the blueprint, and the blueprint with folding, calling or raising
//! made `BIAS` times likelier at each of its later decisions (as Pluribus did). The choice is one
//! more decision of the subgame, so the solution cannot count on the opponent playing exactly the
//! blueprint later on.
//!
//! What a pair of hands wins from a leaf depends on the turn and river cards. The subgame uses a
//! fixed sample of them (`runouts` river cards for each turn card), and each iteration of CFR
//! walks one or more of them (public chance sampling). On each sampled run-out the continuation
//! is walked with range vectors: the blueprint plays each hand from its turn or river bucket,
//! showdowns are exact, card removal included.
//!
//! This is a prototype for measurement (`trainer lbr --resolve-flop`): unsafe re-solving (it
//! trusts the ranges it is given), not yet ported to the Java bot.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::thread;

use super::abstraction::all_combos;
use super::eval::{score, Card};
use super::game::{Holdem, HoldemState, BIG_BLIND, CALL, FOLD};
use super::play::strategy_or_call;
use crate::game::{Actions, Game, InfoKey, Turn};
use crate::rng::Rng;
use crate::solver::Policy;

/// Hands are left out of a subgame when both players hold them with less than this share of
/// their likeliest hand's weight (as in `turn`).
const HAND_FLOOR: f64 = 1e-3;
/// How much likelier a biased continuation makes its favoured kind of action.
pub const BIAS: f64 = 5.0;
/// Cards left after the flop, and the ordered (turn, river) pairs a pair of hands that share no
/// card can meet: 49·48 in all, 45·44 for the pair.
const RUNOUTS_ALL: f32 = 49.0 * 48.0;
const RUNOUTS_PER_PAIR: f32 = 45.0 * 44.0;

/// Settings of a flop solve.
#[derive(Clone, Copy, Debug)]
pub struct FlopOptions {
    pub iterations: usize,
    /// Continuation strategies the opponent chooses from at the leaves, 1 to 4: the blueprint,
    /// then biased to fold, to call, to raise.
    pub continuations: usize,
    /// Sampled river cards per turn card (each of the 49 turn cards is in the sample).
    pub rivers_per_turn: usize,
    /// Run-outs walked per iteration.
    pub batch: usize,
    pub threads: usize,
    pub seed: u64,
}

impl Default for FlopOptions {
    fn default() -> Self {
        FlopOptions { iterations: 200, continuations: 4, rivers_per_turn: 2, batch: 1, threads: 1, seed: 1 }
    }
}

// ---------------------------------------------------------------------------------------------
// Hands and run-outs

/// The hands of a flop subgame.
struct Hands {
    combo: Vec<usize>,
    cards: Vec<[Card; 2]>,
    /// For each card, the hands that hold it.
    holding: Vec<Vec<u32>>,
}

impl Hands {
    fn new(board: &[Card; 3], keep: impl Fn(usize) -> bool) -> Hands {
        let used = board.iter().fold(0u64, |m, c| m | 1 << c);
        let (mut combo, mut cards) = (Vec::new(), Vec::new());
        for (index, hole) in all_combos().into_iter().enumerate() {
            if used & (1 << hole[0] | 1 << hole[1]) == 0 && keep(index) {
                combo.push(index);
                cards.push(hole);
            }
        }
        let mut holding = vec![Vec::new(); 52];
        for (h, c) in cards.iter().enumerate() {
            holding[c[0] as usize].push(h as u32);
            holding[c[1] as usize].push(h as u32);
        }
        Hands { combo, cards, holding }
    }

    fn len(&self) -> usize {
        self.combo.len()
    }

    /// For each hand, the opponent weight on hands that share no card with it.
    fn compatible(&self, opponent: &[f32]) -> Vec<f32> {
        let total: f64 = opponent.iter().map(|&w| w as f64).sum();
        let mut per_card = [0f64; 52];
        for (p, hands) in per_card.iter_mut().zip(&self.holding) {
            *p = hands.iter().map(|&h| opponent[h as usize] as f64).sum();
        }
        self.cards
            .iter()
            .zip(opponent)
            .map(|(c, &o)| (total - per_card[c[0] as usize] - per_card[c[1] as usize]) as f32 + o)
            .collect()
    }
}

/// One sampled turn and river: which hands miss both cards, each hand's turn and river bucket,
/// and the showdown order on the full board (the same structure as `turn::River`).
struct Runout {
    /// 1 where a hand misses both cards, 0 where it holds one.
    mask: Vec<f32>,
    turn_bucket: Vec<u16>,
    river_bucket: Vec<u16>,
    order: Vec<u32>,
    by_card: Vec<u16>,
    card_start: [u16; 53],
    bounds: Vec<Bounds>,
}

#[derive(Clone, Copy)]
struct Bounds {
    start: u16,
    end: u16,
    first: [u16; 2],
    last: [u16; 2],
}

impl Runout {
    fn new(game: &Holdem, hands: &Hands, board: &[Card; 3], turn: Card, river: Card) -> Runout {
        let n = hands.len();
        let four = [board[0], board[1], board[2], turn];
        let five = [board[0], board[1], board[2], turn, river];
        let valid: Vec<bool> = hands.cards.iter().map(|h| !h.contains(&turn) && !h.contains(&river)).collect();
        let mask = valid.iter().map(|&ok| if ok { 1.0 } else { 0.0 }).collect();
        let by_combo_turn = game.bucketer().range_buckets(&four);
        let by_combo_river = game.bucketer().range_buckets(&five);
        let turn_bucket = hands.combo.iter().map(|&c| by_combo_turn[c]).collect();
        let river_bucket = hands.combo.iter().map(|&c| by_combo_river[c]).collect();
        let scores: Vec<u32> = hands
            .cards
            .iter()
            .zip(&valid)
            .map(|(h, &ok)| if ok { score(&[h[0], h[1], five[0], five[1], five[2], five[3], five[4]]) } else { 0 })
            .collect();
        let mut order: Vec<u32> = (0..n as u32).filter(|i| valid[*i as usize]).collect();
        order.sort_by_key(|i| scores[*i as usize]);
        let m = order.len();
        let card_of = |k: usize| hands.cards[order[k] as usize];
        let mut lists: Vec<Vec<u16>> = vec![Vec::new(); 52];
        for k in 0..m {
            for c in card_of(k) {
                lists[c as usize].push(k as u16);
            }
        }
        let mut card_start = [0u16; 53];
        let mut by_card = Vec::with_capacity(2 * m);
        for c in 0..52 {
            card_start[c] = by_card.len() as u16;
            by_card.extend(&lists[c]);
        }
        card_start[52] = by_card.len() as u16;
        let before = |c: Card, k: usize| -> u16 {
            let list = &lists[c as usize];
            card_start[c as usize] + c as u16 + list.partition_point(|&x| (x as usize) < k) as u16
        };
        let mut bounds = Vec::with_capacity(m);
        let mut start = 0;
        while start < m {
            let mut end = start;
            while end < m && scores[order[end] as usize] == scores[order[start] as usize] {
                end += 1;
            }
            for k in start..end {
                let [a, b] = card_of(k);
                bounds.push(Bounds {
                    start: start as u16,
                    end: end as u16,
                    first: [before(a, start), before(b, start)],
                    last: [before(a, end), before(b, end)],
                });
            }
            start = end;
        }
        Runout { mask, turn_bucket, river_bucket, order, by_card, card_start, bounds }
    }

    /// For each hand that misses the run-out, (opponent weight it beats) − (weight that beats
    /// it), card removal included. `opponent` must be zero on hands that hold a run-out card.
    fn showdown(&self, cards: &[[Card; 2]], opponent: &[f32]) -> Vec<f32> {
        let m = self.order.len();
        let weights: Vec<f32> = self.order.iter().map(|&i| opponent[i as usize]).collect();
        let mut below = vec![0f64; m + 1];
        for k in 0..m {
            below[k + 1] = below[k] + weights[k] as f64;
        }
        let mut card_below = vec![0f64; self.by_card.len() + 52];
        for c in 0..52 {
            let (from, to) = (self.card_start[c] as usize, self.card_start[c + 1] as usize);
            let mut sum = 0f64;
            card_below[from + c] = 0.0;
            for (t, &k) in self.by_card[from..to].iter().enumerate() {
                sum += weights[k as usize] as f64;
                card_below[from + c + t + 1] = sum;
            }
        }
        let total = below[m];
        let mut out = vec![0f32; cards.len()];
        for (b, &i) in self.bounds.iter().zip(&self.order) {
            let weaker =
                below[b.start as usize] - card_below[b.first[0] as usize] - card_below[b.first[1] as usize];
            let card_total =
                |slot: u16, c: usize| card_below[self.card_start[c + 1] as usize + c] - card_below[slot as usize];
            let [ca, cb] = cards[i as usize];
            let stronger = (total - below[b.end as usize])
                - card_total(b.last[0], ca as usize)
                - card_total(b.last[1], cb as usize);
            out[i as usize] = (weaker - stronger) as f32;
        }
        out
    }
}

// ---------------------------------------------------------------------------------------------
// Continuation trees: the blueprint's play from a leaf to the end of the hand

enum ContKind {
    Decision { player: usize, children: Vec<usize>, river: bool, table: usize },
    Fold { folder: usize, lost: f32 },
    Showdown { stake: f32 },
}

/// The rest of the hand after one leaf, on any run-out: its nodes (the root first) and, per
/// decision, the blueprint's strategy for every bucket under each continuation strategy:
/// `rows[table][c][bucket * actions + a]`.
struct Continuation {
    nodes: Vec<ContKind>,
    actions: Vec<usize>,
    rows: Vec<Vec<Vec<f32>>>,
}

/// The kind of action a biased continuation favours: 0 fold, 1 check or call, 2 bet or raise.
fn kind_of(action: crate::game::Action) -> usize {
    match action {
        FOLD => 0,
        CALL => 1,
        _ => 2,
    }
}

/// `probs` with continuation `c`'s bias: 0 none, 1 fold, 2 call, 3 raise.
fn biased(probs: &[f64], legal: &Actions, c: usize) -> Vec<f32> {
    if c == 0 {
        return probs.iter().map(|&p| p as f32).collect();
    }
    let favoured = c - 1;
    let weighted: Vec<f64> = probs
        .iter()
        .zip(legal.iter())
        .map(|(&p, &a)| if kind_of(a) == favoured { p * BIAS } else { p })
        .collect();
    let total: f64 = weighted.iter().sum();
    if total > 0.0 {
        weighted.iter().map(|w| (w / total) as f32).collect()
    } else {
        probs.iter().map(|&p| p as f32).collect()
    }
}

impl Continuation {
    fn build<P: Policy>(game: &Holdem, policy: &P, state: &HoldemState, continuations: usize) -> Continuation {
        let mut out = Continuation { nodes: Vec::new(), actions: Vec::new(), rows: Vec::new() };
        out.add(game, policy, state, continuations);
        out
    }

    fn add<P: Policy>(&mut self, game: &Holdem, policy: &P, state: &HoldemState, continuations: usize) -> usize {
        let bb = BIG_BLIND as f32;
        let at = self.nodes.len();
        match game.turn(state) {
            Turn::Terminal => {
                self.nodes.push(match state.folder() {
                    Some(folder) => ContKind::Fold { folder, lost: state.committed(folder) as f32 / bb },
                    None => ContKind::Showdown { stake: state.committed(0).min(state.committed(1)) as f32 / bb },
                });
                at
            }
            Turn::Chance => unreachable!("the cards are dealt"),
            Turn::Player(player) => {
                let legal = game.legal_actions(state);
                let street = state.street();
                assert!(street >= 2, "a continuation starts on the turn");
                let buckets = game.bucketer().sizes()[street];
                let table = self.actions.len();
                self.actions.push(legal.len());
                let mut rows = vec![Vec::with_capacity(buckets * legal.len()); continuations];
                for b in 0..buckets {
                    let probs = strategy_or_call(policy, game.info_key_with_bucket(state, b as u16), &legal);
                    for (c, row) in rows.iter_mut().enumerate() {
                        row.extend(biased(&probs, &legal, c));
                    }
                }
                self.rows.push(rows);
                self.nodes.push(ContKind::Decision { player, children: Vec::new(), river: street == 3, table });
                let children: Vec<usize> =
                    legal.iter().map(|a| self.add(game, policy, &game.apply(state, *a), continuations)).collect();
                if let ContKind::Decision { children: slot, .. } = &mut self.nodes[at] {
                    *slot = children;
                }
                at
            }
        }
    }

    /// Whether nobody acts after the leaf (the flop ended all-in).
    fn showdown_only(&self) -> bool {
        matches!(self.nodes[0], ContKind::Showdown { .. })
    }

    /// `me`'s value of each hand on run-out `runout`, when the bot plays the blueprint and its
    /// opponent continuation `c`, against the other player's weights `opponent` (zero on hands
    /// that hold a run-out card).
    #[allow(clippy::too_many_arguments)]
    fn walk(
        &self,
        at: usize,
        hands: &Hands,
        runout: &Runout,
        me: usize,
        bot: usize,
        c: usize,
        opponent: &[f32],
    ) -> Vec<f32> {
        let n = hands.len();
        if opponent.iter().all(|w| *w == 0.0) {
            return vec![0.0; n];
        }
        match &self.nodes[at] {
            ContKind::Fold { folder, lost } => {
                let sign = if *folder == me { -lost } else { *lost };
                hands.compatible(opponent).into_iter().map(|w| sign * w).collect()
            }
            ContKind::Showdown { stake } => {
                runout.showdown(&hands.cards, opponent).into_iter().map(|w| stake * w).collect()
            }
            ContKind::Decision { player, children, river, table } => {
                let actions = self.actions[*table];
                let row = &self.rows[*table][if *player == bot { 0 } else { c }];
                let buckets = if *river { &runout.river_bucket } else { &runout.turn_bucket };
                let mut value = vec![0f32; n];
                for (a, &child) in children.iter().enumerate() {
                    let p = |h: usize| row[buckets[h] as usize * actions + a];
                    if *player == me {
                        let v = self.walk(child, hands, runout, me, bot, c, opponent);
                        for (h, (x, y)) in value.iter_mut().zip(v).enumerate() {
                            *x += p(h) * y;
                        }
                    } else {
                        let reach: Vec<f32> = opponent.iter().enumerate().map(|(h, w)| w * p(h)).collect();
                        let v = self.walk(child, hands, runout, me, bot, c, &reach);
                        for (x, y) in value.iter_mut().zip(v) {
                            *x += y;
                        }
                    }
                }
                value
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The flop subgame

enum Kind {
    Decision { player: usize, actions: Actions, children: Vec<usize> },
    Fold { folder: usize, lost: f32 },
    /// The flop's betting is over; `leaf` indexes the subgame's leaves.
    Leaf { leaf: usize },
}

struct Node {
    kind: Kind,
    /// At a decision, its table.
    slot: usize,
}

/// A decision's regrets and strategy sums, per action, per hand (action-major), as in `turn`.
struct Table {
    regrets: Vec<f32>,
    sums: Vec<f32>,
}

impl Table {
    fn new(actions: usize, n: usize) -> Table {
        Table { regrets: vec![0.0; actions * n], sums: vec![0.0; actions * n] }
    }

    fn strategy(&self, actions: usize, n: usize) -> Vec<f32> {
        let mut total = vec![0f32; n];
        for a in 0..actions {
            for (t, r) in total.iter_mut().zip(&self.regrets[a * n..(a + 1) * n]) {
                *t += r.max(0.0);
            }
        }
        let uniform = 1.0 / actions as f32;
        let mut strategy = vec![0f32; actions * n];
        for a in 0..actions {
            let row = &self.regrets[a * n..(a + 1) * n];
            for ((s, r), t) in strategy[a * n..(a + 1) * n].iter_mut().zip(row).zip(&total) {
                *s = if *t > 0.0 { r.max(0.0) / t } else { uniform };
            }
        }
        strategy
    }

    fn average_all(&self, actions: usize, n: usize) -> Vec<f32> {
        let mut out = vec![0f32; actions * n];
        for h in 0..n {
            let total: f32 = (0..actions).map(|a| self.sums[a * n + h].max(0.0)).sum();
            for a in 0..actions {
                out[a * n + h] =
                    if total > 0.0 { self.sums[a * n + h].max(0.0) / total } else { 1.0 / actions as f32 };
            }
        }
        out
    }

    fn average(&self, actions: usize, n: usize, h: usize) -> Vec<f64> {
        let sums: Vec<f64> = (0..actions).map(|a| (self.sums[a * n + h] as f64).max(0.0)).collect();
        let total: f64 = sums.iter().sum();
        if total > 0.0 {
            sums.iter().map(|s| s / total).collect()
        } else {
            vec![1.0 / actions as f64; actions]
        }
    }

    fn discount(&mut self, positive: f32, negative: f32, average: f32) {
        for r in self.regrets.iter_mut() {
            *r *= if *r > 0.0 { positive } else { negative };
        }
        for x in self.sums.iter_mut() {
            *x *= average;
        }
    }
}

struct Subgame {
    nodes: Vec<Node>,
    index: HashMap<InfoKey, usize>,
    /// Actions of each flop decision's table.
    tables: Vec<usize>,
    leaves: Vec<Continuation>,
}

fn node_key(game: &Holdem, state: &HoldemState) -> InfoKey {
    game.info_key_with_bucket(state, 0)
}

impl Subgame {
    fn build<P: Policy>(&mut self, game: &Holdem, policy: &P, state: &HoldemState, continuations: usize) -> usize {
        let bb = BIG_BLIND as f32;
        let at = self.nodes.len();
        let terminal = matches!(game.turn(state), Turn::Terminal);
        if state.street() >= 2 || (terminal && state.folder().is_none()) {
            self.nodes.push(Node { kind: Kind::Leaf { leaf: self.leaves.len() }, slot: 0 });
            self.leaves.push(Continuation::build(game, policy, state, continuations));
            return at;
        }
        match game.turn(state) {
            Turn::Terminal => {
                let folder = state.folder().expect("a showdown is a leaf");
                self.nodes.push(Node { kind: Kind::Fold { folder, lost: state.committed(folder) as f32 / bb }, slot: 0 });
                at
            }
            Turn::Chance => unreachable!("the cards are dealt"),
            Turn::Player(player) => {
                let actions = game.legal_actions(state);
                self.tables.push(actions.len());
                self.nodes.push(Node {
                    kind: Kind::Decision { player, actions, children: Vec::new() },
                    slot: self.tables.len() - 1,
                });
                self.index.insert(node_key(game, state), at);
                let children: Vec<usize> =
                    actions.iter().map(|a| self.build(game, policy, &game.apply(state, *a), continuations)).collect();
                if let Kind::Decision { children: slot, .. } = &mut self.nodes[at].kind {
                    *slot = children;
                }
                at
            }
        }
    }
}

/// A solved flop: for every flop decision, each hand's average strategy.
pub struct FlopSolution {
    index: HashMap<InfoKey, usize>,
    nodes: Vec<Node>,
    tables: Vec<Table>,
    table_actions: Vec<usize>,
    hand_of_combo: Vec<Option<usize>>,
    hands: usize,
    pub iterations: usize,
    pub decisions: usize,
    pub leaves: usize,
    pub runouts: usize,
}

impl FlopSolution {
    /// The average strategy of hand `combo` at flop decision `state`, in the order of the legal
    /// actions, or `None` if `state` is not a decision of this subgame or the hand was left out.
    pub fn probs(&self, game: &Holdem, state: &HoldemState, combo: usize) -> Option<Vec<f64>> {
        if state.street() != 1 {
            return None;
        }
        let node = &self.nodes[*self.index.get(&node_key(game, state))?];
        let hand = self.hand_of_combo[combo]?;
        let Kind::Decision { actions, .. } = &node.kind else { return None };
        Some(self.tables[node.slot].average(actions.len(), self.hands, hand))
    }
}

/// Everything a solve shares between iterations.
struct Solver<'a> {
    sub: &'a Subgame,
    hands: &'a Hands,
    runouts: &'a [Runout],
    bot: usize,
    continuations: usize,
    threads: usize,
}

/// The updating player's value at a leaf, per continuation (one entry when it is the bot, or
/// when nobody acts after the leaf).
struct LeafWork {
    values: Vec<Vec<f32>>,
}

impl Solver<'_> {
    /// The weights of `other` (the player not updating) reaching each leaf, under the current
    /// flop strategies.
    fn reach_leaves(&self, tables: &[Table], at: usize, other: usize, weights: &[f32], out: &mut Vec<Option<Vec<f32>>>) {
        let n = self.hands.len();
        match &self.sub.nodes[at].kind {
            Kind::Fold { .. } => {}
            Kind::Leaf { leaf } => out[*leaf] = Some(weights.to_vec()),
            Kind::Decision { player, children, .. } => {
                if *player == other {
                    let strategy = tables[self.sub.nodes[at].slot].strategy(children.len(), n);
                    for (a, &child) in children.iter().enumerate() {
                        let w: Vec<f32> = weights.iter().zip(&strategy[a * n..(a + 1) * n]).map(|(x, p)| x * p).collect();
                        self.reach_leaves(tables, child, other, &w, out);
                    }
                } else {
                    for &child in children {
                        self.reach_leaves(tables, child, other, weights, out);
                    }
                }
            }
        }
    }

    /// The updating player's values at every leaf, over the run-outs `batch`, on several threads.
    /// `choice[leaf]` is the opponent's current continuation strategy there (k × n).
    fn leaf_values(&self, traverser: usize, reach: &[Option<Vec<f32>>], choice: &[Vec<f32>], batch: &[usize]) -> Vec<Option<LeafWork>> {
        let n = self.hands.len();
        let k = self.continuations;
        let leaves = self.sub.leaves.len();
        let jobs: Vec<(usize, usize)> =
            (0..leaves).filter(|l| reach[*l].is_some()).flat_map(|l| batch.iter().map(move |&r| (l, r))).collect();
        let results: Vec<Mutex<Option<Vec<Vec<f32>>>>> = jobs.iter().map(|_| Mutex::new(None)).collect();
        let next = AtomicUsize::new(0);
        let scale = RUNOUTS_ALL / RUNOUTS_PER_PAIR / batch.len() as f32;
        let work = || loop {
            let j = next.fetch_add(1, Ordering::Relaxed);
            if j >= jobs.len() {
                break;
            }
            let (l, r) = jobs[j];
            let cont = &self.sub.leaves[l];
            let runout = &self.runouts[r];
            let other: Vec<f32> = reach[l].as_ref().unwrap().iter().zip(&runout.mask).map(|(w, m)| w * m).collect();
            let finish = |v: Vec<f32>| -> Vec<f32> { v.iter().zip(&runout.mask).map(|(x, m)| x * m * scale).collect() };
            let out = if cont.showdown_only() {
                vec![finish(cont.walk(0, self.hands, runout, traverser, self.bot, 0, &other))]
            } else if traverser == self.bot {
                let mut total = vec![0f32; n];
                for c in 0..k {
                    let w: Vec<f32> = other.iter().zip(&choice[l][c * n..(c + 1) * n]).map(|(x, p)| x * p).collect();
                    let v = cont.walk(0, self.hands, runout, traverser, self.bot, c, &w);
                    total.iter_mut().zip(v).for_each(|(t, x)| *t += x);
                }
                vec![finish(total)]
            } else {
                (0..k).map(|c| finish(cont.walk(0, self.hands, runout, traverser, self.bot, c, &other))).collect()
            };
            *results[j].lock().unwrap() = Some(out);
        };
        thread::scope(|scope| {
            for _ in 1..self.threads {
                scope.spawn(work);
            }
            work();
        });
        // Add the run-outs up in a fixed order, whatever the threads did.
        let mut out: Vec<Option<LeafWork>> = (0..leaves).map(|_| None).collect();
        for ((l, _), result) in jobs.iter().zip(results) {
            let v = result.into_inner().unwrap().unwrap();
            let entry = out[*l].get_or_insert_with(|| LeafWork { values: vec![vec![0f32; n]; v.len()] });
            for (acc, x) in entry.values.iter_mut().zip(v) {
                acc.iter_mut().zip(x).for_each(|(a, b)| *a += b);
            }
        }
        out
    }

    /// The CFR update for `traverser`, from the root, with the leaf values worked out.
    #[allow(clippy::too_many_arguments)]
    fn update(
        &self,
        tables: &mut [Table],
        choices: &mut [Table],
        choice_now: &[Vec<f32>],
        work: &[Option<LeafWork>],
        at: usize,
        traverser: usize,
        own: &[f32],
        opponent: &[f32],
    ) -> Vec<f32> {
        let n = self.hands.len();
        match &self.sub.nodes[at].kind {
            Kind::Fold { folder, lost } => {
                let sign = if *folder == traverser { -lost } else { *lost };
                self.hands.compatible(opponent).into_iter().map(|w| sign * w).collect()
            }
            Kind::Leaf { leaf } => {
                let Some(w) = &work[*leaf] else { return vec![0.0; n] };
                if w.values.len() == 1 {
                    return w.values[0].clone();
                }
                // The opponent chooses its continuation: one more decision.
                let k = w.values.len();
                let strategy = &choice_now[*leaf];
                let mut value = vec![0f32; n];
                for c in 0..k {
                    for h in 0..n {
                        value[h] += strategy[c * n + h] * w.values[c][h];
                    }
                }
                let table = &mut choices[*leaf];
                for c in 0..k {
                    for h in 0..n {
                        table.regrets[c * n + h] += w.values[c][h] - value[h];
                        table.sums[c * n + h] += own[h] * strategy[c * n + h];
                    }
                }
                value
            }
            Kind::Decision { player, children, .. } => {
                let slot = self.sub.nodes[at].slot;
                let actions = children.len();
                let strategy = tables[slot].strategy(actions, n);
                let mut value = vec![0f32; n];
                if *player == traverser {
                    let mut values = Vec::with_capacity(actions);
                    for (a, &c) in children.iter().enumerate() {
                        let s = &strategy[a * n..(a + 1) * n];
                        let reach: Vec<f32> = own.iter().zip(s).map(|(o, p)| o * p).collect();
                        let v = self.update(tables, choices, choice_now, work, c, traverser, &reach, opponent);
                        for ((x, y), p) in value.iter_mut().zip(&v).zip(s) {
                            *x += p * y;
                        }
                        values.push(v);
                    }
                    let table = &mut tables[slot];
                    for (a, v) in values.iter().enumerate() {
                        let s = &strategy[a * n..(a + 1) * n];
                        for ((r, y), x) in table.regrets[a * n..(a + 1) * n].iter_mut().zip(v).zip(&value) {
                            *r += y - x;
                        }
                        for ((x, o), p) in table.sums[a * n..(a + 1) * n].iter_mut().zip(own).zip(s) {
                            *x += o * p;
                        }
                    }
                } else {
                    for (a, &c) in children.iter().enumerate() {
                        let s = &strategy[a * n..(a + 1) * n];
                        let reach: Vec<f32> = opponent.iter().zip(s).map(|(o, p)| o * p).collect();
                        let v = self.update(tables, choices, choice_now, work, c, traverser, own, &reach);
                        value.iter_mut().zip(v).for_each(|(x, y)| *x += y);
                    }
                }
                value
            }
        }
    }
}

/// Solves the flop subgame that starts at `root` (a state on the flop, before anyone acts), with
/// the bot in seat `bot`. `board` holds the three flop cards; `ranges[p][combo]` is how likely
/// player `p` is to hold each pair of hole cards, up to a constant. `policy` is the blueprint the
/// leaves continue with.
pub fn solve<P: Policy>(
    game: &Holdem,
    policy: &P,
    root: &HoldemState,
    board: &[Card; 3],
    ranges: [&[f64]; 2],
    bot: usize,
    options: &FlopOptions,
) -> FlopSolution {
    assert_eq!(root.street(), 1, "flop search starts on the flop");
    let k = options.continuations.clamp(1, 4);
    let clock = std::time::Instant::now();
    let timing = std::env::var("FLOP_TIMING").is_ok();
    let floor: [f64; 2] = std::array::from_fn(|p| HAND_FLOOR * ranges[p].iter().copied().fold(0.0, f64::max));
    let hands = Hands::new(board, |c| ranges[0][c] > floor[0] || ranges[1][c] > floor[1]);
    let n = hands.len();
    let mut sub = Subgame { nodes: Vec::new(), index: HashMap::new(), tables: Vec::new(), leaves: Vec::new() };
    sub.build(game, policy, root, k);
    let built = clock.elapsed().as_secs_f64();
    let runouts = sample_runouts(game, &hands, board, options.rivers_per_turn.max(1), options.seed);
    let sampled = clock.elapsed().as_secs_f64();
    let mut hand_of_combo = vec![None; 1326];
    for (h, c) in hands.combo.iter().enumerate() {
        hand_of_combo[*c] = Some(h);
    }
    let reach: [Vec<f32>; 2] = std::array::from_fn(|p| hands.combo.iter().map(|c| ranges[p][*c] as f32).collect());
    let mut tables: Vec<Table> = sub.tables.iter().map(|&a| Table::new(a, n)).collect();
    let mut choices: Vec<Table> = sub.leaves.iter().map(|_| Table::new(k, n)).collect();
    let solver = Solver { sub: &sub, hands: &hands, runouts: &runouts, bot, continuations: k, threads: options.threads.max(1) };
    // The run-outs in a shuffled order, walked in turn.
    let mut rng = Rng::stream(options.seed, 0xF10F);
    let mut order: Vec<usize> = (0..runouts.len()).collect();
    for i in (1..order.len()).rev() {
        order.swap(i, (rng.next_u64() % (i as u64 + 1)) as usize);
    }
    let batch = options.batch.clamp(1, runouts.len());
    let mut next = 0;
    for t in 1..=options.iterations {
        let picked: Vec<usize> = (0..batch).map(|i| order[(next + i) % order.len()]).collect();
        next = (next + batch) % order.len();
        for traverser in 0..2 {
            let other = 1 - traverser;
            let mut at_leaves = vec![None; sub.leaves.len()];
            solver.reach_leaves(&tables, 0, other, &reach[other], &mut at_leaves);
            let choice_now: Vec<Vec<f32>> = choices.iter().map(|c| c.strategy(k, n)).collect();
            let work = solver.leaf_values(traverser, &at_leaves, &choice_now, &picked);
            solver.update(&mut tables, &mut choices, &choice_now, &work, 0, traverser, &reach[traverser], &reach[other]);
        }
        let t = t as f64;
        let weight = |power: f64| (t.powf(power) / (t.powf(power) + 1.0)) as f32;
        let (positive, negative) = (weight(1.5), weight(0.0));
        let average = (t / (t + 1.0)).powf(2.0) as f32;
        tables.iter_mut().chain(choices.iter_mut()).for_each(|table| table.discount(positive, negative, average));
    }
    if timing {
        let cont_nodes: usize = sub.leaves.iter().map(|l| l.nodes.len()).sum();
        let cont_tables: usize = sub.leaves.iter().map(|l| l.actions.len()).sum();
        eprintln!(
            "flop solve: {n} hands, {} decisions, {} leaves ({cont_nodes} continuation nodes, {cont_tables} decisions), {} run-outs; build {built:.2}s, run-outs {:.2}s, CFR {:.2}s",
            tables.len(), sub.leaves.len(), runouts.len(), sampled - built, clock.elapsed().as_secs_f64() - sampled
        );
    }
    FlopSolution {
        decisions: tables.len(),
        leaves: sub.leaves.len(),
        runouts: runouts.len(),
        index: sub.index,
        nodes: sub.nodes,
        table_actions: sub.tables,
        tables,
        hand_of_combo,
        hands: n,
        iterations: options.iterations,
    }
}

/// Every turn card, each with `rivers` river cards drawn at random.
fn sample_runouts(game: &Holdem, hands: &Hands, board: &[Card; 3], rivers: usize, seed: u64) -> Vec<Runout> {
    let used = board.iter().fold(0u64, |m, c| m | 1 << c);
    let mut rng = Rng::stream(seed, 0x5A3E);
    let mut pairs = Vec::new();
    for turn in (0..52u8).filter(|c| used & (1 << c) == 0) {
        let mut left: Vec<Card> = (0..52u8).filter(|c| used & (1 << c) == 0 && *c != turn).collect();
        for i in 0..rivers.min(left.len()) {
            let j = i + (rng.next_u64() % (left.len() - i) as u64) as usize;
            left.swap(i, j);
            pairs.push((turn, left[i]));
        }
    }
    pairs.into_iter().map(|(t, r)| Runout::new(game, hands, board, t, r)).collect()
}

impl FlopSolution {
    /// The average strategy at every flop decision, for every hand (action-major per table).
    fn averages(&self) -> Vec<Vec<f32>> {
        self.tables.iter().zip(&self.table_actions).map(|(t, &a)| t.average_all(a, self.hands)).collect()
    }
}

/// How much the average strategy could be beaten inside the depth-limited subgame, in big blinds
/// per unit of joint range weight: each player's best response on the flop, the opponent also
/// choosing its best continuation at each leaf, over every sampled run-out. For tests and tuning.
pub fn exploitability<P: Policy>(
    solution: &FlopSolution,
    game: &Holdem,
    policy: &P,
    root: &HoldemState,
    board: &[Card; 3],
    ranges: [&[f64]; 2],
    bot: usize,
    options: &FlopOptions,
) -> f64 {
    let k = options.continuations.clamp(1, 4);
    let hands = Hands::new(board, |c| solution.hand_of_combo[c].is_some());
    let mut sub = Subgame { nodes: Vec::new(), index: HashMap::new(), tables: Vec::new(), leaves: Vec::new() };
    sub.build(game, policy, root, k);
    let runouts = sample_runouts(game, &hands, board, options.rivers_per_turn.max(1), options.seed);
    let averages = solution.averages();
    let r = |p: usize| -> Vec<f32> { hands.combo.iter().map(|c| ranges[p][*c] as f32).collect() };
    let reach = [r(0), r(1)];
    let n = hands.len();
    let scale = RUNOUTS_ALL / RUNOUTS_PER_PAIR / runouts.len() as f32;
    // The bot plays the blueprint at the leaves; the opponent's continuation is a best response
    // when it responds, and the bot faces a uniform mixture when the bot responds.
    let leaf_value = |leaf: usize, me: usize, opponent: &[f32]| -> Vec<f32> {
        let cont = &sub.leaves[leaf];
        let mut total = vec![0f32; n];
        for runout in &runouts {
            let other: Vec<f32> = opponent.iter().zip(&runout.mask).map(|(w, m)| w * m).collect();
            let v = if cont.showdown_only() {
                cont.walk(0, &hands, runout, me, bot, 0, &other)
            } else if me == bot {
                let mut sum = vec![0f32; n];
                for c in 0..k {
                    let w: Vec<f32> = other.iter().map(|x| x / k as f32).collect();
                    let v = cont.walk(0, &hands, runout, me, bot, c, &w);
                    sum.iter_mut().zip(v).for_each(|(s, x)| *s += x);
                }
                sum
            } else {
                vec![0f32; n]
            };
            total.iter_mut().zip(v).zip(&runout.mask).for_each(|((t, x), m)| *t += x * m * scale);
        }
        if me != bot && !cont.showdown_only() {
            let mut best = vec![f32::NEG_INFINITY; n];
            for c in 0..k {
                let mut v = vec![0f32; n];
                for runout in &runouts {
                    let other: Vec<f32> = opponent.iter().zip(&runout.mask).map(|(w, m)| w * m).collect();
                    let x = cont.walk(0, &hands, runout, me, bot, c, &other);
                    v.iter_mut().zip(x).zip(&runout.mask).for_each(|((t, x), m)| *t += x * m * scale);
                }
                best.iter_mut().zip(v).for_each(|(b, x)| *b = b.max(x));
            }
            return best;
        }
        total
    };
    fn br(
        sub: &Subgame,
        averages: &[Vec<f32>],
        hands: &Hands,
        at: usize,
        me: usize,
        opponent: &[f32],
        leaf_value: &dyn Fn(usize, usize, &[f32]) -> Vec<f32>,
    ) -> Vec<f32> {
        let n = hands.len();
        match &sub.nodes[at].kind {
            Kind::Fold { folder, lost } => {
                let sign = if *folder == me { -lost } else { *lost };
                hands.compatible(opponent).into_iter().map(|w| sign * w).collect()
            }
            Kind::Leaf { leaf } => leaf_value(*leaf, me, opponent),
            Kind::Decision { player, children, .. } => {
                if *player == me {
                    let mut best = vec![f32::NEG_INFINITY; n];
                    for &c in children {
                        let v = br(sub, averages, hands, c, me, opponent, leaf_value);
                        best.iter_mut().zip(v).for_each(|(b, x)| *b = b.max(x));
                    }
                    best
                } else {
                    let s = &averages[sub.nodes[at].slot];
                    let mut value = vec![0f32; n];
                    for (a, &c) in children.iter().enumerate() {
                        let w: Vec<f32> = opponent.iter().zip(&s[a * n..(a + 1) * n]).map(|(o, p)| o * p).collect();
                        let v = br(sub, averages, hands, c, me, &w, leaf_value);
                        value.iter_mut().zip(v).for_each(|(x, y)| *x += y);
                    }
                    value
                }
            }
        }
    }
    let mut total = 0.0;
    for me in 0..2 {
        let best = br(&sub, &averages, &hands, 0, me, &reach[1 - me], &leaf_value);
        total += best.iter().zip(&reach[me]).map(|(v, w)| *v as f64 * *w as f64).sum::<f64>();
    }
    let compatible = hands.compatible(&reach[1]);
    let mass: f64 = compatible.iter().zip(&reach[0]).map(|(c, w)| *c as f64 * *w as f64).sum();
    if mass > 0.0 {
        total / (2.0 * mass)
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::holdem::abstraction::CategoryBuckets;
    use crate::holdem::eval::parse;
    use std::sync::Arc;

    /// A blueprint that never learned anything: every action equally often.
    struct Uniform;

    impl Policy for Uniform {
        fn probs(&self, _key: InfoKey, actions: usize) -> Vec<f64> {
            vec![1.0 / actions as f64; actions]
        }
    }

    fn flop_root(game: &Holdem, board: &[Card; 3]) -> HoldemState {
        let mut s = game.deal([[48, 49], [50, 51]], &[board[0], board[1], board[2], 0, 1]);
        while s.street() < 1 {
            s = game.apply(&s, CALL);
        }
        s
    }

    fn uniform(board: &[Card; 3]) -> Vec<f64> {
        let used = board.iter().fold(0u64, |m, c| m | 1 << c);
        all_combos().into_iter().map(|h| if used & (1 << h[0] | 1 << h[1]) == 0 { 1.0 } else { 0.0 }).collect()
    }

    fn board(text: &str) -> [Card; 3] {
        let c = parse(text);
        [c[0], c[1], c[2]]
    }

    #[test]
    fn showdown_values_match_a_pair_by_pair_count() {
        let game = Holdem::new(Arc::new(CategoryBuckets));
        let b = board("Qs Jd 7c");
        let hands = Hands::new(&b, |i| i % 3 != 0);
        let (turn, river) = (parse("7h")[0], parse("2c")[0]);
        let runout = Runout::new(&game, &hands, &b, turn, river);
        let n = hands.len();
        let weights: Vec<f32> = (0..n).map(|i| ((i * 37) % 11) as f32 / 10.0 * runout.mask[i]).collect();
        let five = [b[0], b[1], b[2], turn, river];
        let s = |h: [Card; 2]| score(&[h[0], h[1], five[0], five[1], five[2], five[3], five[4]]);
        let got = runout.showdown(&hands.cards, &weights);
        for i in (0..n).step_by(17) {
            if runout.mask[i] == 0.0 {
                continue;
            }
            let mut want = 0f64;
            for j in 0..n {
                if hands.cards[i].iter().any(|x| hands.cards[j].contains(x)) {
                    continue;
                }
                want += match s(hands.cards[i]).cmp(&s(hands.cards[j])) {
                    std::cmp::Ordering::Greater => weights[j] as f64,
                    std::cmp::Ordering::Less => -(weights[j] as f64),
                    std::cmp::Ordering::Equal => 0.0,
                };
            }
            assert!((got[i] as f64 - want).abs() < 1e-3, "hand {i}: {} against {want}", got[i]);
        }
    }

    /// A continuation walk equals the pair-by-pair expectation over the blueprint's play.
    #[test]
    fn continuation_values_match_a_pair_by_pair_walk() {
        let game = Holdem::new(Arc::new(CategoryBuckets));
        let b = board("Kh 9d 5c");
        let mut state = flop_root(&game, &b);
        state = game.apply(&state, CALL);
        state = game.apply(&state, CALL); // checked through: the turn, nobody has acted
        let hands = Hands::new(&b, |i| i % 5 == 0);
        let runout = Runout::new(&game, &hands, &b, parse("2s")[0], parse("Jc")[0]);
        let cont = Continuation::build(&game, &Uniform, &state, 4);
        let n = hands.len();
        let opponent: Vec<f32> = (0..n).map(|i| (1 + i % 4) as f32 * runout.mask[i]).collect();
        let (me, bot, c) = (0, 1, 3);
        let got = cont.walk(0, &hands, &runout, me, bot, c, &opponent);
        // Pair by pair: the value of hand i against hand j, walking the tree with scalars.
        fn pair(cont: &Continuation, at: usize, runout: &Runout, i: usize, j: usize, me: usize, bot: usize, c: usize, sign: f32) -> f32 {
            match &cont.nodes[at] {
                ContKind::Fold { folder, lost } => if *folder == me { -lost } else { *lost },
                ContKind::Showdown { stake } => stake * sign,
                ContKind::Decision { player, children, river, table } => {
                    let actions = cont.actions[*table];
                    let row = &cont.rows[*table][if *player == bot { 0 } else { c }];
                    let buckets = if *river { &runout.river_bucket } else { &runout.turn_bucket };
                    let h = if *player == me { i } else { j };
                    children
                        .iter()
                        .enumerate()
                        .map(|(a, &ch)| row[buckets[h] as usize * actions + a] * pair(cont, ch, runout, i, j, me, bot, c, sign))
                        .sum()
                }
            }
        }
        let five = [b[0], b[1], b[2], parse("2s")[0], parse("Jc")[0]];
        let s = |h: [Card; 2]| score(&[h[0], h[1], five[0], five[1], five[2], five[3], five[4]]);
        for i in 0..n {
            if runout.mask[i] == 0.0 {
                continue;
            }
            let mut want = 0f32;
            for j in 0..n {
                if opponent[j] == 0.0 || hands.cards[i].iter().any(|x| hands.cards[j].contains(x)) {
                    continue;
                }
                let sign = match s(hands.cards[i]).cmp(&s(hands.cards[j])) {
                    std::cmp::Ordering::Greater => 1.0,
                    std::cmp::Ordering::Less => -1.0,
                    std::cmp::Ordering::Equal => 0.0,
                };
                want += opponent[j] * pair(&cont, 0, &runout, i, j, me, bot, c, sign);
            }
            assert!((got[i] - want).abs() < 1e-2 * (1.0 + want.abs()), "hand {i}: {} against {want}", got[i]);
        }
    }

    #[test]
    fn solving_longer_leaves_less_to_exploit() {
        let game = Holdem::new(Arc::new(CategoryBuckets));
        let b = board("Kh 9d 5c");
        let root = flop_root(&game, &b);
        let range = uniform(&b);
        let options = |iterations| FlopOptions { iterations, continuations: 2, rivers_per_turn: 1, batch: 49, threads: 4, seed: 3 };
        let short = solve(&game, &Uniform, &root, &b, [&range, &range], 1, &options(4));
        let long = solve(&game, &Uniform, &root, &b, [&range, &range], 1, &options(60));
        let e = |s: &FlopSolution, o: &FlopOptions| exploitability(s, &game, &Uniform, &root, &b, [&range, &range], 1, o);
        let (a, z) = (e(&short, &options(4)), e(&long, &options(60)));
        assert!(z < a / 2.0, "4 iterations {a}, 60 iterations {z}");
    }

    #[test]
    fn threads_do_not_change_the_solution() {
        let game = Holdem::new(Arc::new(CategoryBuckets));
        let b = board("Ah Td 6c");
        let root = flop_root(&game, &b);
        let mut range = uniform(&b);
        range.iter_mut().enumerate().for_each(|(i, w)| *w *= 1.0 + (i % 7) as f64);
        let options = |threads| FlopOptions { iterations: 5, continuations: 4, rivers_per_turn: 1, batch: 3, threads, seed: 1 };
        let one = solve(&game, &Uniform, &root, &b, [&range, &range], 0, &options(1));
        let many = solve(&game, &Uniform, &root, &b, [&range, &range], 0, &options(5));
        for c in (0..1326).filter(|c| one.hand_of_combo[*c].is_some()) {
            assert_eq!(one.probs(&game, &root, c), many.probs(&game, &root, c));
        }
    }
}
