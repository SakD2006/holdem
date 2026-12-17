//! Heads-up Hold'em as a trainer game: the rules hold over many random hands, and a short
//! training run already beats players who ignore their cards.

use std::sync::Arc;

use holdem_trainer::game::{Game, Turn};
use holdem_trainer::holdem::abstraction::CategoryBuckets;
use holdem_trainer::holdem::game::{Holdem, Tree, ALL_IN, BIG_BLIND, CALL, DEEP, FOLD, RAISE, SHALLOW};
use holdem_trainer::holdem::play::{duel, CallingStation, RandomAgent, TableAgent};
use holdem_trainer::rng::Rng;
use holdem_trainer::solver::mccfr::ExternalSampling;
use holdem_trainer::solver::parallel::{Blueprint, ParallelMccfr, MAX_ACTIONS};
use holdem_trainer::solver::Solver;

fn game() -> Holdem {
    Holdem::new(Arc::new(CategoryBuckets))
}

#[test]
fn random_hands_follow_the_rules() {
    for tree in [SHALLOW, DEEP] {
        random_hands_follow_the_rules_on(tree);
    }
}

fn random_hands_follow_the_rules_on(tree: Tree) {
    let game = Holdem::with_tree(Arc::new(CategoryBuckets), tree);
    let mut rng = Rng::new(9);
    for _ in 0..20_000 {
        let mut state = game.apply(&game.root(), rng.next_u64() as usize);
        let mut decisions = 0;
        loop {
            match game.turn(&state) {
                Turn::Terminal => break,
                Turn::Chance => panic!("only one deal per hand"),
                Turn::Player(_) => {
                    let legal = game.legal_actions(&state);
                    assert!(legal.contains(&CALL));
                    let mut unique = legal.to_vec();
                    unique.sort_unstable();
                    unique.dedup();
                    assert_eq!(unique.len(), legal.len(), "no action twice: {legal:?}");
                    assert!(legal.len() <= MAX_ACTIONS, "{} actions fit a table slot: {legal:?}", tree.name);
                    // Raises come in increasing size, all below all-in.
                    let tos: Vec<u32> =
                        legal.iter().filter(|&&a| a >= RAISE).map(|&a| state.raise_to(a).unwrap()).collect();
                    assert!(tos.windows(2).all(|w| w[0] < w[1]), "raises in order: {tos:?}");
                    if let Some(all_in) = legal.iter().find(|&&a| a == ALL_IN) {
                        let top = state.raise_to(*all_in).unwrap();
                        assert!(tos.iter().all(|&t| t < top));
                    }
                    let action = legal[(rng.next_u64() % legal.len() as u64) as usize];
                    state = game.apply(&state, action);
                    decisions += 1;
                    assert!(decisions < 60, "hand never ended");
                }
            }
        }
        let (a, b) = (game.payoff(&state, 0), game.payoff(&state, 1));
        assert_eq!(a + b, 0.0, "chips are conserved");
        assert!(a.abs() <= (tree.stack / BIG_BLIND) as f64, "nobody wins more than a stack");
        assert!(state.committed(0) <= tree.stack && state.committed(1) <= tree.stack);
    }
}

#[test]
fn folding_is_offered_only_against_a_bet() {
    let game = game();
    let state = game.apply(&game.root(), 1);
    // The small blind faces the big blind: may fold.
    assert!(game.legal_actions(&state).contains(&FOLD));
    // Small blind calls; the big blind can check, so it may not fold.
    let state = game.apply(&state, CALL);
    assert!(!game.legal_actions(&state).contains(&FOLD));
}

#[test]
fn all_in_and_call_goes_to_showdown_for_whole_stacks() {
    let game = game();
    let state = game.apply(&game.root(), 7);
    let state = game.apply(&state, ALL_IN);
    let state = game.apply(&state, CALL);
    assert_eq!(game.turn(&state), Turn::Terminal);
    let won = game.payoff(&state, 0);
    assert!(won == 0.0 || won.abs() == 100.0);
}

#[test]
fn a_short_training_run_beats_players_who_ignore_their_cards() {
    let mut solver = ExternalSampling::new(game(), 5, true, false);
    while solver.iterations() < 200_000 {
        solver.iterate();
    }
    let trained = TableAgent(solver.table());
    let game = game();
    let against_calls = duel(&game, &trained, &CallingStation, 20_000, 11);
    let against_random = duel(&game, &trained, &RandomAgent, 20_000, 12);
    assert!(against_calls.bb_per_100 - against_calls.margin > 0.0, "{against_calls:?}");
    assert!(against_random.bb_per_100 - against_random.margin > 0.0, "{against_random:?}");
}

#[test]
fn local_best_response_crushes_strategies_that_ignore_their_cards() {
    use holdem_trainer::holdem::lbr::{local_best_response, LbrOptions};
    use holdem_trainer::solver::{Table, Uniform};
    let game = game();
    let mut options = LbrOptions::new(1500, 3, 4);
    options.streets = [true; 4];
    // An empty table never trained anywhere, so it checks and calls every time.
    let against_calls = local_best_response(&game, &Table::new(false), &options);
    let against_random = local_best_response(&game, &Uniform, &options);
    assert!(against_calls.bb_per_100 - against_calls.margin > 50.0, "{against_calls:?}");
    assert!(against_random.bb_per_100 - against_random.margin > 50.0, "{against_random:?}");
}

#[test]
fn training_makes_a_strategy_harder_to_exploit() {
    use holdem_trainer::holdem::lbr::{local_best_response, LbrOptions};
    use holdem_trainer::solver::parallel::ParallelMccfr;
    use holdem_trainer::solver::Uniform;
    let mut solver = ParallelMccfr::new(game(), 20, 1, 50_000, 5); // one thread: the same every run
    solver.run_until(400_000);
    let game = game();
    let options = LbrOptions::new(6000, 4, 12);
    let trained = local_best_response(&game, solver.table(), &options);
    let random = local_best_response(&game, &Uniform, &options);
    // The difference must clear its own margin (the two margins combined), not just the two
    // intervals each other.
    let margin = (trained.margin.powi(2) + random.margin.powi(2)).sqrt();
    assert!(random.bb_per_100 - trained.bb_per_100 > margin, "{trained:?} vs {random:?}");
}

#[test]
fn lbr_that_never_deviates_breaks_even() {
    use holdem_trainer::holdem::lbr::{local_best_response, LbrOptions};
    use holdem_trainer::solver::Uniform;
    // Playing the strategy on every street is the strategy against itself: no edge.
    let mut options = LbrOptions::new(30_000, 5, 12);
    options.streets = [false; 4];
    let result = local_best_response(&game(), &Uniform, &options);
    assert!(result.bb_per_100.abs() < result.margin, "{result:?}");
}

#[test]
fn re_solving_the_river_leaves_less_to_win_there() {
    use holdem_trainer::holdem::lbr::{local_best_response, LbrOptions};
    use holdem_trainer::solver::parallel::ParallelMccfr;
    // Nine river buckets (hand categories) leak a lot on the river; solving it hand by hand
    // should leave LBR much less to win there.
    // One thread, so the strategy (and so the test) is the same every run.
    let mut solver = ParallelMccfr::new(game(), 20, 1, 50_000, 6);
    solver.run_until(600_000);
    let game = game();
    let mut options = LbrOptions::new(12_000, 7, 12);
    options.streets = [false, false, false, true];
    let buckets_only = local_best_response(&game, solver.table(), &options);
    options.resolve_iterations = 100;
    let re_solved = local_best_response(&game, solver.table(), &options);
    // The difference must exceed its own 95% margin (the two results are independent).
    let combined = (re_solved.margin.powi(2) + buckets_only.margin.powi(2)).sqrt();
    assert!(
        buckets_only.bb_per_100 - re_solved.bb_per_100 > combined,
        "buckets only {buckets_only:?}, re-solved {re_solved:?}"
    );
}

#[test]
fn the_shallow_tree_is_the_one_existing_blueprints_were_trained_on() {
    let game = game();
    assert_eq!(game.tree(), SHALLOW);
    let state = game.apply(&game.root(), 1);
    // Opens to 2 and 3 big blinds and to 5 (twice the pot), and all-in for 100 big blinds.
    assert_eq!(game.legal_actions(&state).to_vec(), vec![FOLD, CALL, RAISE, RAISE + 1, RAISE + 2, ALL_IN]);
    let tos: Vec<u32> = (0..3).map(|i| state.raise_to(RAISE + i).unwrap()).collect();
    assert_eq!(tos, vec![200, 300, 500]);
    assert_eq!(state.raise_to(ALL_IN), Some(10_000));
}

#[test]
fn the_deep_tree_has_four_opening_sizes_and_two_three_bets_at_200_big_blinds() {
    let game = Holdem::with_tree(Arc::new(CategoryBuckets), DEEP);
    let state = game.apply(&game.root(), 1);
    assert_eq!(game.legal_actions(&state).to_vec(), vec![FOLD, CALL, RAISE, RAISE + 1, RAISE + 2, RAISE + 3, ALL_IN]);
    let opens: Vec<u32> = (0..4).map(|i| state.raise_to(RAISE + i).unwrap()).collect();
    assert_eq!(opens, vec![200, 250, 300, 400]);
    assert_eq!(state.raise_to(ALL_IN), Some(20_000));
    // Against an open to 3 big blinds: re-raise to 9 or 12 (three or four times), or all-in.
    let facing = game.apply(&state, RAISE + 2);
    assert_eq!(game.legal_actions(&facing).to_vec(), vec![FOLD, CALL, RAISE, RAISE + 1, ALL_IN]);
    assert_eq!(facing.raise_to(RAISE), Some(900));
    assert_eq!(facing.raise_to(RAISE + 1), Some(1_200));
    // After the flop the sizes are the shallow tree's.
    let flop = game.apply(&game.apply(&facing, CALL), CALL);
    assert_eq!(flop.street(), 1);
    let flop = game.apply(&flop, CALL); // the big blind checks; the button may bet
    assert_eq!(game.legal_actions(&flop).to_vec(), vec![CALL, RAISE, RAISE + 1, RAISE + 2, ALL_IN]);
}

#[test]
fn the_same_betting_on_two_trees_gives_different_information_sets() {
    let shallow = game();
    let deep = Holdem::with_tree(Arc::new(CategoryBuckets), DEEP);
    let a = shallow.apply(&shallow.root(), 1);
    let b = deep.apply(&deep.root(), 1);
    assert_ne!(shallow.info_key(&a, 0), deep.info_key(&b, 0));
}

#[test]
fn a_saved_blueprint_remembers_its_tree() {
    let dir = std::env::temp_dir().join(format!("trainer-tree-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let deep = Holdem::with_tree(Arc::new(CategoryBuckets), DEEP);
    let mut solver = ParallelMccfr::new(deep, 18, 2, 1_000, 3);
    solver.run_until(2_000);
    let path = dir.join("deep.bin");
    let written = solver.table().save_strategy(&path, DEEP.id).unwrap();
    let blueprint = Blueprint::load(&path).unwrap();
    assert_eq!(blueprint.tree(), DEEP.id);
    assert_eq!(blueprint.len(), written);

    // A file in the old format: the shallow tree, six sums per entry.
    let old = dir.join("old.bin");
    let mut bytes = b"HOLDEMBP".to_vec();
    bytes.extend(1u64.to_le_bytes());
    bytes.extend(42u64.to_le_bytes());
    for x in [1f32, 2.0, 3.0, 0.0, 0.0, 4.0] {
        bytes.extend(x.to_le_bytes());
    }
    std::fs::write(&old, bytes).unwrap();
    let old = Blueprint::load(&old).unwrap();
    assert_eq!(old.tree(), SHALLOW.id);
    assert_eq!(old.len(), 1);
    std::fs::remove_dir_all(&dir).unwrap();
}
