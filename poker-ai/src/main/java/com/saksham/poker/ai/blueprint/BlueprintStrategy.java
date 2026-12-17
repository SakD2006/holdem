package com.saksham.poker.ai.blueprint;

import com.saksham.poker.ai.BotStrategy;
import com.saksham.poker.ai.Decision;
import com.saksham.poker.ai.HandHistory;
import com.saksham.poker.ai.Observation;
import com.saksham.poker.ai.Tendencies;
import com.saksham.poker.ai.sim.FastHand;
import com.saksham.poker.common.action.ActionType;
import java.util.List;
import java.util.Random;

/**
 * Plays a strategy trained by the trainer (`trainer/`), heads-up: the blueprint before the turn (or
 * before the river), a re-solved turn subgame on the turn if asked ({@link TurnSolver}), and on the
 * river a re-solved subgame for its exact hand ({@link RiverSolver}).
 *
 * <p>At every decision it rebuilds its place in the blueprint's game from the public history of the
 * hand: each real action is mapped onto the blueprint's bet sizes ({@link ActionTranslator}), and
 * the ranges both players could hold are updated with the blueprint's probabilities, using nobody's
 * private cards. Its own choice is turned back into a real bet of the same fraction of the pot.
 * With three or more players, or when the real betting cannot be followed, it hands the decision to
 * a fallback strategy.
 *
 * <p>Stateless, so one instance can serve many tables and threads; the river solution, the costly
 * part, is kept per thread for the hand being played. Subclasses in this package may change the
 * base strategy before an action is picked ({@link #adjust}).
 */
public class BlueprintStrategy extends BotStrategy {

    /**
     * The re-solver never believes an opponent action less likely than this: a person can play a
     * line the blueprint almost never takes, and a range must not collapse to nothing.
     */
    static final double OPPONENT_FLOOR = 0.01;

    private final CardBuckets abstraction;
    private final BlueprintTable table;
    private final BotStrategy fallback;
    private final int resolveIterations;
    private final int turnIterations;
    private final boolean safeTurn;
    private final boolean exactSizes;
    private final Parallel parallel;
    private final ThreadLocal<River> lastRiver = new ThreadLocal<>();
    private final ThreadLocal<Turn> lastTurn = new ThreadLocal<>();

    /** A solved river and the hand it belongs to. */
    private record River(long hand, RiverSolver.Solution solution) {
    }

    /** A solved turn and the hand it belongs to. */
    private record Turn(long hand, TurnSolver.Solution solution) {
    }

    /**
     * @param resolveIterations iterations of river re-solving, or 0 to play the river buckets
     */
    public BlueprintStrategy(CardBuckets abstraction, BlueprintTable table, BotStrategy fallback,
            int resolveIterations) {
        this(abstraction, table, fallback, resolveIterations, 0, Parallel.SEQUENTIAL);
    }

    /**
     * @param resolveIterations iterations of river re-solving, or 0 to play the river buckets
     * @param turnIterations iterations of turn re-solving, or 0 to play the turn buckets
     * @param parallel how a turn solve runs its river cards
     */
    public BlueprintStrategy(CardBuckets abstraction, BlueprintTable table, BotStrategy fallback,
            int resolveIterations, int turnIterations, Parallel parallel) {
        this(abstraction, table, fallback, resolveIterations, turnIterations, false, parallel);
    }

    /**
     * @param resolveIterations iterations of river re-solving, or 0 to play the river buckets
     * @param turnIterations iterations of turn re-solving, or 0 to play the turn buckets
     * @param safeTurn whether the turn is re-solved safely ({@link TurnSolver#solveSafe}, Maxmargin):
     *     no opponent hand is let win more than against the blueprint, whatever its range really is
     * @param parallel how a turn solve runs its river cards
     */
    public BlueprintStrategy(CardBuckets abstraction, BlueprintTable table, BotStrategy fallback,
            int resolveIterations, int turnIterations, boolean safeTurn, Parallel parallel) {
        this(abstraction, table, fallback, new Search(resolveIterations, turnIterations, safeTurn, true, parallel));
    }

    /** A bot that searches as {@code search} says. */
    public BlueprintStrategy(CardBuckets abstraction, BlueprintTable table, BotStrategy fallback, Search search) {
        this.abstraction = abstraction;
        this.table = table;
        this.fallback = fallback;
        this.resolveIterations = search.riverIterations();
        this.turnIterations = search.turnIterations();
        this.safeTurn = search.safeTurn();
        this.exactSizes = search.exactSizes();
        this.parallel = search.parallel();
    }

    @Override
    public String name() {
        return "blueprint";
    }

    /** One thing the bot may do, with how often it would do it. */
    public record Option(Decision decision, double chance) {
    }

    @Override
    protected Decision choose(Observation seen, Random random) {
        Mix mix = mix(seen, random);
        return mix == null ? fallback.decide(seen, random)
                : real(mix.replay.hand, mix.legal[pick(mix.probs, random)], mix.replay.me, seen);
    }

    /**
     * Everything the bot might do here and how often, likeliest first, each made legal. Empty where
     * it cannot follow the hand in the blueprint's game and {@link #decide} would use the fallback.
     */
    public List<Option> options(Observation seen, Random random) {
        Mix mix = mix(seen, random);
        if (mix == null) {
            return List.of();
        }
        java.util.Map<Decision, Double> chances = new java.util.LinkedHashMap<>();
        for (int i = 0; i < mix.legal.length; i++) {
            if (mix.probs[i] > 0) {
                chances.merge(real(mix.replay.hand, mix.legal[i], mix.replay.me, seen).madeLegal(seen), mix.probs[i],
                        Double::sum);
            }
        }
        return chances.entrySet().stream().map(e -> new Option(e.getKey(), e.getValue()))
                .sorted(java.util.Comparator.comparingDouble(Option::chance).reversed()).toList();
    }

    /** The hand in the blueprint's game, its legal actions there and the chance of each. */
    private record Mix(Replay replay, int[] legal, double[] probs) {
    }

    /** The bot's strategy for its hand, or null where it cannot follow the hand. */
    private Mix mix(Observation seen, Random random) {
        HandHistory history = seen.history();
        if (!history.headsUp() || seen.holeCards().size() != 2 || history.bigBlindAmount() <= 0) {
            return null;
        }
        Replay replay = Replay.of(seen, abstraction, table, temper(seen), turnIterations > 0 ? this::turn : null,
                exactSizes && turnIterations > 0, exactSizes && resolveIterations > 0);
        if (replay == null) {
            return null;
        }
        AbstractHand hand = replay.hand;
        int[] legal = hand.legalActions();
        double[] probs = null;
        if (hand.street() == 2 && turnIterations > 0 && replay.turnRoot != null) {
            replay.turnSolution = turn(replay);
            probs = replay.turnSolution.probabilities(hand, Cards.comboIndex(replay.hole[0], replay.hole[1]));
        }
        if (hand.street() == 3 && resolveIterations > 0 && replay.riverRoot != null) {
            replay.solution = river(replay);
            probs = replay.solution.probabilities(hand, Cards.comboIndex(replay.hole[0], replay.hole[1]));
        }
        if (probs == null) {
            int bucket = abstraction.bucket(hand.street(), replay.hole[0], replay.hole[1], replay.board);
            probs = table.strategyOrCall(hand.key(bucket), legal);
        }
        return new Mix(replay, legal, adjust(seen, replay, legal, probs, random));
    }

    /**
     * How little the opponent's actions should say about their cards, from 0 (as the blueprint
     * believes) to 1 (nothing): used for the opponent's model range ({@link Ranges#model}). Here 0.
     */
    double temper(Observation seen) {
        return 0;
    }

    /** {@link #temper} for an opponent with these habits. Here 0. */
    double temperWith(Tendencies habits) {
        return 0;
    }

    /** Changes the base strategy before an action is picked. Here it is played as it is. */
    double[] adjust(Observation seen, Replay replay, int[] legal, double[] base, Random random) {
        return base;
    }

    /**
     * The strategy at {@code replay.hand} for every hand this player could hold ({@code hands[c] >
     * 0}), as {@link #choose} would play it with that hand against an opponent with {@code habits}:
     * row {@code c} holds the probabilities of the legal actions, other rows are null. The hole cards
     * in {@code replay} are not used, and {@code wins} gives every hand's winning chances on this
     * board. This is how local best response sees the strategy ({@link LocalBestResponse}).
     */
    double[][] policies(Tendencies habits, Replay replay, int[] legal, double[] hands, WinTable wins) {
        AbstractHand hand = replay.hand;
        int[] buckets = abstraction.rangeBuckets(hand.street(), replay.board);
        boolean resolved = hand.street() == 3 && resolveIterations > 0 && replay.solution != null;
        boolean turnSolved = hand.street() == 2 && replay.turnSolution != null;
        double[][] out = new double[Cards.COMBOS][];
        double[][] byBucket = new double[256][];
        for (int c = 0; c < Cards.COMBOS; c++) {
            if (hands[c] <= 0) {
                continue;
            }
            double[] probs = resolved ? replay.solution.probabilities(hand, c)
                    : turnSolved ? replay.turnSolution.probabilities(hand, c) : null;
            if (probs == null) {
                int b = buckets[c];
                if (byBucket[b] == null) {
                    byBucket[b] = table.strategyOrCall(hand.key(b), legal);
                }
                probs = byBucket[b];
            }
            out[c] = probs;
        }
        return out;
    }

    int resolveIterations() {
        return resolveIterations;
    }

    int turnIterations() {
        return turnIterations;
    }

    CardBuckets buckets() {
        return abstraction;
    }

    BlueprintTable table() {
        return table;
    }

    /** The river solution for this hand, solved once per thread and reused. */
    private RiverSolver.Solution river(Replay replay) {
        River cached = lastRiver.get();
        if (cached != null && cached.hand == replay.riverKey) {
            return cached.solution;
        }
        RiverSolver.Solution solution =
                RiverSolver.solve(replay.riverRoot, replay.board, replay.riverRanges, resolveIterations);
        lastRiver.set(new River(replay.riverKey, solution));
        return solution;
    }

    /** The turn solution for this hand, solved once per thread and reused. */
    TurnSolver.Solution turn(Replay replay) {
        Turn cached = lastTurn.get();
        if (cached != null && cached.hand == replay.turnKey) {
            return cached.solution;
        }
        TurnSolver.Solution solution = solveTurn(replay.turnRoot, replay.board, replay.turnRanges, 1 - replay.me,
                parallel);
        lastTurn.set(new Turn(replay.turnKey, solution));
        return solution;
    }

    /** The turn subgame at {@code root} solved as this bot solves it, against {@code opponent}. */
    TurnSolver.Solution solveTurn(AbstractHand root, int[] board, double[][] ranges, int opponent, Parallel on) {
        return safeTurn
                ? TurnSolver.solveSafe(root, board, ranges, turnIterations, on, false, opponent,
                        TurnSolver.Safety.MAXMARGIN, abstraction, table)
                : TurnSolver.solve(root, board, ranges, turnIterations, on);
    }

    private static int pick(double[] probs, Random random) {
        double x = random.nextDouble();
        for (int i = 0; i < probs.length; i++) {
            if (x < probs[i]) {
                return i;
            }
            x -= probs[i];
        }
        return probs.length - 1;
    }

    /** The real action for a blueprint action: a raise keeps its fraction of the pot. */
    private static Decision real(AbstractHand hand, int action, int me, Observation seen) {
        return switch (action) {
            case AbstractHand.FOLD -> Decision.fold();
            case AbstractHand.CALL -> seen.canCheck() ? Decision.check() : Decision.call();
            case AbstractHand.ALL_IN -> new Decision(ActionType.ALL_IN, 0);
            default -> {
                double fraction = (hand.raiseTo(action) - hand.streetBet(1 - me))
                        / (double) (hand.pot() + hand.toCall(me));
                long to = seen.highestBet() + Math.round(fraction * (seen.pot() + seen.toCall()));
                yield seen.canBet() ? Decision.bet(to) : Decision.raise(to);
            }
        };
    }

    /**
     * The hand rebuilt in the blueprint's game from its public history ({@link #of}), or built
     * directly in that game by {@link LocalBestResponse}.
     */
    static final class Replay {
        int me;
        int[] hole;
        int[] board;
        AbstractHand hand;
        AbstractHand riverRoot;
        double[][] riverRanges;
        /** Where the turn begins, both ranges there, and the turn solution once there is one. */
        AbstractHand turnRoot;
        double[][] turnRanges;
        TurnSolver.Solution turnSolution;
        /** Identifies the hand and its betting up to the turn: the turn cache's key. */
        long turnKey;
        /** The public ranges and the opponent's model range, up to the current decision. */
        Ranges ranges;
        /** The river solution, once there is one. */
        RiverSolver.Solution solution;
        /** Identifies the hand and its betting up to the river: the river cache's key. */
        long riverKey;
        private long running;

        /**
         * Rebuilds the hand, or returns null if the real betting cannot be followed. With
         * {@code turns}, turn actions are followed with the turn solution it gives (else with the
         * blueprint).
         */
        static Replay of(Observation seen, CardBuckets abstraction, BlueprintTable table, double temper,
                java.util.function.Function<Replay, TurnSolver.Solution> turns) {
            return of(seen, abstraction, table, temper, turns, false, false);
        }

        /**
         * As above. With {@code exactTurn} or {@code exactRiver}, an opponent's bet on that street
         * that the blueprint has no size for (more than {@link #OFF_TREE} of the pot from the size it
         * maps to) is followed at its real size ({@link AbstractHand#withExtra}), so that the street's
         * search solves for it. A first, cheap pass finds such bets; the second rebuilds the hand
         * with them.
         */
        static Replay of(Observation seen, CardBuckets abstraction, BlueprintTable table, double temper,
                java.util.function.Function<Replay, TurnSolver.Solution> turns, boolean exactTurn, boolean exactRiver) {
            Replay first = build(seen, abstraction, table, temper, null, AbstractHand.start(table.tree()), exactTurn,
                    exactRiver);
            if (first == null || (turns == null && first.offTree.isEmpty())) {
                return first;
            }
            AbstractHand start = AbstractHand.start(table.tree());
            for (int i = 0; i < first.offTree.size(); i++) {
                start = start.withExtra(first.offTree.get(i), first.offTreeTo.get(i));
            }
            return build(seen, abstraction, table, temper, turns, start, exactTurn, exactRiver);
        }

        /** How far from the size it maps to a bet must be, as a share of the pot, to be followed at its real size. */
        static final double OFF_TREE = 0.05;

        /** Points where the opponent bet a size the tree does not have, and the real sizes. */
        final List<AbstractHand> offTree = new java.util.ArrayList<>();
        final List<Long> offTreeTo = new java.util.ArrayList<>();

        private static Replay build(Observation seen, CardBuckets abstraction, BlueprintTable table, double temper,
                java.util.function.Function<Replay, TurnSolver.Solution> turns, AbstractHand start, boolean exactTurn,
                boolean exactRiver) {
            HandHistory history = seen.history();
            Replay r = new Replay();
            r.me = history.smallBlind() ? 0 : 1;
            r.hole = new int[] {FastHand.code(seen.holeCards().get(0)), FastHand.code(seen.holeCards().get(1))};
            r.board = new int[5];
            for (int i = 0; i < seen.board().size(); i++) {
                r.board[i] = FastHand.code(seen.board().get(i));
            }
            double scale = AbstractHand.BIG_BLIND / (double) history.bigBlindAmount();
            Ranges ranges = new Ranges(abstraction, table, r.board, 1 - r.me, temper);
            r.ranges = ranges;
            AbstractHand hand = start;
            List<HandHistory.PublicAction> actions = history.actions();
            r.running = 0x5EED_0000_0000_0001L ^ ((long) r.hole[0] << 8 | r.hole[1]);
            for (int i = 0; i < actions.size(); i++) {
                HandHistory.PublicAction a = actions.get(i);
                // Keep the blueprint's street in step with the real one.
                while (!hand.terminal() && hand.street() < a.street()) {
                    hand = r.advance(hand, AbstractHand.CALL);
                }
                if (hand.terminal()) {
                    return null;
                }
                int actor = a.mine() ? r.me : 1 - r.me;
                if (hand.street() > a.street() || hand.toAct() != actor) {
                    continue; // betting the blueprint already closed; nothing to follow
                }
                r.running = mix(r.running ^ (a.streetTotal() * 31 + a.type().ordinal()));
                int action = translate(hand, a, scale, unit(mix(r.running + i)));
                boolean exact = hand.street() == 2 ? exactTurn : hand.street() == 3 && exactRiver;
                if (exact && actor != r.me && isRaise(action) && action != AbstractHand.ALL_IN) {
                    long to = Math.round(a.streetTotal() * scale);
                    double pot = hand.pot() + hand.toCall(actor);
                    if (Math.abs(to - hand.raiseTo(action)) > OFF_TREE * pot) {
                        // Found here on the first pass, it is followed exactly from now on, so that
                        // later points have the paths the second pass will give them.
                        AbstractHand extended = contains(hand.legalActions(), AbstractHand.EXTRA) ? hand
                                : hand.withExtra(hand, to);
                        if (contains(extended.legalActions(), AbstractHand.EXTRA)) {
                            if (extended != hand) {
                                r.offTree.add(hand);
                                r.offTreeTo.add(to);
                                hand = extended;
                            }
                            action = AbstractHand.EXTRA;
                        }
                    }
                }
                if (hand.street() == 2 && turns != null && r.turnSolution == null) {
                    r.turnSolution = turns.apply(r);
                }
                r.follow(hand, actor, action);
                hand = r.advance(hand, action);
            }
            int street = seen.board().isEmpty() ? 0 : seen.board().size() - 2;
            while (!hand.terminal() && hand.street() < street) {
                hand = r.advance(hand, AbstractHand.CALL);
            }
            if (hand.terminal() || hand.street() != street || hand.toAct() != r.me) {
                return null;
            }
            r.hand = hand;
            if (r.riverRoot != null) {
                r.riverRanges = ranges.atRiver();
            }
            return r;
        }

        /**
         * Follows an action before the river in the public ranges: with the turn solution on the
         * turn if there is one, else with the blueprint.
         */
        void follow(AbstractHand hand, int actor, int action) {
            if (hand.street() < 3) {
                ranges.update(hand, actor, action, actor == me ? 0 : OPPONENT_FLOOR,
                        hand.street() == 2 ? turnSolution : null);
            }
        }

        /** Applies an action, noting the moments the turn and the river begin. */
        private AbstractHand advance(AbstractHand hand, int action) {
            AbstractHand next = hand.apply(action);
            if (turnRoot == null && next.street() == 2) {
                turnRoot = next;
                turnRanges = ranges.atTurn();
                turnKey = mix(running ^ (long) board[3] << 12 ^ (long) me << 40 ^ 0x7L);
            }
            if (riverRoot == null && next.street() == 3) {
                riverRoot = next;
                riverKey = mix(running ^ (long) board[3] << 6 ^ board[4]);
            }
            return next;
        }

        private static boolean isRaise(int action) {
            return action != AbstractHand.FOLD && action != AbstractHand.CALL;
        }

        private static boolean contains(int[] actions, int action) {
            for (int x : actions) {
                if (x == action) {
                    return true;
                }
            }
            return false;
        }

        private static int translate(AbstractHand hand, HandHistory.PublicAction a, double scale, double draw) {
            int[] legal = hand.legalActions();
            return switch (a.type()) {
                case FOLD -> legal[0] == AbstractHand.FOLD ? AbstractHand.FOLD : AbstractHand.CALL;
                case CHECK, CALL -> AbstractHand.CALL;
                default -> ActionTranslator.raise(hand, a.streetTotal() * scale, a.allIn(), draw);
            };
        }

        private static long mix(long z) {
            z = (z ^ (z >>> 30)) * 0xBF58_476D_1CE4_E5B9L;
            z = (z ^ (z >>> 27)) * 0x94D0_49BB_1331_11EBL;
            return z ^ (z >>> 31);
        }

        private static double unit(long bits) {
            return (bits >>> 11) * 0x1.0p-53;
        }
    }

    /**
     * The public ranges: how likely each player is to hold each pair of hole cards, given the
     * blueprint's play so far. Board cards are removed as they appear; nobody's private cards are.
     */
    static final class Ranges {
        private final CardBuckets abstraction;
        private final BlueprintTable table;
        private final int[] board;
        private final double[][] weights = new double[2][Cards.COMBOS];
        /** The opponent's range as an adapting player sees it: updated with tempered evidence. */
        private final double[] model = new double[Cards.COMBOS];
        private final int opponent;
        private final double temper;
        private int street = -1;
        private int[] buckets;

        Ranges(CardBuckets abstraction, BlueprintTable table, int[] board, int opponent, double temper) {
            this.abstraction = abstraction;
            this.table = table;
            this.board = board;
            this.opponent = opponent;
            this.temper = temper;
            java.util.Arrays.fill(weights[0], 1);
            java.util.Arrays.fill(weights[1], 1);
            java.util.Arrays.fill(model, 1);
        }

        /** An independent copy, for trying an action without changing these ranges. */
        Ranges copy() {
            Ranges out = new Ranges(abstraction, table, board, opponent, temper);
            for (int p = 0; p < 2; p++) {
                System.arraycopy(weights[p], 0, out.weights[p], 0, Cards.COMBOS);
            }
            System.arraycopy(model, 0, out.model, 0, Cards.COMBOS);
            out.street = street;
            out.buckets = buckets;
            return out;
        }

        /** Every hand's bucket on {@code street}, with that street's board cards taken out of the ranges. */
        int[] bucketsOn(int street) {
            if (street != this.street) {
                this.street = street;
                removeBoard(street == 0 ? 0 : street + 2);
                buckets = abstraction.rangeBuckets(street, board);
            }
            return buckets;
        }

        /**
         * The opponent's range for an adapting player: like the public range, but each action counts
         * as evidence about their cards only in part, {@code (1 − temper)·p + temper}. Live: do not
         * change it.
         */
        double[] model() {
            return model;
        }

        /** A player's public range, as the blueprint implies it. Live: do not change it. */
        double[] publicRange(int player) {
            return weights[player];
        }

        /** Multiplies the actor's range by the blueprint's chance of {@code action} with each hand. */
        void update(AbstractHand hand, int actor, int action, double floor) {
            update(hand, actor, action, floor, null);
        }

        /**
         * As {@link #update(AbstractHand, int, int, double)}, but with the chances {@code turn} gives
         * where it covers the hand (the blueprint's elsewhere).
         */
        void update(AbstractHand hand, int actor, int action, double floor, TurnSolver.Solution turn) {
            bucketsOn(hand.street());
            int[] legal = hand.legalActions();
            int choice = 0;
            while (legal[choice] != action) {
                choice++;
            }
            double[] byBucket = new double[256];
            boolean[] known = new boolean[256];
            double[] w = weights[actor];
            for (int c = 0; c < Cards.COMBOS; c++) {
                if (w[c] == 0) {
                    continue;
                }
                w[c] *= Math.max(chance(hand, legal, choice, c, turn, byBucket, known), floor);
            }
            if (actor == opponent) {
                for (int c = 0; c < Cards.COMBOS; c++) {
                    if (model[c] == 0) {
                        continue;
                    }
                    model[c] *= (1 - temper) * chance(hand, legal, choice, c, turn, byBucket, known) + temper;
                }
            }
        }

        /** The chance of {@code legal[choice]} with hand {@code c}: re-solved if covered, else the blueprint's. */
        private double chance(AbstractHand hand, int[] legal, int choice, int c, TurnSolver.Solution turn,
                double[] byBucket, boolean[] known) {
            if (turn != null) {
                double[] solved = turn.probabilities(hand, c);
                if (solved != null) {
                    return solved[choice];
                }
            }
            int b = buckets[c];
            if (!known[b]) {
                byBucket[b] = blueprintChance(hand, legal, choice, b);
                known[b] = true;
            }
            return byBucket[b];
        }

        /**
         * The blueprint's chance of {@code legal[choice]} for bucket {@code b}. Where the hand offers
         * a size the blueprint never had ({@link AbstractHand#EXTRA}), it uses the blueprint's own
         * actions, the extra size counting as the nearest of its raises.
         */
        private double blueprintChance(AbstractHand hand, int[] legal, int choice, int b) {
            int extraAt = -1;
            for (int i = 0; i < legal.length; i++) {
                if (legal[i] == AbstractHand.EXTRA) {
                    extraAt = i;
                }
            }
            if (extraAt < 0) {
                return table.strategyOrCall(hand.key(b), legal)[choice];
            }
            int[] tree = new int[legal.length - 1];
            for (int i = 0, k = 0; i < legal.length; i++) {
                if (i != extraAt) {
                    tree[k++] = legal[i];
                }
            }
            int action = legal[choice];
            if (action == AbstractHand.EXTRA) {
                long to = hand.raiseTo(AbstractHand.EXTRA);
                long best = Long.MAX_VALUE;
                for (int x : tree) {
                    if (x != AbstractHand.FOLD && x != AbstractHand.CALL && Math.abs(hand.raiseTo(x) - to) < best) {
                        best = Math.abs(hand.raiseTo(x) - to);
                        action = x;
                    }
                }
            }
            double[] probs = table.strategyOrCall(hand.key(b), tree);
            for (int i = 0; i < tree.length; i++) {
                if (tree[i] == action) {
                    return probs[i];
                }
            }
            return 0;
        }

        /** Both ranges once the turn card is out. */
        double[][] atTurn() {
            removeBoard(4);
            return new double[][] {weights[0].clone(), weights[1].clone()};
        }

        /** Both ranges once the whole board is out. */
        double[][] atRiver() {
            removeBoard(5);
            return new double[][] {weights[0].clone(), weights[1].clone()};
        }

        private void removeBoard(int shown) {
            long used = 0;
            for (int i = 0; i < shown; i++) {
                used |= 1L << board[i];
            }
            for (double[] w : new double[][] {weights[0], weights[1], model}) {
                for (int c = 0; c < Cards.COMBOS; c++) {
                    int[] hole = Cards.combo(c);
                    if ((used & (1L << hole[0] | 1L << hole[1])) != 0) {
                        w[c] = 0;
                    }
                }
            }
        }
    }
}
