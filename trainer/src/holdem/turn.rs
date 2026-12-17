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
//! tree, and each river card its own regrets and strategy sums for the river part of it
//! (`RiverStore`). Once the river is dealt the 48 cards are independent, so a solve can walk
//! them on several threads; their values are added up in card order, so the result is the same
//! whatever the number of threads.
//!
//! The turn keeps all the blueprint's bet sizes. On the river the subgame allows only a
//! pot-sized bet or raise and all-in (`river_actions`): here the river only has to value the
//! turn's actions. When the river comes, it is re-solved again with every size (`resolve`), from
//! the ranges this solution implies.
//!
//! Like `resolve`, this is unsafe re-solving: it trusts the ranges it is given.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::thread;

use super::abstraction::all_combos;
use super::eval::{score, Card};
use super::game::{Holdem, HoldemState, ALL_IN, BIG_BLIND, CALL, FOLD, RAISE};
use super::net::ValueNet;
use super::play::strategy_or_call;
use crate::game::{Actions, Game, InfoKey, Turn};
use crate::rng::Rng;
use crate::solver::Policy;

/// Hands are left out of a subgame when both players hold them with less than this share of
/// their likeliest hand's weight.
const HAND_FLOOR: f64 = 1e-3;

/// River cards: the 48 not on a four-card board.
const RIVERS: usize = 48;
/// River cards a pair of hands that share no card can meet: 48 less their four cards.
const RIVERS_PER_PAIR: f32 = 44.0;

enum Kind {
    Decision {
        player: usize,
        actions: Actions,
        children: Vec<usize>,
    },
    /// `folder` loses `lost` big blinds.
    Fold {
        folder: usize,
        lost: f32,
    },
    /// A showdown for `stake` big blinds each (always on the river).
    Showdown {
        stake: f32,
    },
    /// The turn's betting is over: deal the river. The child is on the river.
    Deal {
        child: usize,
    },
    /// The turn's betting is over, no one is all-in, and a value network (`net`) values the rest
    /// of the hand for a pot of `pot` big blinds.
    Leaf {
        pot: f32,
    },
}

struct Node {
    kind: Kind,
    /// At a decision, which table is its own: among the turn's tables, or (on the river) among
    /// each river card's. At a `Deal`, which of the subgame's deals it is.
    slot: usize,
}

/// A decision's regrets and strategy sums, per action, per hand (action-major). Single
/// precision: a solve is limited by how fast memory can be read.
struct Table {
    regrets: Vec<f32>,
    sums: Vec<f32>,
}

impl Table {
    fn new(actions: usize, n: usize) -> Table {
        Table { regrets: vec![0.0; actions * n], sums: vec![0.0; actions * n] }
    }

    fn empty() -> Table {
        Table { regrets: Vec::new(), sums: Vec::new() }
    }

    /// Regret matching: the current strategy, per action, per hand.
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

    /// The average strategy of hand `h`.
    fn average(&self, actions: usize, n: usize, h: usize) -> Vec<f64> {
        let sums: Vec<f64> = (0..actions).map(|a| (self.sums[a * n + h] as f64).max(0.0)).collect();
        let total: f64 = sums.iter().sum();
        if total > 0.0 {
            sums.iter().map(|s| s / total).collect()
        } else {
            vec![1.0 / actions as f64; actions]
        }
    }

    /// Discounted CFR's weights after an iteration, as in `resolve`.
    fn discount(&mut self, positive: f32, negative: f32, average: f32) {
        for r in self.regrets.iter_mut() {
            *r *= if *r > 0.0 { positive } else { negative };
        }
        for x in self.sums.iter_mut() {
            *x *= average;
        }
    }
}

/// One river card's tables, one per river decision of the tree.
struct RiverStore {
    tables: Vec<Table>,
}

/// The hands of a turn subgame, and each river card's showdown order among them.
struct Hands {
    combo: Vec<usize>,
    cards: Vec<[Card; 2]>,
    /// For each card, the hands that hold it.
    holding: Vec<Vec<u32>>,
    rivers: Vec<River>,
}

struct River {
    card: Card,
    /// 1 where a hand misses this river card, 0 where it holds it.
    mask: Vec<f32>,
    /// Hands that miss this river card, from weakest to strongest on the full board.
    order: Vec<u32>,
    /// For each card, the positions in `order` of the hands that hold it, in order; card `c`'s
    /// list is `by_card[card_start[c]..card_start[c + 1]]`.
    by_card: Vec<u16>,
    card_start: [u16; 53],
    /// For the hand at each position: where its run of equally strong hands starts and ends in
    /// `order`, and for each of its two cards, how many of that card's hands come before the start
    /// and before the end (`Bounds`).
    bounds: Vec<Bounds>,
}

#[derive(Clone, Copy)]
struct Bounds {
    start: u16,
    end: u16,
    /// Indexes into a prefix-sum array laid out like `by_card` with one more slot per card.
    first: [u16; 2],
    last: [u16; 2],
}

impl River {
    fn new(card: Card, order: Vec<u32>, scores: &[u32], cards: &[[Card; 2]], mask: Vec<f32>) -> River {
        let m = order.len();
        let card_of = |k: usize| cards[order[k] as usize];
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
        // In the prefix sums, card c's slots start at card_start[c] + c (one extra slot each).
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
        River { card, mask, order, by_card, card_start, bounds }
    }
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
        let rivers = (0..52u8)
            .filter(|c| used & (1 << c) == 0)
            .map(|card| {
                let valid: Vec<bool> = cards.iter().map(|h| h[0] != card && h[1] != card).collect();
                let mask = valid.iter().map(|&ok| if ok { 1.0 } else { 0.0 }).collect();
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
                let mut order: Vec<u32> = (0..n as u32).filter(|i| valid[*i as usize]).collect();
                order.sort_by_key(|i| scores[*i as usize]);
                River::new(card, order, &scores, &cards, mask)
            })
            .collect::<Vec<_>>();
        assert_eq!(rivers.len(), RIVERS);
        let mut holding = vec![Vec::new(); 52];
        for (h, c) in cards.iter().enumerate() {
            holding[c[0] as usize].push(h as u32);
            holding[c[1] as usize].push(h as u32);
        }
        Hands { combo, cards, holding, rivers }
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

    /// The value at a fold, per unit lost, for the player who did not fold. On river card
    /// `river`, hands that hold it get nothing.
    fn fold_value(&self, river: Option<usize>, opponent: &[f32]) -> Vec<f32> {
        let mut out = self.compatible(opponent);
        if let Some(r) = river {
            for (o, m) in out.iter_mut().zip(&self.rivers[r].mask) {
                *o *= m;
            }
        }
        out
    }

    /// On river card `r`, for each hand that misses it, (opponent weight it beats) − (weight
    /// that beats it), card removal included. `opponent` is zero on hands holding the card.
    ///
    /// With hands sorted by strength, the weight below a hand's run of equal hands is a prefix
    /// sum, less the prefix sums of the hands that hold either of its cards (no other hand holds
    /// both); the weight above it likewise. Each card's prefix sums are independent of the
    /// others', so they are computed side by side.
    fn showdown(&self, r: usize, opponent: &[f32]) -> Vec<f32> {
        let river = &self.rivers[r];
        let m = river.order.len();
        let weights: Vec<f32> = river.order.iter().map(|&i| opponent[i as usize]).collect();
        let mut below = vec![0f64; m + 1];
        for k in 0..m {
            below[k + 1] = below[k] + weights[k] as f64;
        }
        let mut card_below = vec![0f64; river.by_card.len() + 52];
        for c in 0..52 {
            let (from, to) = (river.card_start[c] as usize, river.card_start[c + 1] as usize);
            let mut sum = 0f64;
            card_below[from + c] = 0.0;
            for (t, &k) in river.by_card[from..to].iter().enumerate() {
                sum += weights[k as usize] as f64;
                card_below[from + c + t + 1] = sum;
            }
        }
        let total = below[m];
        let mut out = vec![0f32; self.len()];
        for (b, &i) in river.bounds.iter().zip(&river.order) {
            let weaker =
                below[b.start as usize] - card_below[b.first[0] as usize] - card_below[b.first[1] as usize];
            let card_total = |slot: u16, c: usize| {
                card_below[river.card_start[c + 1] as usize + c] - card_below[slot as usize]
            };
            let [ca, cb] = self.cards[i as usize];
            let stronger = (total - below[b.end as usize])
                - card_total(b.last[0], ca as usize)
                - card_total(b.last[1], cb as usize);
            out[i as usize] = (weaker - stronger) as f32;
        }
        out
    }

    /// Turn weights on river card `r`, without the hands that hold it.
    fn on_river(&self, r: usize, weights: &[f32]) -> Vec<f32> {
        weights.iter().zip(&self.rivers[r].mask).map(|(w, m)| w * m).collect()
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
    turn: Vec<Table>,
    /// Kept for `exploitability`; strategy sums only.
    rivers: Vec<RiverStore>,
    hand_of_combo: Vec<Option<usize>>,
    hands: usize,
    pub iterations: usize,
    pub decisions: usize,
}

fn node_key(game: &Holdem, state: &HoldemState) -> InfoKey {
    game.info_key_with_bucket(state, 0)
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
        Some(self.turn[node.slot].average(actions.len(), self.hands, hand))
    }

    /// How much the average strategy could be beaten inside this subgame (see
    /// `RiverSolution::exploitability`), in big blinds per unit of joint range weight.
    pub fn exploitability(&self, ranges: [&[f64]; 2], board: &[Card; 4]) -> f64 {
        let hands = Hands::new(board, |c| self.hand_of_combo[c].is_some());
        let r = |p: usize| -> Vec<f32> { hands.combo.iter().map(|c| ranges[p][*c] as f32).collect() };
        let (r0, r1) = (r(0), r(1));
        let mut total = 0.0;
        for (me, mine, theirs) in [(0, &r0, &r1), (1, &r1, &r0)] {
            let best = self.evaluate(0, None, me, theirs, &hands, true);
            total += best.iter().zip(mine.iter()).map(|(v, w)| *v as f64 * *w as f64).sum::<f64>();
        }
        let compatible = hands.compatible(&r1);
        let mass: f64 = compatible.iter().zip(&r0).map(|(c, w)| *c as f64 * *w as f64).sum();
        if mass > 0.0 {
            total / (2.0 * mass)
        } else {
            0.0
        }
    }

    /// Each player's counterfactual value of each pair of hole cards (by `combo_index`) at the
    /// subgame's root when both play this solution's average strategy, in big blinds; 0 for hands
    /// left out. Not normalized: a hand's value is summed over the opponent's weights.
    pub fn values(&self, ranges: [&[f64]; 2], board: &[Card; 4]) -> [Vec<f32>; 2] {
        let hands = Hands::new(board, |c| self.hand_of_combo[c].is_some());
        let r = |p: usize| -> Vec<f32> { hands.combo.iter().map(|c| ranges[p][*c] as f32).collect() };
        let reach = [r(0), r(1)];
        std::array::from_fn(|me| {
            let v = self.evaluate(0, None, me, &reach[1 - me], &hands, false);
            let mut out = vec![0f32; 1326];
            for (h, c) in hands.combo.iter().enumerate() {
                out[*c] = v[h];
            }
            out
        })
    }

    /// `me`'s value of each hand at node `at` against the opponent's average strategy, playing
    /// the best response (`best`) or its own average strategy.
    fn evaluate(
        &self,
        at: usize,
        river: Option<usize>,
        me: usize,
        opponent: &[f32],
        hands: &Hands,
        best: bool,
    ) -> Vec<f32> {
        let node = &self.nodes[at];
        let n = hands.len();
        match &node.kind {
            Kind::Fold { folder, lost } => {
                let sign = if *folder == me { -lost } else { *lost };
                hands.fold_value(river, opponent).into_iter().map(|w| sign * w).collect()
            }
            Kind::Showdown { stake } => hands
                .showdown(river.expect("showdowns are on the river"), opponent)
                .into_iter()
                .map(|w| stake * w)
                .collect(),
            Kind::Deal { child } => {
                let mut out = vec![0f32; n];
                for r in 0..RIVERS {
                    let v = self.evaluate(*child, Some(r), me, &hands.on_river(r, opponent), hands, best);
                    out.iter_mut().zip(v).for_each(|(o, x)| *o += x);
                }
                out.iter_mut().for_each(|o| *o /= RIVERS_PER_PAIR);
                out
            }
            Kind::Leaf { .. } => panic!("a solution with a value network has no river to evaluate"),
            Kind::Decision { player, actions, children } => {
                let table = match river {
                    Some(r) => &self.rivers[r].tables[node.slot],
                    None => &self.turn[node.slot],
                };
                if *player == me && best {
                    let mut best = vec![f32::NEG_INFINITY; n];
                    for &child in children {
                        for (b, v) in
                            best.iter_mut().zip(self.evaluate(child, river, me, opponent, hands, true))
                        {
                            *b = b.max(v);
                        }
                    }
                    best
                } else if *player == me {
                    let averages: Vec<Vec<f64>> =
                        (0..n).map(|h| table.average(actions.len(), n, h)).collect();
                    let mut value = vec![0f32; n];
                    for (a, &child) in children.iter().enumerate() {
                        let v = self.evaluate(child, river, me, opponent, hands, false);
                        for ((x, y), p) in value.iter_mut().zip(v).zip(&averages) {
                            *x += p[a] as f32 * y;
                        }
                    }
                    value
                } else {
                    let averages: Vec<Vec<f64>> =
                        (0..n).map(|h| table.average(actions.len(), n, h)).collect();
                    let mut value = vec![0f32; n];
                    for (a, &child) in children.iter().enumerate() {
                        let reach: Vec<f32> = (0..n).map(|h| opponent[h] * averages[h][a] as f32).collect();
                        for (v, x) in
                            value.iter_mut().zip(self.evaluate(child, river, me, &reach, hands, best))
                        {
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
/// `iterations` rounds of discounted CFR, walking the river cards on `threads` threads (the
/// result does not depend on how many). `board` holds the four cards out; `ranges[p][combo]` is
/// how likely player `p` is to hold each pair of hole cards, up to a constant.
pub fn solve(
    game: &Holdem,
    root: &HoldemState,
    board: &[Card; 4],
    ranges: [&[f64]; 2],
    iterations: usize,
    threads: usize,
) -> TurnSolution {
    solve_with(game, root, board, ranges, iterations, threads, Discount::DEFAULT)
}

/// As `solve`, with the river valued by `net` (DeepStack's depth-limited solving) wherever the
/// turn's betting ends with no one all-in, instead of solved card by card. A river after an
/// all-in is still dealt and shown down exactly. The solution cannot be evaluated
/// (`exploitability`, `values`): it has no river.
pub fn solve_net(
    game: &Holdem,
    root: &HoldemState,
    board: &[Card; 4],
    ranges: [&[f64]; 2],
    iterations: usize,
    threads: usize,
    net: &ValueNet,
) -> TurnSolution {
    solve_core(
        game,
        root,
        board,
        ranges,
        iterations,
        threads,
        Discount::DEFAULT,
        None::<(usize, Safety, fn(&Hands, &[f32]) -> Vec<f32>)>,
        HAND_FLOOR,
        Some(net),
        None,
    )
}

/// How many river cards each iteration visits (a divisor of 48) and the seed that orders them.
/// The cards come from a shuffled deck, reshuffled when it runs out, so each is visited equally
/// often; what the visited cards return counts 48/`per_iteration` times, an unbiased estimate of
/// the sum over all of them.
#[derive(Clone, Copy, Debug)]
pub struct RiverSampling {
    pub per_iteration: usize,
    pub seed: u64,
}

/// As `solve`, visiting only some river cards in each iteration (`RiverSampling`). Each river
/// card discounts its tables by its own number of visits.
pub fn solve_sampled(
    game: &Holdem,
    root: &HoldemState,
    board: &[Card; 4],
    ranges: [&[f64]; 2],
    iterations: usize,
    threads: usize,
    sampling: RiverSampling,
) -> TurnSolution {
    solve_core(
        game,
        root,
        board,
        ranges,
        iterations,
        threads,
        Discount::DEFAULT,
        None::<(usize, Safety, fn(&Hands, &[f32]) -> Vec<f32>)>,
        HAND_FLOOR,
        None,
        Some(sampling),
    )
}

/// Discounted CFR's parameters (Brown and Sandholm, 2019): after iteration t, positive regrets
/// are multiplied by t^α/(t^α + 1), negative ones by t^β/(t^β + 1), and the strategy sums by
/// (t/(t + 1))^γ.
#[derive(Clone, Copy, Debug)]
pub struct Discount {
    pub alpha: f64,
    pub beta: f64,
    pub gamma: f64,
}

impl Discount {
    /// The published values, which `resolve` also uses.
    pub const DEFAULT: Discount = Discount { alpha: 1.5, beta: 0.0, gamma: 2.0 };
}

/// As `solve`, with other discounting.
pub fn solve_with(
    game: &Holdem,
    root: &HoldemState,
    board: &[Card; 4],
    ranges: [&[f64]; 2],
    iterations: usize,
    threads: usize,
    discount: Discount,
) -> TurnSolution {
    solve_core(
        game,
        root,
        board,
        ranges,
        iterations,
        threads,
        discount,
        None::<(usize, Safety, fn(&Hands, &[f32]) -> Vec<f32>)>,
        HAND_FLOOR,
        None,
        None,
    )
}

/// Solves the river for every river card from `root`, a state where the turn's betting is over
/// (both players have checked or called, no one is all-in), with the subgame's river sizes
/// (`river_actions`), for every hand: none is left out, however unlikely. The training data of
/// the river value network (`value`) comes from these.
pub fn solve_river_deal(
    game: &Holdem,
    root: &HoldemState,
    board: &[Card; 4],
    ranges: [&[f64]; 2],
    iterations: usize,
    threads: usize,
) -> TurnSolution {
    assert_eq!(root.street(), 3, "the turn's betting must be over");
    solve_core(
        game,
        root,
        board,
        ranges,
        iterations,
        threads,
        Discount::DEFAULT,
        None::<(usize, Safety, fn(&Hands, &[f32]) -> Vec<f32>)>,
        0.0,
        None,
        None,
    )
}

/// Safe turn re-solving (the "resolve" gadget of Burch, Johanson and Bowling, 2014, as Brown and
/// Sandholm, 2017, used it): the subgame does not trust `opponent`'s range. At the root each of
/// that player's hands may take, instead of playing on, what it could win against the
/// blueprint `policy` by playing perfectly from here (`blueprint_values`); so the solution never
/// gives any of its hands more than the blueprint would, approximately, whatever range it really
/// holds. The other player is the bot, whose own range is trusted.
///
/// With `Safety::Maxmargin` (Moravčík et al., 2016; Brown and Sandholm, 2017) the opponent
/// instead chooses which hands to play, by how much each could win over its allowed value per
/// unit of the bot's weight against it, and the bot makes the largest such margin as small as it
/// can. The opponent's range then plays no part, so the solution is safe whatever it is.
#[allow(clippy::too_many_arguments)]
pub fn solve_safe<P: Policy>(
    game: &Holdem,
    policy: &P,
    root: &HoldemState,
    board: &[Card; 4],
    ranges: [&[f64]; 2],
    iterations: usize,
    threads: usize,
    opponent: usize,
    safety: Safety,
    net: Option<&ValueNet>,
) -> TurnSolution {
    let values = |hands: &Hands, bot_reach: &[f32]| {
        blueprint_values(game, policy, root, board, hands, 1 - opponent, bot_reach)
    };
    solve_core(
        game,
        root,
        board,
        ranges,
        iterations,
        threads,
        Discount::DEFAULT,
        Some((opponent, safety, values)),
        HAND_FLOOR,
        net,
        None,
    )
}

/// Which gadget safe re-solving uses (`solve_safe`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Safety {
    /// Each opponent hand may take its allowed value instead of playing.
    Resolve,
    /// The opponent plays the hands that gain most over their allowed values.
    Maxmargin,
}

/// For each hand of the bot's opponent, its best-response counterfactual value at turn state
/// `state` against the bot (`bot`, reaching here with `bot_reach`) playing the blueprint
/// `policy`, over the blueprint's whole tree: every bet size, on the river too. These are the
/// values safe re-solving must not exceed.
fn blueprint_values<P: Policy>(
    game: &Holdem,
    policy: &P,
    state: &HoldemState,
    board: &[Card; 4],
    hands: &Hands,
    bot: usize,
    bot_reach: &[f32],
) -> Vec<f32> {
    let buckets = game.bucketer().range_buckets(board);
    best_against_blueprint(game, policy, state, hands, None, bot, bot_reach, &buckets, board)
}

#[allow(clippy::too_many_arguments)]
fn best_against_blueprint<P: Policy>(
    game: &Holdem,
    policy: &P,
    state: &HoldemState,
    hands: &Hands,
    river: Option<usize>,
    bot: usize,
    bot_reach: &[f32],
    buckets: &[u16],
    board: &[Card; 4],
) -> Vec<f32> {
    let n = hands.len();
    let bb = BIG_BLIND as f32;
    if bot_reach.iter().all(|w| *w == 0.0) {
        return vec![0.0; n];
    }
    let terminal = matches!(game.turn(state), Turn::Terminal);
    if river.is_none() && (state.street() == 3 || (terminal && state.folder().is_none())) {
        let mut out = vec![0f32; n];
        for r in 0..RIVERS {
            let card = hands.rivers[r].card;
            let river_buckets =
                game.bucketer().range_buckets(&[board[0], board[1], board[2], board[3], card]);
            let v = best_against_blueprint(
                game,
                policy,
                state,
                hands,
                Some(r),
                bot,
                &hands.on_river(r, bot_reach),
                &river_buckets,
                board,
            );
            out.iter_mut().zip(v).for_each(|(o, x)| *o += x);
        }
        out.iter_mut().for_each(|o| *o /= RIVERS_PER_PAIR);
        return out;
    }
    if terminal {
        let mut v = match state.folder() {
            Some(folder) => {
                let lost = state.committed(folder) as f32 / bb;
                let sign = if folder == bot { lost } else { -lost };
                let mut v = hands.fold_value(river, bot_reach);
                v.iter_mut().for_each(|x| *x *= sign);
                v
            }
            None => hands.showdown(river.expect("showdowns are on the river"), bot_reach),
        };
        if state.folder().is_none() {
            let stake = state.committed(0).min(state.committed(1)) as f32 / bb;
            v.iter_mut().for_each(|x| *x *= stake);
        }
        return v;
    }
    let Turn::Player(player) = game.turn(state) else { unreachable!("the cards are dealt") };
    let legal = game.legal_actions(state);
    if player == bot {
        let mut by_bucket: HashMap<u16, Vec<f64>> = HashMap::new();
        for &c in &hands.combo {
            by_bucket.entry(buckets[c]).or_insert_with(|| {
                strategy_or_call(policy, game.info_key_with_bucket(state, buckets[c]), &legal)
            });
        }
        let probs: Vec<&Vec<f64>> = hands.combo.iter().map(|&c| &by_bucket[&buckets[c]]).collect();
        let mut out = vec![0f32; n];
        for (a, action) in legal.iter().enumerate() {
            let reach: Vec<f32> = bot_reach.iter().zip(&probs).map(|(w, p)| w * p[a] as f32).collect();
            let v = best_against_blueprint(
                game,
                policy,
                &game.apply(state, *action),
                hands,
                river,
                bot,
                &reach,
                buckets,
                board,
            );
            out.iter_mut().zip(v).for_each(|(o, x)| *o += x);
        }
        out
    } else {
        let mut best = vec![f32::NEG_INFINITY; n];
        for action in legal.iter() {
            let v = best_against_blueprint(
                game,
                policy,
                &game.apply(state, *action),
                hands,
                river,
                bot,
                bot_reach,
                buckets,
                board,
            );
            best.iter_mut().zip(v).for_each(|(b, x)| *b = b.max(x));
        }
        best
    }
}

/// The re-solving gadget for `player`, whose hands may win at most `values`. With `Resolve` the
/// table holds each hand's choice between playing the subgame (action 0) and taking its value
/// (action 1); with `Maxmargin`, the opponent's choice of hand (one action per hand), and `mass`
/// the bot's weight against each hand, for margins per unit.
struct Gadget {
    player: usize,
    safety: Safety,
    values: Vec<f32>,
    mass: Vec<f32>,
    table: Table,
}

impl Gadget {
    /// The player's weights entering the subgame, from its range `range`, given the gadget's
    /// current strategy `choice`; and the weights its own average strategy is kept with.
    fn entering(&self, range: &[f32], choice: &[f32]) -> (Vec<f32>, Vec<f32>) {
        let n = range.len();
        match self.safety {
            Safety::Resolve => {
                let w: Vec<f32> = range.iter().zip(&choice[..n]).map(|(r, p)| r * p).collect();
                (w.clone(), w)
            }
            Safety::Maxmargin => {
                let w =
                    choice.iter().zip(&self.mass).map(|(q, m)| if *m > 0.0 { q / m } else { 0.0 }).collect();
                (w, range.to_vec())
            }
        }
    }

    /// Updates the gadget from the player's values `value` of playing each hand.
    fn update(&mut self, value: &[f32], choice: &[f32], range: &[f32]) {
        let n = value.len();
        match self.safety {
            Safety::Resolve => {
                for h in 0..n {
                    let (play, take) = (choice[h], choice[n + h]);
                    let mixed = play * value[h] + take * self.values[h];
                    self.table.regrets[h] += value[h] - mixed;
                    self.table.regrets[n + h] += self.values[h] - mixed;
                    self.table.sums[h] += range[h] * play;
                    self.table.sums[n + h] += range[h] * take;
                }
            }
            Safety::Maxmargin => {
                let margin: Vec<f32> = (0..n)
                    .map(|h| {
                        if self.mass[h] > 0.0 {
                            (value[h] - self.values[h]) / self.mass[h]
                        } else {
                            f32::MIN
                        }
                    })
                    .collect();
                let mixed: f32 = (0..n).filter(|h| self.mass[*h] > 0.0).map(|h| choice[h] * margin[h]).sum();
                for h in 0..n {
                    if self.mass[h] > 0.0 {
                        self.table.regrets[h] += margin[h] - mixed;
                        self.table.sums[h] += choice[h];
                    }
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn solve_core<F: FnOnce(&Hands, &[f32]) -> Vec<f32>>(
    game: &Holdem,
    root: &HoldemState,
    board: &[Card; 4],
    ranges: [&[f64]; 2],
    iterations: usize,
    threads: usize,
    discount: Discount,
    alternative: Option<(usize, Safety, F)>,
    hand_floor: f64,
    net: Option<&ValueNet>,
    sampling: Option<RiverSampling>,
) -> TurnSolution {
    // On the turn before anyone acts, or (for `solve_river_deal`) when the turn's betting is over
    // and the river is still to come.
    assert!(
        root.street() == 2 || (root.street() == 3 && root.street_bet(0) == 0 && root.street_bet(1) == 0),
        "turn re-solving starts on the turn"
    );
    // Hands neither player holds to any real degree change little; leaving them out makes the
    // vectors shorter.
    let floor: [f64; 2] = std::array::from_fn(|p| hand_floor * ranges[p].iter().copied().fold(0.0, f64::max));
    let hands = Hands::new(board, |c| ranges[0][c] > floor[0] || ranges[1][c] > floor[1]);
    let n = hands.len();
    let mut tree =
        Tree { nodes: Vec::new(), index: HashMap::new(), turn: Vec::new(), river: Vec::new(), deals: 0, net: net.is_some() };
    tree.build(game, root, false);
    let decisions = tree.turn.len() + tree.river.len();
    let mut hand_of_combo = vec![None; 1326];
    for (h, c) in hands.combo.iter().enumerate() {
        hand_of_combo[*c] = Some(h);
    }
    let reach: [Vec<f32>; 2] =
        std::array::from_fn(|p| hands.combo.iter().map(|c| ranges[p][*c] as f32).collect());
    let mut turn: Vec<Table> = tree.turn.iter().map(|&a| Table::new(a, n)).collect();
    let rivers: Vec<Mutex<RiverStore>> = (0..RIVERS)
        .map(|_| Mutex::new(RiverStore { tables: tree.river.iter().map(|&a| Table::new(a, n)).collect() }))
        .collect();
    let leaf = net.map(|net| {
        assert_eq!(net.buckets, game.bucketer().sizes()[2], "the network's buckets are not the game's turn buckets");
        let by_combo = game.bucketer().range_buckets(board);
        NetLeaf { net, bucket: hands.combo.iter().map(|c| by_combo[*c] as usize).collect() }
    });
    let visited = sampling.map_or(RIVERS, |s| s.per_iteration);
    let walker = Walker {
        nodes: &tree.nodes,
        hands: &hands,
        threads: threads.max(1),
        deals: tree.deals,
        leaf: leaf.as_ref(),
        met: RIVERS_PER_PAIR * visited as f32 / RIVERS as f32,
    };
    let mut gadget = alternative.map(|(player, safety, values)| Gadget {
        player,
        safety,
        values: values(&hands, &reach[1 - player]),
        mass: hands.compatible(&reach[1 - player]),
        table: match safety {
            Safety::Resolve => Table::new(2, n),
            Safety::Maxmargin => Table::new(1, n),
        },
    });
    let all: Vec<usize> = (0..RIVERS).collect();
    let mut deck = sampling.map(|s| {
        assert!(s.per_iteration > 0 && RIVERS % s.per_iteration == 0, "a divisor of 48 river cards an iteration");
        (Rng::new(s.seed), all.clone(), s.per_iteration)
    });
    let mut visits = [0usize; RIVERS];
    for t in 1..=iterations {
        let cards: Vec<usize> = match &mut deck {
            None => all.clone(),
            Some((rng, order, k)) => {
                let at = (t - 1) * *k % RIVERS;
                if at == 0 {
                    for i in (1..RIVERS).rev() {
                        order.swap(i, (rng.next_f64() * (i + 1) as f64) as usize);
                    }
                }
                order[at..at + *k].to_vec()
            }
        };
        for traverser in 0..2 {
            let (mut own, mut opponent) = (reach[traverser].clone(), reach[1 - traverser].clone());
            // With a gadget, its player enters the subgame with the weights the gadget chooses.
            let choice = gadget.as_ref().map(|g| match g.safety {
                Safety::Resolve => g.table.strategy(2, n),
                Safety::Maxmargin => {
                    let mut q = g.table.strategy(1, n);
                    // One choice among all hands: regret matching over them.
                    let total: f32 = g.table.regrets.iter().map(|r| r.max(0.0)).sum();
                    for (x, r) in q.iter_mut().zip(&g.table.regrets) {
                        *x = if total > 0.0 { r.max(0.0) / total } else { 1.0 / n as f32 };
                    }
                    q
                }
            });
            let mut sums_with = None;
            if let (Some(g), Some(c)) = (&gadget, &choice) {
                let (enter, keep) = g.entering(&reach[g.player], c);
                if g.player == traverser {
                    own = enter;
                    sums_with = Some(keep);
                } else {
                    opponent = enter;
                }
            }
            let dealt =
                walker.rivers(&turn, &rivers, &cards, traverser, sums_with.as_deref().unwrap_or(&own), &opponent);
            let value =
                walker.turn(&mut turn, &dealt, 0, traverser, sums_with.as_deref().unwrap_or(&own), &opponent);
            if let (Some(g), Some(c)) = (gadget.as_mut(), &choice) {
                if g.player == traverser {
                    g.update(&value, c, &reach[traverser]);
                }
            }
        }
        let t = t as f64;
        let weight = |power: f64| (t.powf(power) / (t.powf(power) + 1.0)) as f32;
        let (positive, negative) = (weight(discount.alpha), weight(discount.beta));
        let average = (t / (t + 1.0)).powf(discount.gamma) as f32;
        turn.iter_mut().for_each(|table| table.discount(positive, negative, average));
        if let Some(g) = gadget.as_mut() {
            g.table.discount(positive, negative, average);
        }
        cards.iter().for_each(|&r| visits[r] += 1);
        walker.each_river(&rivers, &cards, |r, store| {
            // Equal to `t`, and so to the turn's weights, when every card is visited every time.
            let v = visits[r] as f64;
            let weight = |power: f64| (v.powf(power) / (v.powf(power) + 1.0)) as f32;
            let (positive, negative) = (weight(discount.alpha), weight(discount.beta));
            let average = (v / (v + 1.0)).powf(discount.gamma) as f32;
            store.tables.iter_mut().for_each(|table| table.discount(positive, negative, average));
        });
    }
    let rivers = rivers
        .into_iter()
        .map(|store| {
            let mut store = store.into_inner().unwrap();
            store.tables.iter_mut().for_each(|table| table.regrets = Vec::new());
            store
        })
        .collect();
    TurnSolution {
        index: tree.index,
        nodes: tree.nodes,
        turn,
        rivers,
        hand_of_combo,
        hands: n,
        iterations,
        decisions,
    }
}

/// The subgame's shape as it is built: its nodes, the turn decisions by key, how many actions
/// each turn table and each river table has, and how many deals of the river there are.
struct Tree {
    nodes: Vec<Node>,
    index: HashMap<InfoKey, usize>,
    turn: Vec<usize>,
    river: Vec<usize>,
    deals: usize,
    /// Whether the river is left to a value network where no one is all-in.
    net: bool,
}

impl Tree {
    fn build(&mut self, game: &Holdem, state: &HoldemState, river: bool) -> usize {
        let bb = BIG_BLIND as f32;
        let at = self.nodes.len();
        let all_in_showdown = matches!(game.turn(state), Turn::Terminal) && state.folder().is_none();
        if !river && self.net && state.street() == 3 {
            self.nodes.push(Node { kind: Kind::Leaf { pot: state.pot() as f32 / bb }, slot: 0 });
            return at;
        }
        if !river && (state.street() == 3 || all_in_showdown) {
            self.nodes.push(Node { kind: Kind::Deal { child: 0 }, slot: self.deals });
            self.deals += 1;
            let child = self.build(game, state, true);
            self.nodes[at].kind = Kind::Deal { child };
            return at;
        }
        let kind = match game.turn(state) {
            Turn::Terminal => match state.folder() {
                Some(folder) => Kind::Fold { folder, lost: state.committed(folder) as f32 / bb },
                None => Kind::Showdown { stake: state.committed(0).min(state.committed(1)) as f32 / bb },
            },
            Turn::Chance => unreachable!("the cards are dealt"),
            Turn::Player(player) => {
                let actions =
                    if state.street() == 3 { river_actions(game, state) } else { game.legal_actions(state) };
                Kind::Decision { player, actions, children: Vec::new() }
            }
        };
        let slot = match &kind {
            Kind::Decision { actions, .. } => {
                let tables = if river { &mut self.river } else { &mut self.turn };
                tables.push(actions.len());
                tables.len() - 1
            }
            _ => 0,
        };
        self.nodes.push(Node { kind, slot });
        if let Kind::Decision { actions, .. } = &self.nodes[at].kind {
            let actions = *actions;
            if !river {
                self.index.insert(node_key(game, state), at);
            }
            let children: Vec<usize> =
                actions.iter().map(|a| self.build(game, &game.apply(state, *a), river)).collect();
            if let Kind::Decision { children: slot, .. } = &mut self.nodes[at].kind {
                *slot = children;
            }
        }
        at
    }
}

/// One discounted-CFR step at a decision with table `table`: `child` walks a child with the
/// given own and opponent weights. Returns the traverser's value of each hand.
fn decide(
    table: &mut Table,
    player: usize,
    traverser: usize,
    children: &[usize],
    own: &[f32],
    opponent: &[f32],
    mut child: impl FnMut(usize, &[f32], &[f32]) -> Vec<f32>,
) -> Vec<f32> {
    let n = own.len();
    let actions = children.len();
    let strategy = table.strategy(actions, n);
    let mut value = vec![0f32; n];
    if player == traverser {
        let mut values = Vec::with_capacity(actions);
        for (a, &c) in children.iter().enumerate() {
            let s = &strategy[a * n..(a + 1) * n];
            let reach: Vec<f32> = own.iter().zip(s).map(|(o, p)| o * p).collect();
            let v = child(c, &reach, opponent);
            for ((x, y), p) in value.iter_mut().zip(&v).zip(s) {
                *x += p * y;
            }
            values.push(v);
        }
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
            for (x, y) in value.iter_mut().zip(child(c, own, &reach)) {
                *x += y;
            }
        }
    }
    value
}

/// Walks the tree for one player's update, in two passes. The turn's strategy does not change
/// during a walk, so the weights that reach each deal of the river are known in advance: first
/// each river card is walked on its own (`rivers`, on several threads), from the root through
/// the turn's strategy into that card's river, updating its tables; then the turn is walked
/// once (`turn`), adding up at each deal what the river cards returned.
struct Walker<'a> {
    nodes: &'a [Node],
    hands: &'a Hands,
    threads: usize,
    deals: usize,
    leaf: Option<&'a NetLeaf<'a>>,
    /// What a sum over the visited river cards is divided by: 44 when all 48 are visited, and
    /// in proportion when fewer are.
    met: f32,
}

/// A value network and the turn bucket of each of the subgame's hands.
struct NetLeaf<'a> {
    net: &'a ValueNet,
    bucket: Vec<usize>,
}

impl NetLeaf<'_> {
    /// `traverser`'s counterfactual value of each hand at a leaf with a pot of `pot` big blinds.
    fn values(&self, pot: f32, traverser: usize, own: &[f32], opponent: &[f32]) -> Vec<f32> {
        let buckets = self.net.buckets;
        // Each range by bucket, adding up to 1. A range with no weight left counts its hands
        // evenly: its values still matter to the regrets.
        let by_bucket = |weights: &[f32]| -> (Vec<f32>, f32) {
            let total: f32 = weights.iter().sum();
            let mut out = vec![0f32; buckets];
            if total > 0.0 {
                for (w, &b) in weights.iter().zip(&self.bucket) {
                    out[b] += w / total;
                }
            } else {
                let even = 1.0 / weights.len() as f32;
                for &b in &self.bucket {
                    out[b] += even;
                }
            }
            (out, total)
        };
        let (mine, _) = by_bucket(own);
        let (theirs, opponent_total) = by_bucket(opponent);
        let ranges = if traverser == 0 { [&mine[..], &theirs[..]] } else { [&theirs[..], &mine[..]] };
        let values = self.net.values(pot, ranges);
        let scale = pot * opponent_total;
        self.bucket.iter().map(|&b| values[traverser][b] * scale).collect()
    }
}

/// What each river card's walk returned at each deal: `dealt[r][deal]`, empty where no weight
/// reached it.
type Dealt = Vec<Vec<Vec<f32>>>;

impl Walker<'_> {
    /// The first pass: walks the part of the tree of each river card in `cards` and returns its
    /// values at each deal.
    fn rivers(
        &self,
        tables: &[Table],
        rivers: &[Mutex<RiverStore>],
        cards: &[usize],
        traverser: usize,
        own: &[f32],
        opponent: &[f32],
    ) -> Dealt {
        let n = self.hands.len();
        let strategies: Vec<Vec<f32>> = tables.iter().map(|t| t.strategy(t.regrets.len() / n, n)).collect();
        // A card not visited returns nothing at each deal.
        let dealt = Mutex::new(vec![vec![Vec::new(); self.deals]; RIVERS]);
        self.each_river(rivers, cards, |r, store| {
            let mut out = vec![Vec::new(); self.deals];
            self.to_river(store, r, &strategies, 0, traverser, own, opponent, &mut out);
            dealt.lock().unwrap()[r] = out;
        });
        dealt.into_inner().unwrap()
    }

    /// Follows the turn's strategy from turn node `at` down to each deal, and walks river card
    /// `r` there.
    #[allow(clippy::too_many_arguments)]
    fn to_river(
        &self,
        store: &mut RiverStore,
        r: usize,
        strategies: &[Vec<f32>],
        at: usize,
        traverser: usize,
        own: &[f32],
        opponent: &[f32],
        out: &mut [Vec<f32>],
    ) {
        if opponent.iter().all(|w| *w == 0.0) {
            return;
        }
        let node = &self.nodes[at];
        match &node.kind {
            Kind::Deal { child } => {
                let (own_r, opponent_r) = (self.hands.on_river(r, own), self.hands.on_river(r, opponent));
                out[node.slot] = self.river(store, r, *child, traverser, &own_r, &opponent_r);
            }
            Kind::Decision { player, children, .. } => {
                let n = own.len();
                let strategy = &strategies[node.slot];
                for (a, &c) in children.iter().enumerate() {
                    let s = &strategy[a * n..(a + 1) * n];
                    if *player == traverser {
                        let reach: Vec<f32> = own.iter().zip(s).map(|(o, p)| o * p).collect();
                        self.to_river(store, r, strategies, c, traverser, &reach, opponent, out);
                    } else {
                        let reach: Vec<f32> = opponent.iter().zip(s).map(|(o, p)| o * p).collect();
                        self.to_river(store, r, strategies, c, traverser, own, &reach, out);
                    }
                }
            }
            Kind::Fold { .. } | Kind::Showdown { .. } | Kind::Leaf { .. } => {}
        }
    }

    /// The second pass: the traverser's counterfactual value of each hand at turn node `at`.
    fn turn(
        &self,
        tables: &mut [Table],
        dealt: &Dealt,
        at: usize,
        traverser: usize,
        own: &[f32],
        opponent: &[f32],
    ) -> Vec<f32> {
        let n = self.hands.len();
        if opponent.iter().all(|w| *w == 0.0) {
            return vec![0.0; n];
        }
        let node = &self.nodes[at];
        match &node.kind {
            Kind::Fold { folder, lost } => {
                let sign = if *folder == traverser { -lost } else { *lost };
                let mut v = self.hands.fold_value(None, opponent);
                v.iter_mut().for_each(|x| *x *= sign);
                v
            }
            Kind::Showdown { .. } => unreachable!("showdowns are on the river"),
            Kind::Leaf { pot } => self.leaf.expect("a leaf needs a network").values(*pot, traverser, own, opponent),
            Kind::Deal { .. } => {
                // Added in card order, so the sum is the same on any number of threads.
                let mut out = vec![0f32; n];
                for card in dealt {
                    out.iter_mut().zip(&card[node.slot]).for_each(|(o, x)| *o += x);
                }
                out.iter_mut().for_each(|o| *o /= self.met);
                out
            }
            Kind::Decision { player, children, .. } => {
                let mut table = std::mem::replace(&mut tables[node.slot], Table::empty());
                let value = decide(&mut table, *player, traverser, children, own, opponent, |c, o, p| {
                    self.turn(tables, dealt, c, traverser, o, p)
                });
                tables[node.slot] = table;
                value
            }
        }
    }

    /// The traverser's value of each hand at river node `at`, river card `r`.
    fn river(
        &self,
        store: &mut RiverStore,
        r: usize,
        at: usize,
        traverser: usize,
        own: &[f32],
        opponent: &[f32],
    ) -> Vec<f32> {
        if opponent.iter().all(|w| *w == 0.0) {
            return vec![0.0; self.hands.len()];
        }
        let node = &self.nodes[at];
        match &node.kind {
            Kind::Fold { folder, lost } => {
                let sign = if *folder == traverser { -lost } else { *lost };
                let mut v = self.hands.fold_value(Some(r), opponent);
                v.iter_mut().for_each(|x| *x *= sign);
                v
            }
            Kind::Showdown { stake } => {
                let mut v = self.hands.showdown(r, opponent);
                v.iter_mut().for_each(|x| *x *= stake);
                v
            }
            Kind::Deal { .. } | Kind::Leaf { .. } => unreachable!("the river is dealt once"),
            Kind::Decision { player, children, .. } => {
                let mut table = std::mem::replace(&mut store.tables[node.slot], Table::empty());
                let value = decide(&mut table, *player, traverser, children, own, opponent, |c, o, p| {
                    self.river(store, r, c, traverser, o, p)
                });
                store.tables[node.slot] = table;
                value
            }
        }
    }

    /// Runs `work` once for every river card in `cards`, on up to `threads` threads. Each thread takes the
    /// next card no one has taken, so fast and slow cores share the work evenly.
    fn each_river(&self, rivers: &[Mutex<RiverStore>], cards: &[usize], work: impl Fn(usize, &mut RiverStore) + Sync) {
        let next = AtomicUsize::new(0);
        let run = || loop {
            let Some(&r) = cards.get(next.fetch_add(1, Ordering::Relaxed)) else { break };
            work(r, &mut rivers[r].lock().unwrap());
        };
        if self.threads <= 1 {
            run();
        } else {
            let run = &run;
            thread::scope(|scope| {
                for _ in 0..self.threads.min(cards.len()) {
                    scope.spawn(run);
                }
            });
        }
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
        let short = solve(&game, &root, &board, [&range, &range], 10, 1);
        let long = solve(&game, &root, &board, [&range, &range], 150, 4);
        let (a, b) =
            (short.exploitability([&range, &range], &board), long.exploitability([&range, &range], &board));
        assert!(b < a / 2.0, "10 iterations {a}, 150 iterations {b}");
        assert!(b < 0.12, "exploitability {b} big blinds");
    }

    #[test]
    fn sampling_river_cards_converges_and_visiting_all_changes_nothing() {
        let game = Holdem::new(Arc::new(CategoryBuckets));
        let c = parse("Kh 9d 5c 2s");
        let board = [c[0], c[1], c[2], c[3]];
        let root = turn_root(&game, &[c[0], c[1], c[2], c[3], 0]);
        let range = uniform(&board);
        let r: [&[f64]; 2] = [&range, &range];
        let left = |s: &TurnSolution| s.exploitability(r, &board);
        let sampled = |iterations, per_iteration, threads| {
            solve_sampled(&game, &root, &board, r, iterations, threads, RiverSampling { per_iteration, seed: 5 })
        };
        let exact = left(&solve(&game, &root, &board, r, 20, 4));
        let all = left(&sampled(20, 48, 4));
        assert!((exact - all).abs() < 0.02 * exact, "every card: {all}, exact {exact}");
        let (short, long) = (left(&sampled(40, 12, 4)), left(&sampled(400, 12, 4)));
        assert!(long < short / 2.0 && long < 0.2, "40 iterations {short}, 400 iterations {long}");
        let (one, many) = (sampled(8, 12, 1), sampled(8, 12, 5));
        for c in (0..1326).filter(|c| one.hand_of_combo[*c].is_some()) {
            assert_eq!(one.probs(&game, &root, c), many.probs(&game, &root, c));
        }
    }

    #[test]
    fn threads_do_not_change_the_solution() {
        let game = Holdem::new(Arc::new(CategoryBuckets));
        let c = parse("Ah Td 6c 3h");
        let board = [c[0], c[1], c[2], c[3]];
        let root = turn_root(&game, &[c[0], c[1], c[2], c[3], 0]);
        let mut range = uniform(&board);
        // Uneven ranges, so that every river card's branch differs.
        range.iter_mut().enumerate().for_each(|(i, w)| *w *= 1.0 + (i % 7) as f64);
        let one = solve(&game, &root, &board, [&range, &range], 8, 1);
        let many = solve(&game, &root, &board, [&range, &range], 8, 5);
        let combos: Vec<usize> = (0..1326).filter(|c| one.hand_of_combo[*c].is_some()).collect();
        for c in combos {
            assert_eq!(one.probs(&game, &root, c), many.probs(&game, &root, c));
        }
    }

    #[test]
    fn showdown_and_fold_values_match_a_pair_by_pair_count() {
        let c = parse("Qs Jd 7c 7h");
        let board = [c[0], c[1], c[2], c[3]];
        let hands = Hands::new(&board, |i| i % 3 != 0);
        let n = hands.len();
        let weights: Vec<f32> = (0..n).map(|i| ((i * 37) % 11) as f32 / 10.0).collect();
        let disjoint = |i: usize, j: usize| hands.cards[i].iter().all(|x| !hands.cards[j].contains(x));
        let folds = hands.compatible(&weights);
        for i in (0..n).step_by(13) {
            let expected: f32 = (0..n).filter(|&j| disjoint(i, j)).map(|j| weights[j]).sum();
            assert!((folds[i] - expected).abs() < 1e-3, "fold value of hand {i}");
        }
        for r in [0, 17, 47] {
            let river_card = (0..52u8).filter(|x| !board.contains(x)).nth(r).unwrap();
            let opponent = hands.on_river(r, &weights);
            let values = hands.showdown(r, &opponent);
            let strength = |i: usize| {
                let h = hands.cards[i];
                score(&[h[0], h[1], board[0], board[1], board[2], board[3], river_card])
            };
            for i in (0..n).step_by(7) {
                let expected: f32 = if hands.rivers[r].mask[i] == 0.0 {
                    0.0
                } else {
                    (0..n)
                        .filter(|&j| disjoint(i, j) && hands.rivers[r].mask[j] == 1.0)
                        .map(|j| match strength(i).cmp(&strength(j)) {
                            std::cmp::Ordering::Greater => opponent[j],
                            std::cmp::Ordering::Less => -opponent[j],
                            std::cmp::Ordering::Equal => 0.0,
                        })
                        .sum()
                };
                assert!(
                    (values[i] - expected).abs() < 1e-3,
                    "river {r}, hand {i}: {} vs {expected}",
                    values[i]
                );
            }
        }
    }

    #[test]
    fn every_pair_of_hands_meets_44_river_cards() {
        let c = parse("Kh 9d 5c 2s");
        let hands = Hands::new(&[c[0], c[1], c[2], c[3]], |_| true);
        let (i, j) = (0, hands.len() - 1);
        assert!(hands.cards[i].iter().all(|x| !hands.cards[j].contains(x)));
        let both = (0..RIVERS).filter(|&r| hands.rivers[r].mask[i] * hands.rivers[r].mask[j] == 1.0).count();
        assert_eq!(both as f32, RIVERS_PER_PAIR);
    }
}

#[cfg(test)]
mod safety {
    use super::*;
    use crate::holdem::abstraction::CategoryBuckets;
    use crate::holdem::eval::parse;
    use std::sync::Arc;

    /// A blueprint that never learned anything: it checks or calls everywhere.
    struct Calling;

    impl Policy for Calling {
        fn probs(&self, _key: InfoKey, actions: usize) -> Vec<f64> {
            vec![1.0 / actions as f64; actions]
        }

        fn contains(&self, _key: InfoKey) -> bool {
            false
        }
    }

    /// For the opponent's hands: how far its best response to `solution` exceeds `allowed`, per
    /// unit of the bot's weight against the hand at most, and over the range it really holds.
    pub(super) fn excess(
        solution: &TurnSolution,
        board: &[Card; 4],
        bot_range: &[f64],
        allowed: &[f32],
        real: &[f64],
    ) -> (f64, f64) {
        let hands = Hands::new(board, |c| solution.hand_of_combo[c].is_some());
        let bot: Vec<f32> = hands.combo.iter().map(|&c| bot_range[c] as f32).collect();
        let best = solution.evaluate(0, None, 0, &bot, &hands, true);
        let mass = hands.compatible(&bot);
        let (mut worst, mut total, mut weight) = (f64::MIN, 0f64, 0f64);
        for (h, &c) in hands.combo.iter().enumerate() {
            let over = (best[h] - allowed[h]) as f64;
            worst = worst.max(over / (mass[h] as f64).max(1e-9));
            total += over * real[c];
            weight += mass[h] as f64 * real[c];
        }
        (worst, total / weight)
    }

    /// The opponent's best response, hand by hand, to `solution`.
    pub(super) fn best_values(solution: &TurnSolution, board: &[Card; 4], bot_range: &[f64]) -> Vec<f32> {
        let hands = Hands::new(board, |c| solution.hand_of_combo[c].is_some());
        let bot: Vec<f32> = hands.combo.iter().map(|&c| bot_range[c] as f32).collect();
        solution.evaluate(0, None, 0, &bot, &hands, true)
    }

    #[test]
    fn a_turn_search_with_a_value_network_gives_strategies_and_ignores_threads() {
        let (game, root, board, _, real, bot) = setup();
        let buckets = game.bucketer().sizes()[2];
        let inputs = 1 + 2 * buckets;
        let (hidden, outputs) = (8, 2 * buckets);
        let w1: Vec<f32> = (0..inputs * hidden).map(|k| ((k * 37 % 19) as f32 - 9.0) / 20.0).collect();
        let w2: Vec<f32> = (0..hidden * outputs).map(|k| ((k * 11 % 13) as f32 - 6.0) / 10.0).collect();
        let path = std::env::temp_dir().join(format!("turn-net-{}.bin", std::process::id()));
        crate::holdem::net::tests::write(
            &path,
            buckets,
            100.0,
            &[(inputs, hidden, Some(0.25), w1, vec![0.1; hidden]), (hidden, outputs, None, w2, vec![0.0; outputs])],
        );
        let net = ValueNet::load(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        let ranges: [&[f64]; 2] = [&real, &bot];
        let one = solve_net(&game, &root, &board, ranges, 30, 1, &net);
        let four = solve_net(&game, &root, &board, ranges, 30, 4, &net);
        assert!(one.nodes.iter().any(|n| matches!(n.kind, Kind::Leaf { .. })));
        for combo in [all_combos().iter().position(|h| *h == [48, 49]).unwrap(), 1] {
            let (a, b) = (one.probs(&game, &root, combo), four.probs(&game, &root, combo));
            if let (Some(a), Some(b)) = (a, b) {
                assert!((a.iter().sum::<f64>() - 1.0).abs() < 1e-6);
                assert_eq!(a, b);
            }
        }
    }

    pub(super) fn setup() -> (Holdem, HoldemState, [Card; 4], Vec<f64>, Vec<f64>, Vec<f64>) {
        let game = Holdem::new(Arc::new(CategoryBuckets));
        let c = parse("Kh 9d 5c 2s");
        let board = [c[0], c[1], c[2], c[3]];
        let mut root = game.deal([[48, 49], [50, 51]], &[c[0], c[1], c[2], c[3], 0]);
        while root.street() < 2 {
            root = game.apply(&root, CALL);
        }
        let used = board.iter().fold(0u64, |m, c| m | 1 << c);
        let combos = all_combos();
        let open = |h: &[Card; 2]| used & (1 << h[0] | 1 << h[1]) == 0;
        // What the bot believes: the opponent holds no king or ace, nearly. What it holds: anything.
        let strong = |h: &[Card; 2]| h.iter().any(|c| c / 4 >= 11);
        let believed: Vec<f64> = combos
            .iter()
            .map(|h| {
                if !open(h) {
                    0.0
                } else if strong(h) {
                    0.02
                } else {
                    1.0
                }
            })
            .collect();
        let real: Vec<f64> = combos.iter().map(|h| if open(h) { 1.0 } else { 0.0 }).collect();
        let bot = real.clone();
        (game, root, board, believed, real, bot)
    }

    #[test]
    fn safe_solving_protects_the_hands_a_wrong_belief_leaves_out() {
        let (game, root, board, believed, real, bot) = setup();
        let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1).min(8);
        let equilibrium = solve(&game, &root, &board, [&real, &bot], 100, threads);
        let allowed = best_values(&equilibrium, &board, &bot);
        let ranges: [&[f64]; 2] = [&believed, &bot];
        let unsafe_ = solve(&game, &root, &board, ranges, 100, threads);
        let given = allowed.clone();
        let safe = solve_core(
            &game,
            &root,
            &board,
            ranges,
            100,
            threads,
            Discount::DEFAULT,
            Some((0, Safety::Maxmargin, move |_: &Hands, _: &[f32]| given)),
            HAND_FLOOR,
            None,
            None,
        );
        let (unsafe_worst, unsafe_total) = excess(&unsafe_, &board, &bot, &allowed, &real);
        let (safe_worst, safe_total) = excess(&safe, &board, &bot, &allowed, &real);
        assert!(unsafe_worst > 1.0, "the wrong belief should be costly: {unsafe_worst}");
        assert!(safe_worst < unsafe_worst / 3.0, "safe {safe_worst}, unsafe {unsafe_worst}");
        assert!(safe_total < unsafe_total, "safe {safe_total}, unsafe {unsafe_total}");
    }

    #[test]
    #[ignore]
    fn print_what_a_wrong_belief_costs_with_and_without_safety() {
        let (game, root, board, believed, real, bot) = setup();
        let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
        // What each opponent hand wins against an equilibrium solved with the range it really holds.
        let equilibrium = solve(&game, &root, &board, [&real, &bot], 200, threads);
        let allowed = best_values(&equilibrium, &board, &bot);
        let (ew, et) = excess(&equilibrium, &board, &bot, &allowed, &real);
        println!("equilibrium itself: worst {ew:.4}, over the real range {et:.4}");
        let ranges: [&[f64]; 2] = [&believed, &bot];
        for iterations in [100, 200] {
            let unsafe_ = solve(&game, &root, &board, ranges, iterations, threads);
            let (uw, ut) = excess(&unsafe_, &board, &bot, &allowed, &real);
            println!("{iterations} iterations, unsafe: worst {uw:.4} bb, over the real range {ut:.4}");
            for safety in [Safety::Resolve, Safety::Maxmargin] {
                let given = allowed.clone();
                let safe = solve_core(
                    &game,
                    &root,
                    &board,
                    ranges,
                    iterations,
                    threads,
                    Discount::DEFAULT,
                    Some((0, safety, move |_: &Hands, _: &[f32]| given)),
                    HAND_FLOOR,
                    None,
                    None,
                );
                let (sw, st) = excess(&safe, &board, &bot, &allowed, &real);
                println!(
                    "{iterations} iterations, {safety:?}: worst {sw:.4} bb, over the real range {st:.4}"
                );
            }
        }
    }
}

#[cfg(test)]
mod discounting {
    use super::*;
    use crate::holdem::abstraction::CategoryBuckets;
    use crate::holdem::eval::parse;
    use std::sync::Arc;

    /// Subgame exploitability after a few iterations, for several discounting parameters, on
    /// two boards with uneven ranges.
    #[test]
    #[ignore]
    fn print_discounting_grid() {
        let game = Holdem::new(Arc::new(CategoryBuckets));
        let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
        for text in ["Kh 9d 5c 2s", "Ah Th 6h 3c"] {
            let c = parse(text);
            let board = [c[0], c[1], c[2], c[3]];
            let mut s = game.deal([[48, 49], [50, 51]], &[c[0], c[1], c[2], c[3], 0]);
            while s.street() < 2 {
                s = game.apply(&s, CALL);
            }
            let used = board.iter().fold(0u64, |m, c| m | 1 << c);
            let range: Vec<f64> = all_combos()
                .into_iter()
                .enumerate()
                .map(|(i, h)| {
                    if used & (1 << h[0] | 1 << h[1]) == 0 {
                        0.2 + ((i * 37) % 11) as f64 / 10.0
                    } else {
                        0.0
                    }
                })
                .collect();
            for (alpha, beta, gamma) in [
                (1.5, 0.0, 2.0),
                (1.5, 0.5, 2.0),
                (2.0, 0.0, 2.0),
                (3.0, 0.0, 2.0),
                (1.5, 0.0, 3.0),
                (1.5, -1e9, 2.0),
                (3.0, 0.0, 3.0),
            ] {
                let d = Discount { alpha, beta, gamma };
                let line: Vec<String> = [25, 50, 100]
                    .iter()
                    .map(|&n| {
                        let sol = solve_with(&game, &s, &board, [&range, &range], n, threads, d);
                        format!("{n}: {:.4}", sol.exploitability([&range, &range], &board))
                    })
                    .collect();
                println!("{text}  alpha {alpha} beta {beta} gamma {gamma}  {}", line.join("  "));
            }
        }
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
        let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
        for (iterations, threads) in [(25, 1), (50, 1), (100, 1), (100, threads)] {
            let t = std::time::Instant::now();
            let solution = solve(&game, &s, &board, [&range, &range], iterations, threads);
            println!(
                "{threads} threads: {:?} for {iterations} iterations, exploitability {:.4} bb",
                t.elapsed(),
                solution.exploitability([&range, &range], &board)
            );
        }
        let solution = solve(&game, &s, &board, [&range, &range], 1, 1);
        let turn_nodes = solution.index.len();
        let chance = solution.nodes.iter().filter(|n| matches!(n.kind, Kind::Deal { .. })).count();
        let showdowns = solution.nodes.iter().filter(|n| matches!(n.kind, Kind::Showdown { .. })).count();
        let folds = solution.nodes.iter().filter(|n| matches!(n.kind, Kind::Fold { .. })).count();
        println!("showdowns {showdowns} folds {folds}");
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
