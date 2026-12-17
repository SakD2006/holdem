//! `trainer`: runs a solver on a game and reports how close it gets to an equilibrium.
//!
//!   trainer solve --game leduc --algo dcfr --iterations 10000 [--points 40] [--seed 1]
//!                 [--csv runs/leduc-dcfr.csv] [--strategy runs/leduc-dcfr.txt]
//!   trainer info --game leduc
//!   trainer abstraction --out runs/abstraction-h200.bin [--buckets 200] [--method histogram|ehs2]
//!                       [--river strength|ochs] [--base FILE (keep its flop and turn)]
//!   trainer holdem --abstraction runs/abstraction-50.bin --iterations 1000000 [--points 6]
//!                  [--deals 20000] [--lbr-deals 5000] [--seed 1] [--threads N] [--table-bits 21]
//!                  [--epoch 100000] [--tree shallow|deep] [--save runs/blueprint.bin]
//!   trainer lbr --abstraction runs/abstraction-50.bin --blueprint runs/blueprint.bin [--deals 50000]
//!               [--by-street yes] [--resolve-river 200] [--resolve-turn 200]
//!
//! Hold'em progress is reported as winnings against an always-call player, and as what local
//! best response (LBR) wins against the strategy, in milli-big-blinds per hand (lower is better).
//!
//! Algorithms: cfr, cfr+, lcfr, dcfr (whole tree); mccfr, lmccfr (external sampling).

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Instant;

use holdem_trainer::game::Game;
use holdem_trainer::games::{Kuhn, Leduc};
use holdem_trainer::holdem::abstraction::{Abstraction, Bucketer, BuildOptions, CategoryBuckets};
use holdem_trainer::holdem::abstraction::{Method, RiverMethod, MAX_BUCKETS};
use holdem_trainer::holdem::game::{Holdem, Tree};
use holdem_trainer::holdem::lbr::{local_best_response, per_deal, summarize, LbrOptions};
use holdem_trainer::holdem::play::{duel, CallingStation, TableAgent};
use holdem_trainer::solver::best_response::{expected_values, exploitability};
use holdem_trainer::solver::cfr::{Cfr, Variant};
use holdem_trainer::solver::mccfr::ExternalSampling;
use holdem_trainer::solver::parallel::{Blueprint, ParallelMccfr};
use holdem_trainer::solver::{Solver, Uniform};

const USAGE: &str = "usage:
  trainer solve --game kuhn|leduc --algo cfr|cfr+|lcfr|dcfr|mccfr|lmccfr --iterations N
                [--points P] [--seed S] [--csv FILE] [--strategy FILE]
  trainer info --game kuhn|leduc
  trainer abstraction --out FILE [--buckets B] [--method histogram|ehs2] [--river strength|ochs]
                      [--base FILE] [--seed S]
  trainer holdem --abstraction FILE|categories --iterations N [--points P] [--deals D]
                 [--lbr-deals L] [--seed S] [--threads T] [--table-bits B] [--epoch E] [--save FILE]
  trainer lbr --abstraction FILE|categories --blueprint FILE [--deals D] [--seed S] [--threads T]
              [--by-street yes] [--streets flop,turn,river] [--resolve-river N] [--resolve-turn N]
              [--resolve-flop N] [--flop-continuations K] [--flop-rivers R] [--flop-batch B]
              [--safe-turn yes] [--turn-net FILE] [--per-deal FILE]
  trainer duel --abstraction FILE|categories --a FILE --b FILE [--deals D] [--seed S]
  trainer fixtures --out FILE   (examples the Java port in poker-ai must reproduce)
  trainer equity --in FILE --out FILE [--threads T]
                 (lines \"ours(2) theirs(2) board(0-5)\" -> exact equity before the flop and per street)
  trainer river-data --abstraction FILE --out FILE [--samples N] [--start I] [--iterations K]
              [--tree deep|shallow] [--threads T] [--seed S]
                 (solved situations at the end of the turn, to train a river value network)
  trainer river-features --abstraction FILE --out FILE [--samples N] [--start I] [--bands 100]
              [--tree deep|shallow] [--threads T] [--seed S]
                 (each river-data situation's ranges by strength band, rebuilt from the seed)
  trainer sample-check --abstraction FILE [--plans 48x100,12x400] [--reference 1000] [--samples N]
              [--net FILE] [--jobs J] [--threads T] [--tree deep|shallow] [--seed S]
                 (turn solves visiting some river cards an iteration, RIVERSxITERATIONS, against all 48;
                 0 rivers: the network values the river)
  trainer net-check --abstraction FILE --net FILE [--samples N] [--iterations K] [--tree deep|shallow]
              [--threads T] [--seed S]
                 (turn search with the river network against exact turn search, situation by situation)";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}\n\n{USAGE}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> Result<(), String> {
    let (command, rest) = args.split_first().ok_or("no command given")?;
    let options = parse_options(rest)?;
    if command == "abstraction" {
        return build_abstraction(&options);
    }
    if command == "holdem" {
        return train_holdem(&options);
    }
    if command == "lbr" {
        return measure_lbr(&options);
    }
    if command == "duel" {
        return duel_blueprints(&options);
    }
    if command == "equity" {
        return equities(&options);
    }
    if command == "river-data" {
        return river_data(&options);
    }
    if command == "river-features" {
        return river_features(&options);
    }
    if command == "sample-check" {
        return sample_check(&options);
    }
    if command == "net-check" {
        return net_check(&options);
    }
    if command == "fixtures" {
        let out = options.get("out").ok_or("--out is required")?;
        let mut file = create(out)?;
        file.write_all(holdem_trainer::fixtures::fixtures(number(&options, "seed", 1)?).as_bytes())
            .map_err(io)?;
        eprintln!("fixtures written to {out}");
        return Ok(());
    }
    let game = options.get("game").map(String::as_str).ok_or("--game is required")?;
    match (command.as_str(), game) {
        ("info", "kuhn") => info(|| Kuhn),
        ("info", "leduc") => info(|| Leduc),
        ("solve", "kuhn") => solve(|| Kuhn, &options),
        ("solve", "leduc") => solve(|| Leduc, &options),
        (_, "kuhn" | "leduc") => Err(format!("unknown command: {command}")),
        _ => Err(format!("unknown game: {game}")),
    }
}

/// Exact equities for a list of hands, one line in, one line out: the equity of the first two cards
/// against the next two before the flop and after each board card given.
fn equities(options: &HashMap<String, String>) -> Result<(), String> {
    use holdem_trainer::holdem::equity::by_street_all;
    use holdem_trainer::holdem::eval::parse;
    let input = options.get("in").ok_or("--in is required")?;
    let out = options.get("out").ok_or("--out is required")?;
    let text = fs::read_to_string(input).map_err(|e| format!("could not read {input}: {e}"))?;
    let mut hands = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let cards = parse(line);
        if cards.len() < 4 || cards.len() > 9 || (5..7).contains(&cards.len()) {
            return Err(format!("line {}: expected 4, 7, 8 or 9 cards", n + 1));
        }
        hands.push(([cards[0], cards[1]], [cards[2], cards[3]], cards[4..].to_vec()));
    }
    let cores = std::thread::available_parallelism().map_or(4, |n| n.get()) as u64;
    let started = Instant::now();
    let results = by_street_all(&hands, number(options, "threads", cores)? as usize);
    let mut file = BufWriter::new(create(out)?);
    for r in results {
        let line: Vec<String> = r.iter().map(|e| format!("{e:.9}")).collect();
        writeln!(file, "{}", line.join(" ")).map_err(io)?;
    }
    eprintln!("{} hands in {:.0}s, written to {out}", hands.len(), started.elapsed().as_secs_f64());
    Ok(())
}

fn river_data(options: &HashMap<String, String>) -> Result<(), String> {
    use holdem_trainer::holdem::value::{generate, DataOptions};
    let source = options.get("abstraction").ok_or("--abstraction is required")?;
    let out = options.get("out").ok_or("--out is required")?;
    let abstraction =
        Arc::new(Abstraction::load(Path::new(source)).map_err(|e| format!("could not read {source}: {e}"))?);
    let tree_name = options.get("tree").map_or("deep", String::as_str);
    let tree = Tree::by_name(tree_name).ok_or(format!("unknown tree {tree_name}: use shallow or deep"))?;
    let game = Holdem::with_tree(abstraction, tree);
    let cores = std::thread::available_parallelism().map_or(4, |n| n.get()) as u64;
    let data = DataOptions {
        start: number(options, "start", 0)? as usize,
        samples: number(options, "samples", 1000)? as usize,
        iterations: number(options, "iterations", 300)? as usize,
        threads: number(options, "threads", cores)? as usize,
        seed: number(options, "seed", 1)?,
    };
    let started = Instant::now();
    generate(&game, &data, Path::new(out), |line| eprintln!("{line}")).map_err(io)?;
    eprintln!("{} situations in {:.0}s, written to {out}", data.samples, started.elapsed().as_secs_f64());
    Ok(())
}

fn river_features(options: &HashMap<String, String>) -> Result<(), String> {
    let source = options.get("abstraction").ok_or("--abstraction is required")?;
    let out = options.get("out").ok_or("--out is required")?;
    let abstraction =
        Arc::new(Abstraction::load(Path::new(source)).map_err(|e| format!("could not read {source}: {e}"))?);
    let tree_name = options.get("tree").map_or("deep", String::as_str);
    let tree = Tree::by_name(tree_name).ok_or(format!("unknown tree {tree_name}: use shallow or deep"))?;
    let game = Holdem::with_tree(abstraction, tree);
    let cores = std::thread::available_parallelism().map_or(4, |n| n.get()) as u64;
    holdem_trainer::holdem::value::write_features(
        &game,
        number(options, "start", 0)? as usize,
        number(options, "samples", 1000)? as usize,
        number(options, "seed", 1)?,
        number(options, "bands", 100)? as usize,
        number(options, "threads", cores)? as usize,
        Path::new(out),
    )
    .map_err(io)
}

fn sample_check(options: &HashMap<String, String>) -> Result<(), String> {
    use holdem_trainer::holdem::value::{check_sampling, SolvePlan};
    let source = options.get("abstraction").ok_or("--abstraction is required")?;
    let abstraction =
        Arc::new(Abstraction::load(Path::new(source)).map_err(|e| format!("could not read {source}: {e}"))?);
    let tree_name = options.get("tree").map_or("deep", String::as_str);
    let tree = Tree::by_name(tree_name).ok_or(format!("unknown tree {tree_name}: use shallow or deep"))?;
    let game = Holdem::with_tree(abstraction, tree);
    let plans: Vec<SolvePlan> = options
        .get("plans")
        .map_or("48x100,12x400", String::as_str)
        .split(',')
        .map(|p| {
            let (r, i) = p.split_once('x')?;
            let plan = SolvePlan { rivers: r.parse().ok()?, iterations: i.parse().ok()? };
            ((plan.rivers == 0 || 48 % plan.rivers == 0) && plan.iterations > 0).then_some(plan)
        })
        .collect::<Option<_>>()
        .ok_or("--plans takes RIVERSxITERATIONS, with a divisor of 48 rivers")?;
    let net = match options.get("net") {
        Some(path) => Some(
            holdem_trainer::holdem::net::ValueNet::load(Path::new(path))
                .map_err(|e| format!("could not read {path}: {e}"))?,
        ),
        None => None,
    };
    if net.is_none() && plans.iter().any(|p| p.rivers == 0) {
        return Err("plans with 0 rivers need --net".into());
    }
    let samples = number(options, "samples", 100)? as usize;
    let reference = number(options, "reference", 1000)? as usize;
    let cores = std::thread::available_parallelism().map_or(4, |n| n.get()) as u64;
    // Situations at a time, and threads for each solve.
    let jobs = number(options, "jobs", cores)? as usize;
    let threads = number(options, "threads", 1)? as usize;
    let seed = number(options, "seed", 7)?;
    println!("index pot_bb rivers iterations seconds exploitability_pot distance");
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..jobs.max(1) {
            scope.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if i >= samples {
                    break;
                }
                let (pot, floor, results) = check_sampling(&game, i, seed, reference, &plans, net.as_ref(), threads);
                let mut lines = format!("{i} {pot:.1} 48 {reference} nan {floor:.6} 0\n");
                for (p, r) in plans.iter().zip(&results) {
                    lines += &format!(
                        "{i} {pot:.1} {} {} {:.3} {:.6} {:.5}\n",
                        p.rivers, p.iterations, r.seconds, r.exploitability, r.distance
                    );
                }
                print!("{lines}");
            });
        }
    });
    Ok(())
}

fn net_check(options: &HashMap<String, String>) -> Result<(), String> {
    use holdem_trainer::holdem::net::ValueNet;
    use holdem_trainer::holdem::value::check_turn;
    let source = options.get("abstraction").ok_or("--abstraction is required")?;
    let net_path = options.get("net").ok_or("--net is required")?;
    let abstraction =
        Arc::new(Abstraction::load(Path::new(source)).map_err(|e| format!("could not read {source}: {e}"))?);
    let net = ValueNet::load(Path::new(net_path)).map_err(|e| format!("could not read {net_path}: {e}"))?;
    let tree_name = options.get("tree").map_or("deep", String::as_str);
    let tree = Tree::by_name(tree_name).ok_or(format!("unknown tree {tree_name}: use shallow or deep"))?;
    let game = Holdem::with_tree(abstraction, tree);
    let cores = std::thread::available_parallelism().map_or(4, |n| n.get()) as u64;
    let samples = number(options, "samples", 100)? as usize;
    let iterations = number(options, "iterations", 100)? as usize;
    let threads = number(options, "threads", cores)? as usize;
    let seed = number(options, "seed", 7)?;
    println!("index pot_bb distance_net distance_exact seconds_net seconds_exact");
    let (mut net_sum, mut exact_sum, mut net_time, mut exact_time) = (0.0, 0.0, 0.0, 0.0);
    for i in 0..samples {
        let c = check_turn(&game, &net, i, seed, iterations, threads);
        println!("{i} {:.1} {:.4} {:.4} {:.2} {:.2}", c.pot, c.net, c.exact, c.net_seconds, c.exact_seconds);
        net_sum += c.net;
        exact_sum += c.exact;
        net_time += c.net_seconds;
        exact_time += c.exact_seconds;
    }
    let n = samples as f64;
    eprintln!(
        "mean distance from the reference ({} iterations, exact): network {:.4}, exact {:.4}; \
         time per solve: network {:.2}s, exact {:.2}s",
        2 * iterations,
        net_sum / n,
        exact_sum / n,
        net_time / n,
        exact_time / n
    );
    Ok(())
}

fn parse_options(args: &[String]) -> Result<HashMap<String, String>, String> {
    let mut options = HashMap::new();
    let mut i = 0;
    while i < args.len() {
        let name =
            args[i].strip_prefix("--").ok_or_else(|| format!("expected an option, got {}", args[i]))?;
        let value = args.get(i + 1).ok_or_else(|| format!("--{name} needs a value"))?;
        options.insert(name.to_string(), value.clone());
        i += 2;
    }
    Ok(options)
}

fn number(options: &HashMap<String, String>, name: &str, default: u64) -> Result<u64, String> {
    match options.get(name) {
        None => Ok(default),
        Some(text) => text.replace('_', "").parse().map_err(|_| format!("--{name} must be a whole number")),
    }
}

fn build_abstraction(options: &HashMap<String, String>) -> Result<(), String> {
    let out = options.get("out").ok_or("--out is required")?;
    let buckets = number(options, "buckets", 50)? as usize;
    if !(2..=MAX_BUCKETS).contains(&buckets) {
        return Err(format!("--buckets must be between 2 and {MAX_BUCKETS}"));
    }
    let method = match options.get("method").map(String::as_str).unwrap_or("histogram") {
        "histogram" => Method::Histogram,
        "ehs2" => Method::Ehs2,
        other => return Err(format!("unknown method {other}: use histogram or ehs2")),
    };
    let river = match options.get("river").map(String::as_str).unwrap_or("strength") {
        "strength" => RiverMethod::Strength,
        "ochs" => RiverMethod::Ochs,
        other => return Err(format!("unknown river method {other}: use strength or ochs")),
    };
    let build = BuildOptions {
        method,
        river,
        flop_buckets: buckets,
        turn_buckets: buckets,
        river_buckets: buckets,
        seed: number(options, "seed", 1)?,
        ..BuildOptions::default()
    };
    let started = Instant::now();
    let log = |step: &str| eprintln!("[{:>6.1}s] {step}", started.elapsed().as_secs_f64());
    let abstraction = match options.get("base") {
        // Keep another file's flop and turn; rebuild only the river.
        Some(base) => Abstraction::load(Path::new(base))
            .map_err(|e| format!("could not read {base}: {e}"))?
            .with_river(&build, log),
        None => Abstraction::build(&build, log),
    };
    abstraction.save(Path::new(out)).map_err(io)?;
    eprintln!("[{:>6.1}s] written to {out}", started.elapsed().as_secs_f64());
    Ok(())
}

/// Trains heads-up Hold'em with linear MCCFR and, at each checkpoint, plays duplicate matches
/// against an always-call player and a random player.
fn train_holdem(options: &HashMap<String, String>) -> Result<(), String> {
    let source = options.get("abstraction").ok_or("--abstraction is required (a file, or `categories`)")?;
    let started = Instant::now();
    let buckets: Arc<dyn Bucketer> = if source == "categories" {
        Arc::new(CategoryBuckets)
    } else {
        Arc::new(Abstraction::load(Path::new(source)).map_err(|e| format!("could not read {source}: {e}"))?)
    };
    eprintln!("abstraction ready in {:.1}s: buckets {:?}", started.elapsed().as_secs_f64(), buckets.sizes());
    let iterations = number(options, "iterations", 1_000_000)?;
    let points = number(options, "points", 6)?.max(1);
    let deals = number(options, "deals", 20_000)?;
    let lbr_deals = number(options, "lbr-deals", 5_000)?;
    let seed = number(options, "seed", 1)?;
    let cores = std::thread::available_parallelism().map_or(4, |n| n.get()) as u64;
    let threads = number(options, "threads", cores)? as usize;
    let table_bits = number(options, "table-bits", 21)? as u32;
    let epoch = number(options, "epoch", 100_000)?;
    let tree_name = options.get("tree").map(String::as_str).unwrap_or("shallow");
    let tree = Tree::by_name(tree_name).ok_or(format!("unknown tree {tree_name}: use shallow or deep"))?;
    eprintln!("tree {}: {} big blinds deep", tree.name, tree.stack / 100);
    let mut solver =
        ParallelMccfr::new(Holdem::with_tree(buckets.clone(), tree), table_bits, threads, epoch, seed);
    let game = Holdem::with_tree(buckets, tree);
    eprintln!(
        "{threads} threads; table of {} information sets ({:.1} GB); discount every {epoch} iterations",
        solver.table().capacity(),
        solver.table().capacity() as f64 * 128.0 / 1e9
    );

    println!(
        "{:>12} {:>9} {:>10} {:>10} {:>22} {:>22}",
        "iteration", "seconds", "iter/s", "infosets", "vs always-call bb/100", "LBR wins mbb/hand"
    );
    let mut training = 0.0;
    for checkpoint in log_spaced(iterations, points) {
        let lap = Instant::now();
        let before = solver.iterations();
        solver.run_until(checkpoint);
        let seconds = lap.elapsed().as_secs_f64();
        training += seconds;
        let agent = TableAgent(solver.table());
        let calls = duel(&game, &agent, &CallingStation, deals, seed ^ 0xCA11);
        let lbr =
            local_best_response(&game, solver.table(), &LbrOptions::new(lbr_deals, seed ^ 0x1B12, threads));
        println!(
            "{:>12} {:>9.1} {:>10.0} {:>10} {:>14.1} ±{:>6.1} {:>14.0} ±{:>6.0}",
            checkpoint,
            training,
            (checkpoint - before) as f64 / seconds.max(1e-9),
            solver.table().len(),
            calls.bb_per_100,
            calls.margin,
            lbr.bb_per_100 * 10.0,
            lbr.margin * 10.0
        );
    }
    if let Some(path) = options.get("save") {
        let written = solver.table().save_strategy(Path::new(path), tree.id).map_err(io)?;
        eprintln!("{written} information sets written to {path}");
    }
    Ok(())
}

fn load_buckets(options: &HashMap<String, String>) -> Result<Arc<dyn Bucketer>, String> {
    let source = options.get("abstraction").ok_or("--abstraction is required (a file, or `categories`)")?;
    Ok(if source == "categories" {
        Arc::new(CategoryBuckets)
    } else {
        Arc::new(Abstraction::load(Path::new(source)).map_err(|e| format!("could not read {source}: {e}"))?)
    })
}

/// The game a blueprint was trained on: its abstraction and its tree.
fn game_for(options: &HashMap<String, String>, blueprint: &Blueprint) -> Result<Holdem, String> {
    let tree = Tree::by_id(blueprint.tree()).ok_or(format!("the blueprint is for unknown tree {}", blueprint.tree()))?;
    Ok(Holdem::with_tree(load_buckets(options)?, tree))
}

/// Plays two saved strategies against each other on duplicate deals.
fn duel_blueprints(options: &HashMap<String, String>) -> Result<(), String> {
    let read = |name: &str| -> Result<Blueprint, String> {
        let path = options.get(name).ok_or(format!("--{name} is required"))?;
        Blueprint::load(Path::new(path)).map_err(|e| format!("could not read {path}: {e}"))
    };
    let (a, b) = (read("a")?, read("b")?);
    if a.tree() != b.tree() {
        return Err("the two blueprints are for different trees".to_string());
    }
    let game = game_for(options, &a)?;
    let deals = number(options, "deals", 100_000)?;
    let result = duel(&game, &TableAgent(&a), &TableAgent(&b), deals, number(options, "seed", 1)?);
    println!(
        "a wins {:.1} ±{:.1} bb/100 against b over {} hands",
        result.bb_per_100, result.margin, result.hands
    );
    Ok(())
}

/// Measures a saved strategy with local best response.
fn measure_lbr(options: &HashMap<String, String>) -> Result<(), String> {
    let path = options.get("blueprint").ok_or("--blueprint is required")?;
    let blueprint = Blueprint::load(Path::new(path)).map_err(|e| format!("could not read {path}: {e}"))?;
    let game = game_for(options, &blueprint)?;
    let cores = std::thread::available_parallelism().map_or(4, |n| n.get()) as u64;
    let mut lbr_options = LbrOptions::new(
        number(options, "deals", 50_000)?,
        number(options, "seed", 1)?,
        number(options, "threads", cores)? as usize,
    );
    lbr_options.resolve_iterations = number(options, "resolve-river", 0)? as usize;
    lbr_options.turn_iterations = number(options, "resolve-turn", 0)? as usize;
    lbr_options.flop.iterations = number(options, "resolve-flop", 0)? as usize;
    lbr_options.flop.continuations = number(options, "flop-continuations", 4)? as usize;
    lbr_options.flop.rivers_per_turn = number(options, "flop-rivers", 2)? as usize;
    lbr_options.flop.batch = number(options, "flop-batch", 1)? as usize;
    lbr_options.flop.seed = number(options, "seed", 1)?;
    lbr_options.safe_turn = options.get("safe-turn").map(String::as_str) == Some("yes");
    if let Some(path) = options.get("turn-net") {
        let net = holdem_trainer::holdem::net::ValueNet::load(Path::new(path))
            .map_err(|e| format!("could not read {path}: {e}"))?;
        lbr_options.turn_net = Some(Arc::new(net));
    }
    if let Some(list) = options.get("streets") {
        // Which streets LBR deviates on, e.g. `river` or `flop,turn,river`.
        let names = ["preflop", "flop", "turn", "river"];
        let mut streets = [false; 4];
        for name in list.split(',') {
            let i = names.iter().position(|n| *n == name).ok_or(format!("unknown street {name}"))?;
            streets[i] = true;
        }
        lbr_options.streets = streets;
    }
    if lbr_options.resolve_iterations > 0 {
        println!("the strategy re-solves the river ({} iterations)", lbr_options.resolve_iterations);
    }
    if lbr_options.turn_iterations > 0 {
        let how = if lbr_options.safe_turn { ", safely (Maxmargin)" } else { "" };
        println!("the strategy re-solves the turn ({} iterations{how})", lbr_options.turn_iterations);
    }
    if options.get("by-street").map(String::as_str) == Some("yes") {
        println!("{path}: {} information sets", blueprint.len());
        println!("LBR plays its best response only on the street named, and the strategy elsewhere:");
        let names = ["preflop", "flop", "turn", "river", "postflop", "all"];
        for (i, name) in names.iter().enumerate() {
            lbr_options.streets = match i {
                4 => [false, true, true, true],
                5 => [true; 4],
                _ => std::array::from_fn(|s| s == i),
            };
            let started = Instant::now();
            let result = local_best_response(&game, &blueprint, &lbr_options);
            println!(
                "  {name:<8} {:>6.0} ±{:>4.0} mbb/hand  ({:.0}s)",
                result.bb_per_100 * 10.0,
                result.margin * 10.0,
                started.elapsed().as_secs_f64()
            );
        }
        return Ok(());
    }
    let started = Instant::now();
    let results = per_deal(&game, &blueprint, &lbr_options);
    let result = summarize(&results);
    if let Some(file) = options.get("per-deal") {
        // One line per deal, LBR's average winnings over its two seats in big blinds: two runs
        // with the same seed, deals and threads can be compared deal by deal.
        let text: String = results.iter().map(|x| format!("{x}\n")).collect();
        fs::write(file, text).map_err(|e| format!("could not write {file}: {e}"))?;
    }
    let calls = duel(&game, &TableAgent(&blueprint), &CallingStation, lbr_options.deals, lbr_options.seed);
    println!("{path}: {} information sets", blueprint.len());
    println!(
        "LBR wins {:.0} ±{:.0} mbb/hand over {} hands ({:.0}s)",
        result.bb_per_100 * 10.0,
        result.margin * 10.0,
        result.hands,
        started.elapsed().as_secs_f64()
    );
    println!("against always-call: {:.1} ±{:.1} bb/100", calls.bb_per_100, calls.margin);
    Ok(())
}

fn info<G: Game>(make: impl Fn() -> G) -> Result<(), String> {
    // One iteration of CFR visits every information set once.
    let mut solver = Cfr::new(make(), Variant::Vanilla, false);
    solver.iterate();
    let game = make();
    println!("game: {}", game.name());
    println!("information sets: {}", solver.table().nodes.len());
    println!("exploitability of uniform random play: {:.6}", exploitability(&game, &Uniform));
    Ok(())
}

fn solve<G: Game + 'static>(make: impl Fn() -> G, options: &HashMap<String, String>) -> Result<(), String> {
    let algo = options.get("algo").map(String::as_str).ok_or("--algo is required")?;
    let iterations = number(options, "iterations", 1000)?;
    let points = number(options, "points", 40)?.max(1);
    let seed = number(options, "seed", 1)?;
    let keep_labels = options.contains_key("strategy");
    let mut solver: Box<dyn Solver> = match algo {
        "cfr" => Box::new(Cfr::new(make(), Variant::Vanilla, keep_labels)),
        "cfr+" => Box::new(Cfr::new(make(), Variant::Plus, keep_labels)),
        "lcfr" => Box::new(Cfr::new(make(), Variant::LINEAR, keep_labels)),
        "dcfr" => Box::new(Cfr::new(make(), Variant::DCFR, keep_labels)),
        "mccfr" => Box::new(ExternalSampling::new(make(), seed, false, keep_labels)),
        "lmccfr" => Box::new(ExternalSampling::new(make(), seed, true, keep_labels)),
        _ => return Err(format!("unknown algorithm: {algo}")),
    };
    let game = make();
    let checkpoints = log_spaced(iterations, points);

    let mut csv = match options.get("csv") {
        Some(path) => Some(create(path)?),
        None => None,
    };
    if let Some(out) = csv.as_mut() {
        writeln!(out, "game,algo,iteration,seconds,exploitability,value_p0,infosets").map_err(io)?;
    }
    println!(
        "{:>12} {:>10} {:>16} {:>12} {:>9}",
        "iteration", "seconds", "exploitability", "value p0", "infosets"
    );

    let started = Instant::now();
    let mut training = 0.0;
    for checkpoint in checkpoints {
        let lap = Instant::now();
        while solver.iterations() < checkpoint {
            solver.iterate();
        }
        training += lap.elapsed().as_secs_f64();
        let table = solver.table();
        let gap = exploitability(&game, table);
        let value = expected_values(&game, table)[0];
        println!(
            "{:>12} {:>10.2} {:>16.6} {:>12.5} {:>9}",
            checkpoint,
            training,
            gap,
            value,
            table.nodes.len()
        );
        if let Some(out) = csv.as_mut() {
            writeln!(
                out,
                "{},{algo},{checkpoint},{training:.4},{gap:.8},{value:.8},{}",
                game.name(),
                table.nodes.len()
            )
            .map_err(io)?;
        }
    }
    eprintln!(
        "done in {:.1}s (training {:.1}s, the rest measuring)",
        started.elapsed().as_secs_f64(),
        training
    );

    if let Some(path) = options.get("strategy") {
        let mut out = create(path)?;
        solver.table().write_strategy(&mut out).map_err(io)?;
        eprintln!("strategy written to {path}");
    }
    Ok(())
}

/// About `points` iteration counts from 1 to `last`, evenly spaced on a log scale, so a
/// log-log chart of the run has its points spread out.
fn log_spaced(last: u64, points: u64) -> Vec<u64> {
    let mut marks: Vec<u64> = (0..points)
        .map(|i| {
            let fraction = if points == 1 { 1.0 } else { i as f64 / (points - 1) as f64 };
            (last as f64).powf(fraction).round() as u64
        })
        .collect();
    marks.push(last);
    marks.sort_unstable();
    marks.dedup();
    marks.retain(|m| *m >= 1);
    marks
}

fn create(path: &str) -> Result<BufWriter<File>, String> {
    if let Some(folder) = Path::new(path).parent() {
        fs::create_dir_all(folder).map_err(io)?;
    }
    File::create(path).map(BufWriter::new).map_err(io)
}

fn io(error: std::io::Error) -> String {
    format!("could not write: {error}")
}
