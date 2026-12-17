//! Training data for a river value network, as DeepStack (Moravčík et al., 2017) trained its
//! turn network: random situations at the end of the turn's betting, each solved to the end of the
//! hand, and each hand's value under the solution recorded.
//!
//! A situation is a random four-card board, a pot from a random path through the betting tree,
//! and a random range for each player, made the way DeepStack made them: hands sorted by strength,
//! the weight split at random between the weaker and the stronger half, and so on down to single
//! hands. The river is solved for every river card (`turn::solve_river_deal`), every hand kept.
//!
//! What a network sees and predicts is by bucket (the abstraction's turn buckets on this board):
//! each player's share of range weight in each bucket, and each player's value of each bucket,
//! the range-weighted average over its hands of the hand's expected winnings per unit of the
//! opponent's weight it can meet, as a fraction of the pot.

use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::thread;
use std::time::Instant;

use super::abstraction::{all_combos, deal};
use super::eval::{score, Card};
use super::game::{Holdem, HoldemState, BIG_BLIND, CALL, FOLD, RAISE};
use super::net::ValueNet;
use super::turn;
use crate::game::{Game, Turn};
use crate::rng::Rng;

/// How much likelier a random path is to check or call than to make any one raise.
const CALL_WEIGHT: f64 = 6.0;

/// The first bytes of a data file.
pub const MAGIC: &[u8; 8] = b"RVDATA01";

pub struct DataOptions {
    /// Situations `start..start + samples` are solved, so later runs can add to a data set.
    pub start: usize,
    pub samples: usize,
    /// Discounted-CFR iterations per situation.
    pub iterations: usize,
    pub threads: usize,
    pub seed: u64,
}

/// One solved situation.
pub struct Sample {
    pub index: usize,
    pub board: [Card; 4],
    /// The pot in big blinds.
    pub pot: f32,
    /// Each player's range weight by bucket, adding up to 1.
    pub range: [Vec<f32>; 2],
    /// Each player's value by bucket as a fraction of the pot; NaN for buckets with no hand on
    /// this board.
    pub value: [Vec<f32>; 2],
    /// |Σ range·value over both players and every bucket|: 0 for an exact solution of a zero-sum
    /// game, up to rounding, so a check on the data.
    pub zero_sum_error: f32,
}

/// Writes `options.samples` solved situations to `out`, using `game`'s tree and turn buckets.
pub fn generate(game: &Holdem, options: &DataOptions, out: &Path, log: impl Fn(&str) + Sync) -> io::Result<()> {
    let buckets = game.bucketer().sizes()[2];
    let mut file = BufWriter::new(File::create(out)?);
    file.write_all(MAGIC)?;
    file.write_all(&(buckets as u32).to_le_bytes())?;
    file.write_all(&game.tree().stack.to_le_bytes())?;
    let file = Mutex::new((file, 0usize, 0f64));
    let next = AtomicUsize::new(0);
    let started = Instant::now();
    let failed: Mutex<Option<io::Error>> = Mutex::new(None);
    let work = || loop {
        let i = next.fetch_add(1, Ordering::Relaxed);
        if i >= options.samples {
            break;
        }
        let sample = solve_sample(game, options.start + i, options);
        let mut guard = file.lock().unwrap();
        let (writer, done, error) = &mut *guard;
        if let Err(e) = write_sample(writer, &sample) {
            *failed.lock().unwrap() = Some(e);
            next.store(options.samples, Ordering::Relaxed);
            break;
        }
        *done += 1;
        *error += sample.zero_sum_error as f64;
        if *done % 100 == 0 || *done == options.samples {
            let seconds = started.elapsed().as_secs_f64();
            log(&format!(
                "{done} situations, {:.2} s each, zero-sum error {:.2e}",
                seconds / *done as f64,
                *error / *done as f64
            ));
        }
    };
    thread::scope(|scope| {
        for _ in 0..options.threads.max(1) {
            scope.spawn(&work);
        }
    });
    if let Some(e) = failed.into_inner().unwrap() {
        return Err(e);
    }
    file.into_inner().unwrap().0.flush()
}

fn write_sample(w: &mut impl Write, s: &Sample) -> io::Result<()> {
    w.write_all(&(s.index as u32).to_le_bytes())?;
    w.write_all(&s.pot.to_le_bytes())?;
    w.write_all(&s.board)?;
    for v in s.range.iter().chain(&s.value) {
        for x in v {
            w.write_all(&x.to_le_bytes())?;
        }
    }
    Ok(())
}

/// Situation number `index`: everything random in it comes from its own stream of the seed.
pub fn solve_sample(game: &Holdem, index: usize, options: &DataOptions) -> Sample {
    let mut rng = Rng::stream(options.seed, index as u64);
    let cards = deal(&mut rng, 4);
    let board = [cards[0], cards[1], cards[2], cards[3]];
    let state = river_state(game, &board, &mut rng);
    let order = by_strength(&board);
    let ranges: [Vec<f64>; 2] = std::array::from_fn(|_| random_range(&order, &mut rng));
    let solution =
        turn::solve_river_deal(game, &state, &board, [&ranges[0], &ranges[1]], options.iterations, 1);
    let values = solution.values([&ranges[0], &ranges[1]], &board);
    let pot = state.pot() as f32 / BIG_BLIND as f32;
    let combo_bucket = game.bucketer().range_buckets(&board);
    let buckets = game.bucketer().sizes()[2];
    let combos = all_combos();
    let used = board.iter().fold(0u64, |m, c| m | 1 << c);
    let live: Vec<usize> = (0..1326).filter(|&c| used & (1 << combos[c][0] | 1 << combos[c][1]) == 0).collect();
    let mut range = [vec![0f32; buckets], vec![0f32; buckets]];
    let mut value = [vec![f32::NAN; buckets], vec![f32::NAN; buckets]];
    for p in 0..2 {
        let total: f64 = live.iter().map(|&c| ranges[p][c]).sum();
        let opponent_total: f64 = live.iter().map(|&c| ranges[1 - p][c]).sum();
        let mut weighted = vec![0f64; buckets];
        let mut weight = vec![0f64; buckets];
        let mut plain = vec![0f64; buckets];
        let mut count = vec![0usize; buckets];
        for &c in &live {
            let b = combo_bucket[c] as usize;
            let v = values[p][c] as f64;
            // Per unit of the opponent's whole weight (not just the hands it can meet), so that
            // Σ range·value over both players is 0 by bucket as well as by hand.
            let per_unit = v / opponent_total / pot as f64;
            weighted[b] += ranges[p][c] * per_unit;
            weight[b] += ranges[p][c];
            plain[b] += per_unit;
            count[b] += 1;
        }
        for b in 0..buckets {
            if count[b] > 0 {
                range[p][b] = (weight[b] / total) as f32;
                value[p][b] =
                    if weight[b] > 0.0 { weighted[b] / weight[b] } else { plain[b] / count[b] as f64 } as f32;
            }
        }
    }
    let zero_sum: f64 = (0..2)
        .flat_map(|p| (0..buckets).map(move |b| (p, b)))
        .filter(|&(p, b)| range[p][b] > 0.0)
        .map(|(p, b)| range[p][b] as f64 * value[p][b] as f64)
        .sum();
    let zero_sum_error = zero_sum.abs() as f32;
    Sample { index, board, pot, range, value, zero_sum_error }
}

/// For each live hand, the opponent's weight on the live hands that share no card with it.
#[cfg(test)]
fn compatible_weight(combos: &[[Card; 2]], live: &[usize], opponent: &[f64]) -> Vec<f64> {
    let total: f64 = live.iter().map(|&c| opponent[c]).sum();
    let mut per_card = [0f64; 52];
    for &c in live {
        per_card[combos[c][0] as usize] += opponent[c];
        per_card[combos[c][1] as usize] += opponent[c];
    }
    let mut out = vec![0f64; 1326];
    for &c in live {
        let [a, b] = combos[c];
        out[c] = total - per_card[a as usize] - per_card[b as usize] + opponent[c];
    }
    out
}

/// A state at the end of the turn's betting, reached by a random path through the tree that
/// mostly calls, never folds and never moves all-in. The cards dealt to it do not matter: the
/// subgame is solved for every hand.
pub fn river_state(game: &Holdem, board: &[Card; 4], rng: &mut Rng) -> HoldemState {
    betting_state(game, board, rng, 3)
}

/// As `river_state`, ending where `street` (2 the turn, 3 the river) begins.
fn betting_state(game: &Holdem, board: &[Card; 4], rng: &mut Rng, street: usize) -> HoldemState {
    let used = board.iter().fold(0u64, |m, c| m | 1 << c);
    let free: Vec<Card> = (0..52u8).filter(|c| used & (1 << c) == 0).collect();
    let five = [board[0], board[1], board[2], board[3], free[4]];
    loop {
        let mut state = game.deal([[free[0], free[1]], [free[2], free[3]]], &five);
        while state.street() < street {
            match game.turn(&state) {
                Turn::Player(_) => {
                    let legal = game.legal_actions(&state);
                    let mut weights: Vec<f64> = legal
                        .iter()
                        .map(|&a| match a {
                            FOLD => 0.0,
                            CALL => CALL_WEIGHT,
                            a if a >= RAISE => 1.0,
                            _ => 0.0,
                        })
                        .collect();
                    let total: f64 = weights.iter().sum();
                    weights.iter_mut().for_each(|w| *w /= total);
                    state = game.apply(&state, legal[rng.pick(&weights)]);
                }
                _ => break,
            }
        }
        if state.street() == street && matches!(game.turn(&state), Turn::Player(_)) {
            return state;
        }
    }
}

/// The live hands on a turn board from weakest to strongest: by their average share of hands they
/// beat (ties counting half) over the river cards they can meet.
pub fn by_strength(board: &[Card; 4]) -> Vec<usize> {
    let combos = all_combos();
    let used = board.iter().fold(0u64, |m, c| m | 1 << c);
    let live: Vec<usize> = (0..1326).filter(|&c| used & (1 << combos[c][0] | 1 << combos[c][1]) == 0).collect();
    let mut strength = vec![0f64; 1326];
    let mut met = vec![0u32; 1326];
    for river in (0..52u8).filter(|c| used & (1 << c) == 0) {
        let mut scored: Vec<(u32, usize)> = live
            .iter()
            .filter(|&&c| combos[c][0] != river && combos[c][1] != river)
            .map(|&c| {
                let [a, b] = combos[c];
                (score(&[a, b, board[0], board[1], board[2], board[3], river]), c)
            })
            .collect();
        scored.sort_unstable();
        let m = scored.len() as f64;
        let mut start = 0;
        while start < scored.len() {
            let mut end = start;
            while end < scored.len() && scored[end].0 == scored[start].0 {
                end += 1;
            }
            let share = (start as f64 + (end - start - 1) as f64 / 2.0) / m;
            for &(_, c) in &scored[start..end] {
                strength[c] += share;
                met[c] += 1;
            }
            start = end;
        }
    }
    let mut order = live;
    order.sort_by(|&a, &b| (strength[a] / met[a] as f64).total_cmp(&(strength[b] / met[b] as f64)));
    order
}

/// DeepStack's random range: weight 1 over hands sorted by strength, split uniformly at random
/// between the weaker and the stronger half, and each half's share likewise, down to single hands.
pub fn random_range(order: &[usize], rng: &mut Rng) -> Vec<f64> {
    fn split(hands: &[usize], mass: f64, rng: &mut Rng, out: &mut [f64]) {
        if hands.len() == 1 {
            out[hands[0]] = mass;
            return;
        }
        let low = rng.next_f64() * mass;
        let (weak, strong) = hands.split_at(hands.len() / 2);
        split(weak, low, rng, out);
        split(strong, mass - low, rng, out);
    }
    let mut out = vec![0f64; 1326];
    split(order, 1.0, rng, &mut out);
    out
}

/// The first bytes of a range-features file (`range_features`).
pub const FEATURES_MAGIC: &[u8; 8] = b"RVFEAT01";

/// Situation `index`'s pot (bb) and each player's range by strength band: the share of the
/// player's weight on the live hands whose rank by strength (`by_strength`) falls in each of
/// `bands` equal bands, weakest first. Rebuilt from the seed exactly as `solve_sample` makes
/// the situation, without solving it: a finer view of the ranges than the buckets give.
pub fn range_features(game: &Holdem, index: usize, seed: u64, bands: usize) -> (f32, [Vec<f32>; 2]) {
    let mut rng = Rng::stream(seed, index as u64);
    let cards = deal(&mut rng, 4);
    let board = [cards[0], cards[1], cards[2], cards[3]];
    let state = river_state(game, &board, &mut rng);
    let order = by_strength(&board);
    let ranges: [Vec<f64>; 2] = std::array::from_fn(|_| random_range(&order, &mut rng));
    let features = std::array::from_fn(|p| {
        let total: f64 = order.iter().map(|&c| ranges[p][c]).sum();
        let mut out = vec![0f32; bands];
        for (rank, &c) in order.iter().enumerate() {
            out[rank * bands / order.len()] += (ranges[p][c] / total) as f32;
        }
        out
    });
    (state.pot() as f32 / BIG_BLIND as f32, features)
}

/// Writes `range_features` for situations `start..start + samples` to `out`: the header, u32
/// bands, then per situation u32 index, f32 pot and f32 bands for each player.
pub fn write_features(
    game: &Holdem,
    start: usize,
    samples: usize,
    seed: u64,
    bands: usize,
    threads: usize,
    out: &Path,
) -> io::Result<()> {
    let results: Vec<Mutex<Option<(f32, [Vec<f32>; 2])>>> = (0..samples).map(|_| Mutex::new(None)).collect();
    let next = AtomicUsize::new(0);
    thread::scope(|scope| {
        for _ in 0..threads.max(1) {
            scope.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= samples {
                    break;
                }
                *results[i].lock().unwrap() = Some(range_features(game, start + i, seed, bands));
            });
        }
    });
    let mut w = BufWriter::new(File::create(out)?);
    w.write_all(FEATURES_MAGIC)?;
    w.write_all(&(bands as u32).to_le_bytes())?;
    for (i, r) in results.into_iter().enumerate() {
        let (pot, f) = r.into_inner().unwrap().unwrap();
        w.write_all(&((start + i) as u32).to_le_bytes())?;
        w.write_all(&pot.to_le_bytes())?;
        for v in f.iter().flatten() {
            w.write_all(&v.to_le_bytes())?;
        }
    }
    w.flush()
}

/// How close a turn search with a river network comes to one that solves every river card.
pub struct TurnCheck {
    pub pot: f32,
    /// The range-weighted total variation distance between the first action's strategies of the
    /// network solve and of the exact solve with twice the iterations (the reference).
    pub net: f64,
    /// The same for the exact solve with as many iterations as the network solve: how far from the
    /// reference the solver's own convergence leaves it.
    pub exact: f64,
    pub net_seconds: f64,
    pub exact_seconds: f64,
}

/// A random situation at the start of the turn (as for the data: a mostly-calling path, DeepStack
/// ranges), solved three ways: exact with `iterations` and with twice that, and with `net`.
pub fn check_turn(
    game: &Holdem,
    net: &ValueNet,
    index: usize,
    seed: u64,
    iterations: usize,
    threads: usize,
) -> TurnCheck {
    assert_eq!(net.buckets, game.bucketer().sizes()[2], "the network is for another abstraction");
    let mut rng = Rng::stream(seed, index as u64);
    let cards = deal(&mut rng, 4);
    let board = [cards[0], cards[1], cards[2], cards[3]];
    let root = betting_state(game, &board, &mut rng, 2);
    let order = by_strength(&board);
    let ranges: [Vec<f64>; 2] = std::array::from_fn(|_| random_range(&order, &mut rng));
    let r = [&ranges[0][..], &ranges[1][..]];
    let started = Instant::now();
    let exact = turn::solve(game, &root, &board, r, iterations, threads);
    let exact_seconds = started.elapsed().as_secs_f64();
    let reference = turn::solve(game, &root, &board, r, 2 * iterations, threads);
    let started = Instant::now();
    let with_net = turn::solve_net(game, &root, &board, r, iterations, threads, net);
    let net_seconds = started.elapsed().as_secs_f64();
    let Turn::Player(p) = game.turn(&root) else { unreachable!() };
    let distance = |s: &turn::TurnSolution| -> f64 {
        let (mut sum, mut weight) = (0.0, 0.0);
        for c in 0..1326 {
            let w = ranges[p][c];
            let (Some(a), Some(b)) = (s.probs(game, &root, c), reference.probs(game, &root, c)) else {
                continue;
            };
            sum += w * 0.5 * a.iter().zip(&b).map(|(x, y)| (x - y).abs()).sum::<f64>();
            weight += w;
        }
        sum / weight
    };
    TurnCheck {
        pot: root.pot() as f32 / BIG_BLIND as f32,
        net: distance(&with_net),
        exact: distance(&exact),
        net_seconds,
        exact_seconds,
    }
}

/// One way of solving a turn: river cards visited an iteration (48 is all of them, 0 is none: a
/// value network values the river), iterations.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolvePlan {
    pub rivers: usize,
    pub iterations: usize,
}

/// How a plan did on one situation.
pub struct PlanResult {
    pub seconds: f64,
    /// What a best response wins from the solution inside the subgame, as a share of the pot.
    pub exploitability: f64,
    /// Range-weighted distance of the first action's strategy from the reference's.
    pub distance: f64,
}

/// Solves situation `index` of `check_turn` exactly with `reference` iterations, then by each
/// plan. Returns the pot (bb), the reference's exploitability (share of the pot) and the results.
pub fn check_sampling(
    game: &Holdem,
    index: usize,
    seed: u64,
    reference: usize,
    plans: &[SolvePlan],
    net: Option<&ValueNet>,
    threads: usize,
) -> (f64, f64, Vec<PlanResult>) {
    let mut rng = Rng::stream(seed, index as u64);
    let cards = deal(&mut rng, 4);
    let board = [cards[0], cards[1], cards[2], cards[3]];
    let root = betting_state(game, &board, &mut rng, 2);
    let order = by_strength(&board);
    let ranges: [Vec<f64>; 2] = std::array::from_fn(|_| random_range(&order, &mut rng));
    let r = [&ranges[0][..], &ranges[1][..]];
    let pot = root.pot() as f64 / BIG_BLIND as f64;
    let Turn::Player(p) = game.turn(&root) else { unreachable!() };
    let first_action =
        |s: &turn::TurnSolution| -> Vec<Option<Vec<f64>>> { (0..1326).map(|c| s.probs(game, &root, c)).collect() };
    let (truth, floor) = {
        let s = turn::solve(game, &root, &board, r, reference, threads);
        (first_action(&s), s.exploitability(r, &board) / pot)
    };
    let results = plans
        .iter()
        .enumerate()
        .map(|(k, plan)| {
            let started = Instant::now();
            let s = if plan.rivers == 0 {
                let net = net.expect("a plan without rivers needs a network");
                turn::solve_net(game, &root, &board, r, plan.iterations, threads, net)
            } else if plan.rivers == 48 {
                turn::solve(game, &root, &board, r, plan.iterations, threads)
            } else {
                let sampling = turn::RiverSampling {
                    per_iteration: plan.rivers,
                    seed: seed ^ ((index as u64) << 20 | (k as u64) << 8),
                };
                turn::solve_sampled(game, &root, &board, r, plan.iterations, threads, sampling)
            };
            let seconds = started.elapsed().as_secs_f64();
            let (mut sum, mut weight) = (0.0, 0.0);
            for (c, (a, b)) in first_action(&s).iter().zip(&truth).enumerate() {
                if let (Some(a), Some(b)) = (a, b) {
                    sum += ranges[p][c] * 0.5 * a.iter().zip(b).map(|(x, y)| (x - y).abs()).sum::<f64>();
                    weight += ranges[p][c];
                }
            }
            // A network's solution has no river to evaluate.
            let exploitability = if plan.rivers == 0 { f64::NAN } else { s.exploitability(r, &board) / pot };
            PlanResult { seconds, exploitability, distance: sum / weight }
        })
        .collect();
    (pot, floor, results)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::holdem::abstraction::CategoryBuckets;
    use crate::holdem::game::DEEP;
    use std::sync::Arc;

    #[test]
    fn a_solved_situation_is_zero_sum_and_its_ranges_add_up() {
        let game = Holdem::with_tree(Arc::new(CategoryBuckets), DEEP);
        let options = DataOptions { start: 0, samples: 1, iterations: 200, threads: 1, seed: 3 };
        let s = solve_sample(&game, 0, &options);
        for p in 0..2 {
            let total: f32 = s.range[p].iter().sum();
            assert!((total - 1.0).abs() < 1e-4, "range adds to {total}");
        }
        assert!(s.zero_sum_error < 1e-3, "zero-sum error {}", s.zero_sum_error);
        assert!(s.pot >= 2.0);
        // Values are finite where a bucket has hands, and within what can be won or lost.
        let stack = DEEP.stack as f32 / BIG_BLIND as f32;
        for v in s.value.iter().flatten().filter(|v| !v.is_nan()) {
            assert!(v.abs() <= stack * 2.0 / s.pot + 1.0, "value {v}");
        }
    }

    #[test]
    fn random_paths_reach_many_pot_sizes() {
        let game = Holdem::with_tree(Arc::new(CategoryBuckets), DEEP);
        let mut rng = Rng::new(5);
        let pots: std::collections::BTreeSet<u32> =
            (0..200).map(|_| river_state(&game, &[0, 13, 26, 40], &mut rng).pot()).collect();
        assert!(pots.len() > 20, "only {} pot sizes", pots.len());
        assert!(pots.iter().any(|&p| p == 2 * BIG_BLIND));
    }

    #[test]
    fn random_ranges_put_all_weight_on_live_hands() {
        let board = [0, 13, 26, 40];
        let order = by_strength(&board);
        assert_eq!(order.len(), 1326 - 4 * 51 + 6);
        let r = random_range(&order, &mut Rng::new(1));
        assert!((r.iter().sum::<f64>() - 1.0).abs() < 1e-9);
        let combos = all_combos();
        for (c, w) in r.iter().enumerate() {
            if combos[c].iter().any(|x| board.contains(x)) {
                assert_eq!(*w, 0.0);
            }
        }
    }

    /// How close fewer iterations come to a long solve, to choose the data's iterations.
    #[test]
    #[ignore]
    fn print_accuracy_by_iterations() {
        let game = Holdem::with_tree(Arc::new(CategoryBuckets), DEEP);
        for index in 0..4 {
            let mut rng = Rng::stream(9, index);
            let cards = deal(&mut rng, 4);
            let board = [cards[0], cards[1], cards[2], cards[3]];
            let state = river_state(&game, &board, &mut rng);
            let order = by_strength(&board);
            let ranges: [Vec<f64>; 2] = std::array::from_fn(|_| random_range(&order, &mut rng));
            let r = [&ranges[0][..], &ranges[1][..]];
            let pot = state.pot() as f64 / BIG_BLIND as f64;
            let reference = turn::solve_river_deal(&game, &state, &board, r, 2000, 12).values(r, &board);
            for iterations in [100, 200, 300, 500, 1000] {
                let solution = turn::solve_river_deal(&game, &state, &board, r, iterations, 12);
                let values = solution.values(r, &board);
                // Range-weighted mean absolute difference per unit of opponent weight, in pots.
                let combos = all_combos();
                let used = board.iter().fold(0u64, |m, c| m | 1 << c);
                let live: Vec<usize> =
                    (0..1326).filter(|&c| used & (1 << combos[c][0] | 1 << combos[c][1]) == 0).collect();
                let mut diff = 0.0;
                for p in 0..2 {
                    let compatible = compatible_weight(&combos, &live, &ranges[1 - p]);
                    for &c in &live {
                        if compatible[c] > 0.0 {
                            diff += ranges[p][c] * ((values[p][c] - reference[p][c]) as f64).abs() / compatible[c];
                        }
                    }
                }
                let exploit = solution.exploitability(r, &board);
                println!(
                    "situation {index} pot {pot:.1} bb, {iterations} iterations: exploitability {:.4} pots, value error {:.4} pots",
                    exploit / pot,
                    diff / 2.0 / pot
                );
            }
        }
    }

    #[test]
    #[ignore]
    fn print_pot_sizes() {
        let game = Holdem::with_tree(Arc::new(CategoryBuckets), DEEP);
        let mut rng = Rng::new(5);
        let mut pots: Vec<f64> =
            (0..2000).map(|_| river_state(&game, &[0, 13, 26, 40], &mut rng).pot() as f64 / BIG_BLIND as f64).collect();
        pots.sort_by(f64::total_cmp);
        for q in [0.1, 0.25, 0.5, 0.75, 0.9, 0.99] {
            println!("pot quantile {q}: {:.1} bb", pots[(q * pots.len() as f64) as usize]);
        }
    }
}
