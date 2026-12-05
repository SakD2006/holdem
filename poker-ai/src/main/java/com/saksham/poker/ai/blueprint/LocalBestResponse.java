package com.saksham.poker.ai.blueprint;

import com.saksham.poker.ai.Tendencies;
import com.saksham.poker.ai.sim.FastHand;
import java.util.SplittableRandom;
import java.util.random.RandomGenerator;

/**
 * Local best response (Lisý and Bowling, 2017) against the playing bot itself: the trainer's
 * {@code lbr.rs}, here so that it can face {@link AdaptiveBlueprintStrategy}, whose opponent model
 * exists only in Java.
 *
 * <p>LBR knows its own cards and the strategy it faces, but not the strategy's cards. It keeps a
 * probability for each hand the strategy could hold and, after each of the strategy's actions,
 * multiplies it by the chance the strategy took that action with that hand. At its own turn it picks
 * the action with the highest value, assuming the hand is then checked down: 0 for a fold,
 * {@code W·(P + c) − c} for a call of {@code c} into pot {@code P}, and for a bet putting in
 * {@code d} more, {@code F·P + (1 − F)·(W′·(P + 2d − c) − d)}, where {@code F} is the chance the
 * strategy folds to it and {@code W′} LBR's winning chance against the hands that call. By default
 * it plays the blueprint before the flop and its best response after it, with the blueprint's own
 * bet sizes, so it measures how well the strategy plays its own game.
 *
 * <p>The strategy faces LBR with a fixed opponent model ({@code habits}): this measures how far a
 * bot that believes its opponent plays that way can be beaten. The strategy's play with every hand
 * comes from {@link BlueprintStrategy#policies}, which shares one {@link WinTable} per board.
 */
public final class LocalBestResponse {

    /** What LBR won: big blinds per 100 hands and the 95% margin, over {@code hands} hands. */
    public record Result(long hands, double bbPer100, double margin) {

        /** The same, in milli-big-blinds per hand, the unit of the trainer and the paper. */
        public double mbbPerHand() {
            return bbPer100 * 10;
        }

        public double mbbMargin() {
            return margin * 10;
        }
    }

    /** Streets on which LBR plays its best response (preflop, flop, turn, river); the blueprint elsewhere. */
    public static final boolean[] POSTFLOP = {false, true, true, true};

    private final BlueprintStrategy strategy;
    private final Tendencies habits;
    private final boolean[] streets;

    /**
     * @param strategy the bot to measure, heads-up in the blueprint's own game
     * @param habits what the bot believes about its opponent, fixed for the whole run
     * @param streets on which streets LBR plays its best response ({@link #POSTFLOP} usually)
     */
    public LocalBestResponse(BlueprintStrategy strategy, Tendencies habits, boolean[] streets) {
        if (streets[0]) {
            throw new IllegalArgumentException("LBR here plays the blueprint before the flop.");
        }
        this.strategy = strategy;
        this.habits = habits;
        this.streets = streets.clone();
    }

    /**
     * Plays {@code deals} deals, each twice with LBR in each seat, on {@code threads} threads.
     * The same seed gives the same result.
     */
    public Result run(int deals, long seed, int threads) {
        int workers = Math.max(1, Math.min(threads, deals));
        SplittableRandom root = new SplittableRandom(seed);
        double[][] parts = new double[workers][];
        Thread[] running = new Thread[workers];
        RuntimeException[] failure = new RuntimeException[1];
        for (int t = 0; t < workers; t++) {
            int worker = t;
            int share = deals / workers + (t < deals % workers ? 1 : 0);
            SplittableRandom random = root.split();
            running[t] = new Thread(() -> {
                try {
                    parts[worker] = playShare(share, random);
                } catch (RuntimeException e) {
                    failure[0] = e;
                }
            }, "lbr-" + t);
            running[t].start();
        }
        double sum = 0;
        double sumSquares = 0;
        long n = 0;
        for (int t = 0; t < workers; t++) {
            try {
                running[t].join();
            } catch (InterruptedException e) {
                Thread.currentThread().interrupt();
                throw new IllegalStateException("LBR was interrupted.", e);
            }
            if (failure[0] != null) {
                throw failure[0];
            }
            sum += parts[t][0];
            sumSquares += parts[t][1];
            n += (long) parts[t][2];
        }
        double mean = sum / n;
        double variance = Math.max(0, sumSquares / n - mean * mean) * n / Math.max(1, n - 1);
        return new Result(2 * n, 100 * mean, 100 * 1.96 * Math.sqrt(variance / n));
    }

    /** One thread's deals: the sum and sum of squares of LBR's winnings per deal, and the count. */
    private double[] playShare(int deals, RandomGenerator random) {
        double sum = 0;
        double sumSquares = 0;
        int[] deck = new int[52];
        for (int d = 0; d < deals; d++) {
            for (int c = 0; c < 52; c++) {
                deck[c] = c;
            }
            for (int i = 0; i < 9; i++) {
                int j = i + random.nextInt(52 - i);
                int swap = deck[i];
                deck[i] = deck[j];
                deck[j] = swap;
            }
            int[][] holes = {{deck[0], deck[1]}, {deck[2], deck[3]}};
            int[] board = {deck[4], deck[5], deck[6], deck[7], deck[8]};
            double perDeal = (play(holes, board, 0, random) + play(holes, board, 1, random)) / 2;
            sum += perDeal;
            sumSquares += perDeal * perDeal;
        }
        return new double[] {sum, sumSquares, deals};
    }

    /** One hand with LBR in seat {@code lbr}; what LBR won, in big blinds. */
    double play(int[][] holes, int[] board, int lbr, RandomGenerator random) {
        int bot = 1 - lbr;
        int[] me = holes[lbr];
        // LBR's view of the strategy's hands: none that share a card with LBR's.
        double[] range = new double[Cards.COMBOS];
        for (int c = 0; c < Cards.COMBOS; c++) {
            int[] h = Cards.combo(c);
            range[c] = h[0] == me[0] || h[0] == me[1] || h[1] == me[0] || h[1] == me[1] ? 0 : 1;
        }
        // The bot's own public ranges and its model of LBR, as it would rebuild them from the history.
        BlueprintStrategy.Ranges ranges = new BlueprintStrategy.Ranges(strategy.buckets(), strategy.table(), board, lbr,
                strategy.temperWith(habits));
        BlueprintStrategy.Replay replay = new BlueprintStrategy.Replay();
        replay.me = bot;
        replay.hole = holes[bot];
        replay.board = board;
        replay.ranges = ranges;
        AbstractHand state = AbstractHand.start(strategy.table().tree());
        int street = -1;
        WinTable wins = null;
        while (!state.terminal()) {
            if (state.street() != street) {
                street = state.street();
                int shown = street == 0 ? 0 : street + 2;
                for (int c = 0; c < Cards.COMBOS; c++) {
                    int[] h = Cards.combo(c);
                    for (int i = 0; i < shown; i++) {
                        if (h[0] == board[i] || h[1] == board[i]) {
                            range[c] = 0;
                        }
                    }
                }
                ranges.bucketsOn(street);
                if (street > 0) {
                    wins = WinTable.of(board, shown, random);
                }
                if (street == 2) {
                    replay.turnRoot = state;
                    replay.turnRanges = ranges.atTurn();
                    if (strategy.turnIterations() > 0) {
                        replay.turnSolution = strategy.solveTurn(state, board, replay.turnRanges, lbr,
                                Parallel.SEQUENTIAL);
                    }
                }
                if (street == 3) {
                    replay.riverRoot = state;
                    replay.riverRanges = ranges.atRiver();
                    if (strategy.resolveIterations() > 0) {
                        replay.solution = RiverSolver.solve(state, board, replay.riverRanges, strategy.resolveIterations());
                    }
                }
            }
            int player = state.toAct();
            int[] legal = state.legalActions();
            replay.hand = state;
            int choice;
            if (player == bot) {
                int actual = Cards.comboIndex(holes[bot][0], holes[bot][1]);
                double[] hands = range;
                if (range[actual] <= 0) {
                    // An action the strategy almost never takes left its real hand at zero.
                    hands = range.clone();
                    hands[actual] = 1;
                }
                double[][] policy = strategy.policies(habits, replay, legal, hands, wins);
                choice = pick(policy[actual], random);
                for (int c = 0; c < Cards.COMBOS; c++) {
                    if (range[c] > 0) {
                        range[c] *= policy[c][choice];
                    }
                }
            } else if (streets[street]) {
                choice = bestAction(replay, legal, me, range, wins);
            } else {
                int bucket = strategy.buckets().bucket(street, me[0], me[1], board);
                choice = pick(strategy.table().strategyOrCall(state.key(bucket), legal), random);
            }
            // Before the river, the bot follows both players' actions in its public ranges.
            replay.follow(state, player, legal[choice]);
            state = state.apply(legal[choice]);
        }
        return payoff(state, holes, board, lbr) / (double) AbstractHand.BIG_BLIND;
    }

    /** LBR's best action at {@code replay.hand}, by its check-down valuation; an index into {@code legal}. */
    private int bestAction(BlueprintStrategy.Replay replay, int[] legal, int[] me, double[] range, WinTable wins) {
        AbstractHand state = replay.hand;
        int lbr = 1 - replay.me;
        double total = 0;
        for (double w : range) {
            total += w;
        }
        int callAt = 0;
        while (legal[callAt] != AbstractHand.CALL) {
            callAt++;
        }
        if (total <= 0) {
            return callAt; // the strategy reached here with zero probability; just call
        }
        double[] winning = wins.row(Cards.comboIndex(me[0], me[1]));
        double win = 0;
        for (int c = 0; c < Cards.COMBOS; c++) {
            win += range[c] * winning[c];
        }
        win /= total;
        double pot = state.pot();
        double call = state.toCall(lbr);
        int best = callAt;
        double bestValue = Double.NEGATIVE_INFINITY;
        for (int i = 0; i < legal.length; i++) {
            int action = legal[i];
            double value;
            if (action == AbstractHand.FOLD) {
                value = 0;
            } else if (action == AbstractHand.CALL) {
                value = win * (pot + call) - call;
            } else {
                AbstractHand after = state.apply(action);
                double putIn = after.streetBet(lbr) - state.streetBet(lbr);
                double[] folds = foldChances(replay, action, after, range, wins);
                double foldWeight = 0;
                double callWeight = 0;
                double callWins = 0;
                for (int c = 0; c < Cards.COMBOS; c++) {
                    double w = range[c];
                    if (w > 0) {
                        foldWeight += w * folds[c];
                        callWeight += w * (1 - folds[c]);
                        callWins += w * (1 - folds[c]) * winning[c];
                    }
                }
                double foldChance = foldWeight / total;
                double winWhenCalled = callWeight > 0 ? callWins / callWeight : 0;
                value = foldChance * pot + (1 - foldChance) * (winWhenCalled * (pot + 2 * putIn - call) - putIn);
            }
            if (value > bestValue + 1e-9) {
                bestValue = value;
                best = i;
            }
        }
        return best;
    }

    /** For each hand the strategy could hold, its chance of folding to LBR's {@code action}. */
    private double[] foldChances(BlueprintStrategy.Replay replay, int action, AbstractHand after, double[] range,
            WinTable wins) {
        int[] answers = after.legalActions();
        int foldAt = -1;
        for (int i = 0; i < answers.length; i++) {
            if (answers[i] == AbstractHand.FOLD) {
                foldAt = i;
            }
        }
        double[] out = new double[Cards.COMBOS];
        if (foldAt < 0) {
            return out;
        }
        // The bot's view after the bet, without changing the real one.
        BlueprintStrategy.Replay next = new BlueprintStrategy.Replay();
        next.me = replay.me;
        next.hole = replay.hole;
        next.board = replay.board;
        next.riverRoot = replay.riverRoot;
        next.riverRanges = replay.riverRanges;
        next.solution = replay.solution;
        next.turnRoot = replay.turnRoot;
        next.turnRanges = replay.turnRanges;
        next.turnSolution = replay.turnSolution;
        next.ranges = replay.ranges;
        if (replay.hand.street() < 3) {
            next.ranges = replay.ranges.copy();
            next.follow(replay.hand, 1 - replay.me, action);
        }
        next.hand = after;
        double[][] policy = strategy.policies(habits, next, answers, range, wins);
        for (int c = 0; c < Cards.COMBOS; c++) {
            if (policy[c] != null) {
                out[c] = policy[c][foldAt];
            }
        }
        return out;
    }

    /** What LBR, in seat {@code lbr}, wins at the end of the hand, in chips. */
    private static long payoff(AbstractHand end, int[][] holes, int[] board, int lbr) {
        int bot = 1 - lbr;
        if (end.folder() >= 0) {
            return end.folder() == lbr ? -end.committed(lbr) : end.committed(bot);
        }
        int[] seven = new int[7];
        System.arraycopy(board, 0, seven, 2, 5);
        seven[0] = holes[lbr][0];
        seven[1] = holes[lbr][1];
        int mine = FastHand.score(seven, 7);
        seven[0] = holes[bot][0];
        seven[1] = holes[bot][1];
        int theirs = FastHand.score(seven, 7);
        return mine > theirs ? end.committed(bot) : mine < theirs ? -end.committed(lbr) : 0;
    }

    private static int pick(double[] probs, RandomGenerator random) {
        double x = random.nextDouble();
        for (int i = 0; i < probs.length; i++) {
            if (x < probs[i]) {
                return i;
            }
            x -= probs[i];
        }
        return probs.length - 1;
    }
}
