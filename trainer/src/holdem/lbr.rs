//! Local best response (Lisý and Bowling, 2017): a quick, standard estimate of how much a
//! strategy can be beaten.
//!
//! The LBR player knows its own cards and the strategy it faces, but not the strategy's cards.
//! It keeps a probability for each of the 1,326 hands the opponent could hold, and after every
//! opponent action multiplies each by how likely the strategy was to take that action with that
//! hand. At its own turn it picks the action with the highest value, assuming that after it the
//! hand is checked or called to the end:
//!
//! - fold: 0
//! - check or call `c` into pot `P`: `W·(P + c) − c`, where `W` is its chance of winning against
//!   the opponent's range
//! - bet or raise, putting in `d` more: `F·P + (1 − F)·(W′·(P + 2d − c) − d)`, where `F` is how
//!   often the strategy folds to it and `W′` is the winning chance against the hands that call.
//!
//! What LBR wins on average is a lower bound on the strategy's exploitability: a full best
//! response would win at least as much. By default LBR plays the strategy itself before the
//! flop and its best response after it. Here LBR uses the same bet sizes as the strategy, so it
//! measures how well the strategy plays its own game.

use std::thread;

use super::abstraction::{all_combos, combo_index, deal};
use super::eval::{score, Card};
use super::flop::{self, FlopOptions, FlopSolution};
use super::game::{Holdem, HoldemState, FOLD};
use super::play::{strategy_or_call, MatchResult};
use super::resolve::{self, RiverSolution};
use super::net::ValueNet;
use super::turn::{self, Safety, TurnSolution};
use crate::game::{Action, Game, Turn};
use crate::rng::Rng;
use crate::solver::Policy;

/// How many random run-outs estimate the winning chance before the river: board cards still to
/// come, by street (preflop, flop). The turn is enumerated exactly.
const RUNOUTS: [usize; 2] = [40, 60];

pub struct LbrOptions {
    /// Deals; each is played twice, LBR taking each seat once.
    pub deals: u64,
    pub seed: u64,
    pub threads: usize,
    /// The streets (preflop, flop, turn, river) on which LBR plays its best response. On the
    /// others it plays the strategy itself, so a run with one street switched on measures what
    /// can be won on that street alone.
    pub streets: [bool; 4],
    /// If above zero, the strategy re-solves the river with this many iterations instead of
    /// playing its river buckets (see `resolve`).
    pub resolve_iterations: usize,
    /// If above zero, the strategy also re-solves the turn, with this many iterations (see
    /// `turn`); the river ranges then follow from the turn solution.
    pub turn_iterations: usize,
    /// Whether the turn is re-solved safely (`turn::solve_safe`, Maxmargin), trusting nothing
    /// about LBR's range.
    pub safe_turn: bool,
    /// If given, the turn search values the river with this network instead of solving it
    /// (`turn::solve_net`).
    pub turn_net: Option<std::sync::Arc<ValueNet>>,
    /// If `iterations` is above zero, the strategy also searches the flop (see `flop`, a
    /// depth-limited prototype); the turn and river ranges then follow from its solution.
    pub flop: FlopOptions,
}

impl LbrOptions {
    /// LBR on the flop, turn and river; it plays the strategy before the flop. Its rule (value
    /// an action as if the hand were then checked down) plays the preflop badly, and would hide
    /// leaks on later streets; this is the usual way to run it.
    pub fn new(deals: u64, seed: u64, threads: usize) -> Self {
        LbrOptions {
            deals,
            seed,
            threads,
            streets: [false, true, true, true],
            resolve_iterations: 0,
            turn_iterations: 0,
            safe_turn: false,
            turn_net: None,
            flop: FlopOptions { iterations: 0, ..FlopOptions::default() },
        }
    }
}

/// LBR's winnings against `policy`, in big blinds per 100 hands.
pub fn local_best_response<P: Policy>(game: &Holdem, policy: &P, options: &LbrOptions) -> MatchResult {
    summarize(&per_deal(game, policy, options))
}

/// What LBR won in each deal, in big blinds (the average of its two seats). Deals come from
/// their own random streams, apart from the play's, so two runs with the same seed, deals and
/// threads see the same cards whatever each strategy does: their difference deal by deal
/// measures the strategies far more precisely than either result alone.
pub fn per_deal<P: Policy>(game: &Holdem, policy: &P, options: &LbrOptions) -> Vec<f64> {
    let threads = options.threads.max(1) as u64;
    let combos = all_combos();
    let parts: Vec<Vec<f64>> = thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|t| {
                let combos = &combos;
                scope.spawn(move || {
                    let share = options.deals / threads + u64::from(t < options.deals % threads);
                    let mut cards_rng = Rng::stream(options.seed, t);
                    let mut rng = Rng::stream(options.seed, threads + t);
                    let mut results = Vec::with_capacity(share as usize);
                    for _ in 0..share {
                        let cards = deal(&mut cards_rng, 9);
                        let holes = [[cards[0], cards[1]], [cards[2], cards[3]]];
                        let board = [cards[4], cards[5], cards[6], cards[7], cards[8]];
                        let mut per_deal = 0.0;
                        for lbr_seat in 0..2 {
                            per_deal +=
                                play(game, policy, combos, holes, &board, lbr_seat, options, &mut rng);
                        }
                        results.push(per_deal / 2.0);
                    }
                    results
                })
            })
            .collect();
        workers.into_iter().map(|w| w.join().unwrap()).collect()
    });
    parts.concat()
}

/// Mean and 95% margin of per-deal results, in big blinds per 100 hands (two hands a deal).
pub fn summarize(results: &[f64]) -> MatchResult {
    let n_f = results.len() as f64;
    let mean = results.iter().sum::<f64>() / n_f;
    let sum_sq: f64 = results.iter().map(|x| x * x).sum();
    let variance = (sum_sq / n_f - mean * mean).max(0.0) * n_f / (n_f - 1.0).max(1.0);
    MatchResult {
        hands: 2 * results.len() as u64,
        bb_per_100: 100.0 * mean,
        margin: 100.0 * 1.96 * (variance / n_f).sqrt(),
    }
}

/// How much less likely the strategy's re-solver believes an opponent action is than the
/// blueprint says, at the least: LBR's play can be one the blueprint almost never makes, and a
/// range must not collapse to nothing.
const OPPONENT_FLOOR: f64 = 0.01;

/// How the strategy plays each hand at a state: from the blueprint's buckets, or from a
/// re-solved turn or river once there is one.
struct Strategy<'a, P: Policy> {
    game: &'a Holdem,
    policy: &'a P,
    flop: Option<FlopSolution>,
    turn: Option<TurnSolution>,
    river: Option<RiverSolution>,
}

impl<P: Policy> Strategy<'_, P> {
    /// For every hand (by `combo_index`) with weight, the chance the strategy takes
    /// `legal[choice]` at `state`. `buckets` are the hands' buckets on this street.
    /// The re-solved strategy of hand `combo` at `state`, if a solution covers it.
    fn solved(&self, state: &HoldemState, combo: usize) -> Option<Vec<f64>> {
        if let Some(probs) = self.river.as_ref().and_then(|r| r.probs(self.game, state, combo)) {
            return Some(probs);
        }
        if let Some(probs) = self.turn.as_ref().and_then(|t| t.probs(self.game, state, combo)) {
            return Some(probs);
        }
        self.flop.as_ref().and_then(|f| f.probs(self.game, state, combo))
    }

    fn chance_per_hand(
        &self,
        state: &HoldemState,
        legal: &[Action],
        choice: usize,
        buckets: &[u16],
        weights: &[f64],
    ) -> Vec<f64> {
        let mut by_bucket: Vec<Option<f64>> = Vec::new();
        let mut out = vec![0f64; weights.len()];
        for (h, (&w, &bucket)) in weights.iter().zip(buckets).enumerate() {
            if w == 0.0 {
                continue;
            }
            if let Some(probs) = self.solved(state, h) {
                out[h] = probs[choice];
                continue;
            }
            let b = bucket as usize;
            if b >= by_bucket.len() {
                by_bucket.resize(b + 1, None);
            }
            out[h] = *by_bucket[b].get_or_insert_with(|| {
                strategy_or_call(self.policy, self.game.info_key_with_bucket(state, bucket), legal)[choice]
            });
        }
        out
    }

    /// The strategy's own decision with its actual hand.
    fn act(
        &self,
        state: &HoldemState,
        legal: &[Action],
        seat: usize,
        hole: [Card; 2],
        rng: &mut Rng,
    ) -> Action {
        let probs = self
            .solved(state, combo_index(hole[0], hole[1]))
            .unwrap_or_else(|| strategy_or_call(self.policy, self.game.info_key(state, seat), legal));
        legal[rng.pick(&probs)]
    }
}

/// One hand with LBR in `lbr_seat`; returns what LBR won, in big blinds.
#[allow(clippy::too_many_arguments)]
fn play<P: Policy>(
    game: &Holdem,
    policy: &P,
    combos: &[[Card; 2]],
    holes: [[Card; 2]; 2],
    board: &[Card; 5],
    lbr_seat: usize,
    options: &LbrOptions,
    rng: &mut Rng,
) -> f64 {
    let me = holes[lbr_seat];
    let them = 1 - lbr_seat;
    let shown = |street: usize| match street {
        0 => 0,
        1 => 3,
        2 => 4,
        _ => 5,
    };
    // LBR's view of the strategy's hands: none that share a card with LBR's.
    let mut range: Vec<f64> =
        combos.iter().map(|h| if h.contains(&me[0]) || h.contains(&me[1]) { 0.0 } else { 1.0 }).collect();
    // The public ranges the strategy's re-solver starts from: each seat's hands as the
    // blueprint would have played them, using nobody's private cards.
    let mut public: [Vec<f64>; 2] = [vec![1.0; combos.len()], vec![1.0; combos.len()]];
    let mut strategy = Strategy { game, policy, flop: None, turn: None, river: None };
    let follow_ranges =
        options.resolve_iterations > 0 || options.turn_iterations > 0 || options.flop.iterations > 0;
    let mut state = game.deal(holes, board);
    let mut street = usize::MAX;
    let mut buckets: Vec<u16> = Vec::new();
    loop {
        let player = match game.turn(&state) {
            Turn::Terminal => return game.payoff(&state, lbr_seat),
            Turn::Chance => unreachable!("dealt at the start"),
            Turn::Player(p) => p,
        };
        if state.street() != street {
            street = state.street();
            let visible = &board[..shown(street)];
            let [first, second] = &mut public;
            for weights in [&mut range, first, second] {
                for (weight, hand) in weights.iter_mut().zip(combos) {
                    if visible.contains(&hand[0]) || visible.contains(&hand[1]) {
                        *weight = 0.0;
                    }
                }
            }
            buckets = game.bucketer().range_buckets(visible);
            if street == 1 && options.flop.iterations > 0 {
                let ranges: [&[f64]; 2] = [&public[0], &public[1]];
                let three = [board[0], board[1], board[2]];
                strategy.flop = Some(flop::solve(game, policy, &state, &three, ranges, them, &options.flop));
            }
            if street == 2 && options.turn_iterations > 0 {
                let ranges: [&[f64]; 2] = [&public[0], &public[1]];
                let four = [board[0], board[1], board[2], board[3]];
                strategy.turn = Some(if options.safe_turn {
                    turn::solve_safe(
                        game,
                        policy,
                        &state,
                        &four,
                        ranges,
                        options.turn_iterations,
                        1,
                        lbr_seat,
                        Safety::Maxmargin,
                        options.turn_net.as_deref(),
                    )
                } else if let Some(net) = &options.turn_net {
                    turn::solve_net(game, &state, &four, ranges, options.turn_iterations, 1, net)
                } else {
                    turn::solve(game, &state, &four, ranges, options.turn_iterations, 1)
                });
            }
            if street == 3 && options.resolve_iterations > 0 {
                let ranges: [&[f64]; 2] = [&public[0], &public[1]];
                strategy.river =
                    Some(resolve::solve(game, &state, board, ranges, options.resolve_iterations));
            }
        }
        let legal = game.legal_actions(&state);
        let choice = if player != lbr_seat {
            let action = strategy.act(&state, &legal, player, holes[player], rng);
            let choice = legal.iter().position(|a| *a == action).expect("a legal action");
            let chance = strategy.chance_per_hand(&state, &legal, choice, &buckets, &range);
            for (w, c) in range.iter_mut().zip(&chance) {
                *w *= c;
            }
            choice
        } else if options.streets[street] {
            let action =
                best_action(&strategy, &state, &legal, me, &board[..shown(street)], &buckets, &range, rng);
            legal.iter().position(|a| *a == action).expect("a legal action")
        } else {
            let probs = strategy_or_call(policy, game.info_key(&state, player), &legal);
            rng.pick(&probs)
        };
        // Before the river, keep both public ranges up to date with the strategy's play (the
        // blueprint's, or the turn solution's).
        if street < 3 && follow_ranges {
            let chance = strategy.chance_per_hand(&state, &legal, choice, &buckets, &public[player]);
            let floor = if player == them { 0.0 } else { OPPONENT_FLOOR };
            for (w, c) in public[player].iter_mut().zip(&chance) {
                *w *= c.max(floor);
            }
        }
        state = game.apply(&state, legal[choice]);
    }
}

#[allow(clippy::too_many_arguments)]
fn best_action<P: Policy>(
    strategy: &Strategy<P>,
    state: &HoldemState,
    legal: &[Action],
    me: [Card; 2],
    visible: &[Card],
    buckets: &[u16],
    range: &[f64],
    rng: &mut Rng,
) -> Action {
    let game = strategy.game;
    let wins = win_chances(me, visible, range, rng);
    let me_seat = match game.turn(state) {
        Turn::Player(p) => p,
        _ => unreachable!(),
    };
    let pot = state.pot() as f64;
    let call = state.to_call(me_seat) as f64;
    let total: f64 = range.iter().sum();
    if total <= 0.0 {
        // The strategy reached here with zero probability; just call.
        return super::game::CALL;
    }
    let win = range.iter().zip(&wins).map(|(w, e)| w * e).sum::<f64>() / total;

    let mut best = (f64::NEG_INFINITY, super::game::CALL);
    for &action in legal {
        let value = match action {
            FOLD => 0.0,
            super::game::CALL => win * (pot + call) - call,
            _ => {
                let after = game.apply(state, action);
                let put_in = (after.street_bet(me_seat) - state.street_bet(me_seat)) as f64;
                let answers = game.legal_actions(&after);
                let folds = match answers.iter().position(|a| *a == FOLD) {
                    Some(fold_at) => strategy.chance_per_hand(&after, &answers, fold_at, buckets, range),
                    None => vec![0.0; range.len()],
                };
                let (mut fold_weight, mut call_weight, mut call_wins) = (0.0, 0.0, 0.0);
                for ((w, f), e) in range.iter().zip(&folds).zip(&wins) {
                    if *w > 0.0 {
                        fold_weight += w * f;
                        call_weight += w * (1.0 - f);
                        call_wins += w * (1.0 - f) * e;
                    }
                }
                let fold_chance = fold_weight / total;
                let win_when_called = if call_weight > 0.0 { call_wins / call_weight } else { 0.0 };
                fold_chance * pot
                    + (1.0 - fold_chance) * (win_when_called * (pot + 2.0 * put_in - call) - put_in)
            }
        };
        if value > best.0 + 1e-9 {
            best = (value, action);
        }
    }
    best.1
}

/// For every opponent hand (by `combo_index`), the chance LBR's hand beats it at showdown, ties
/// counting half, over the board cards still to come. Hands with zero weight are skipped.
fn win_chances(me: [Card; 2], visible: &[Card], range: &[f64], rng: &mut Rng) -> Vec<f64> {
    let combos = all_combos();
    let mut used = 1u64 << me[0] | 1 << me[1];
    for &c in visible {
        used |= 1 << c;
    }
    let runouts: Vec<Vec<Card>> = match visible.len() {
        5 => vec![vec![]],
        4 => (0..52u8).filter(|c| used & (1 << c) == 0).map(|c| vec![c]).collect(),
        n => {
            let needed = 5 - n;
            let samples = RUNOUTS[if n == 0 { 0 } else { 1 }];
            (0..samples)
                .map(|_| {
                    let mut taken = used;
                    (0..needed)
                        .map(|_| loop {
                            let c = (rng.next_u64() % 52) as Card;
                            if taken & (1 << c) == 0 {
                                taken |= 1 << c;
                                break c;
                            }
                        })
                        .collect()
                })
                .collect()
        }
    };
    let mut points = vec![0.0f64; 1326];
    let mut counted = vec![0u32; 1326];
    let mut seven = [0u8; 7];
    for runout in &runouts {
        let mut full = visible.to_vec();
        full.extend_from_slice(runout);
        let board_mask = full.iter().fold(0u64, |m, c| m | 1 << c);
        seven[2..].copy_from_slice(&full);
        seven[0] = me[0];
        seven[1] = me[1];
        let mine = score(&seven);
        for (index, hand) in combos.iter().enumerate() {
            if range[index] == 0.0 || board_mask & (1 << hand[0] | 1 << hand[1]) != 0 {
                continue;
            }
            seven[0] = hand[0];
            seven[1] = hand[1];
            let theirs = score(&seven);
            points[index] += match mine.cmp(&theirs) {
                std::cmp::Ordering::Greater => 1.0,
                std::cmp::Ordering::Equal => 0.5,
                std::cmp::Ordering::Less => 0.0,
            };
            counted[index] += 1;
        }
    }
    points.iter().zip(&counted).map(|(p, n)| if *n > 0 { p / *n as f64 } else { 0.0 }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::holdem::eval::parse;

    #[test]
    fn aces_beat_a_uniform_range_most_of_the_time() {
        let me = parse("As Ah");
        let range: Vec<f64> = all_combos()
            .iter()
            .map(|h| if h.contains(&me[0]) || h.contains(&me[1]) { 0.0 } else { 1.0 })
            .collect();
        let wins = win_chances([me[0], me[1]], &[], &range, &mut Rng::new(1));
        let total: f64 = range.iter().sum();
        let average = range.iter().zip(&wins).map(|(w, e)| w * e).sum::<f64>() / total;
        assert!((average - 0.85).abs() < 0.03, "aces win {average}");
        assert_eq!(wins[combo_index(me[0], me[1])], 0.0);
    }
}
