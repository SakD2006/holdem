package com.saksham.poker.ai.blueprint;

import com.saksham.poker.ai.sim.FastHand;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.function.IntPredicate;

/**
 * Turn re-solving (`trainer/src/holdem/turn.rs`): when the turn card is dealt, solve the rest of the
 * hand, every river card included, for every pair of hole cards both players could hold, instead of
 * playing the blueprint's turn buckets. Libratus solved the last two betting rounds this way.
 *
 * <p>It is {@link RiverSolver} with one more level: when the turn's betting ends, the river is
 * dealt. Card removal is exact: a hand that holds the river card is left out of that card's branch,
 * and since two hands that share no card meet on exactly 44 of the 48 river cards, each branch counts
 * 1/44. The tree is kept once; each river card has its own regrets and strategy sums for the river
 * part of it, and the 48 cards are walked as independent jobs ({@link Parallel}). Their values are
 * added up in card order, so the solution does not depend on how the jobs were run.
 *
 * <p>The turn keeps all the blueprint's bet sizes. On the river the subgame allows only fold, call,
 * a pot-sized bet or raise and all-in: here the river only has to value the turn's actions, and it
 * is re-solved with every size ({@link RiverSolver}) once the real river card comes, from the ranges
 * this solution implies. Like {@link RiverSolver}, this is unsafe re-solving: it trusts the ranges.
 *
 * <p>The arithmetic follows the trainer's step by step, in single precision with double-precision
 * sums in the same places, so that the trainer's fixtures check it.
 */
public final class TurnSolver {

    /** Hands below this share of the likeliest hand's weight in both ranges are left out. */
    static final double HAND_FLOOR = 1e-3;
    /** River cards: the 48 not on a four-card board. */
    static final int RIVERS = 48;
    /** River cards two hands that share no card can meet: 48 less their four cards. */
    private static final float RIVERS_PER_PAIR = 44f;

    private static final int DECISION = 0;
    private static final int FOLD = 1;
    private static final int SHOWDOWN = 2;
    private static final int DEAL = 3;

    private TurnSolver() {
    }

    private static final class Node {
        int kind;
        int player;
        int[] actions;
        int[] children;
        int folder;
        /** Big blinds the folder loses, or each player's stake at a showdown. */
        float amount;
        /** At a decision, its table among the turn's or each river card's; at a deal, which deal. */
        int slot;
        /** At a deal, the first node of the river. */
        int child;
    }

    /** A decision's regrets and strategy sums, per action, per hand (action-major). */
    private static final class Table {
        final float[] regrets;
        final float[] sums;

        Table(int actions, int n) {
            regrets = new float[actions * n];
            sums = new float[actions * n];
        }

        /** Regret matching: the current strategy, per action, per hand. */
        float[] strategy(int actions, int n) {
            float[] total = new float[n];
            for (int a = 0; a < actions; a++) {
                for (int e = 0; e < n; e++) {
                    total[e] += Math.max(regrets[a * n + e], 0f);
                }
            }
            float uniform = 1f / actions;
            float[] strategy = new float[actions * n];
            for (int a = 0; a < actions; a++) {
                for (int e = 0; e < n; e++) {
                    float t = total[e];
                    strategy[a * n + e] = t > 0 ? Math.max(regrets[a * n + e], 0f) / t : uniform;
                }
            }
            return strategy;
        }

        double[] average(int actions, int n, int h) {
            double[] out = new double[actions];
            double total = 0;
            for (int a = 0; a < actions; a++) {
                out[a] = Math.max(0, (double) sums[a * n + h]);
                total += out[a];
            }
            for (int a = 0; a < actions; a++) {
                out[a] = total > 0 ? out[a] / total : 1.0 / actions;
            }
            return out;
        }

        void discount(float positive, float average) {
            for (int i = 0; i < regrets.length; i++) {
                regrets[i] *= regrets[i] > 0 ? positive : 0.5f;
            }
            for (int i = 0; i < sums.length; i++) {
                sums[i] *= average;
            }
        }
    }

    /** The hands of a turn subgame, and each river card's showdown order among them. */
    private static final class Hands {
        final int[] combo;
        final int[][] cards;
        /** For each card, the hands that hold it. */
        final int[][] holding;
        final River[] rivers;

        Hands(int[] board, IntPredicate keep) {
            long used = 0;
            for (int i = 0; i < 4; i++) {
                used |= 1L << board[i];
            }
            List<Integer> kept = new ArrayList<>();
            for (int i = 0; i < Cards.COMBOS; i++) {
                int[] hole = Cards.combo(i);
                if ((used & (1L << hole[0] | 1L << hole[1])) == 0 && keep.test(i)) {
                    kept.add(i);
                }
            }
            int n = kept.size();
            combo = new int[n];
            cards = new int[n][];
            for (int h = 0; h < n; h++) {
                combo[h] = kept.get(h);
                cards[h] = Cards.combo(combo[h]);
            }
            int[] count = new int[52];
            for (int[] c : cards) {
                count[c[0]]++;
                count[c[1]]++;
            }
            holding = new int[52][];
            for (int c = 0; c < 52; c++) {
                holding[c] = new int[count[c]];
            }
            int[] filled = new int[52];
            for (int h = 0; h < n; h++) {
                holding[cards[h][0]][filled[cards[h][0]]++] = h;
                holding[cards[h][1]][filled[cards[h][1]]++] = h;
            }
            rivers = new River[RIVERS];
            int r = 0;
            for (int card = 0; card < 52; card++) {
                if ((used & 1L << card) == 0) {
                    rivers[r++] = new River(board, card, cards);
                }
            }
        }

        int size() {
            return combo.length;
        }

        /** For each hand, the opponent weight on hands that share no card with it. */
        float[] compatible(float[] opponent) {
            double total = 0;
            for (float w : opponent) {
                total += w;
            }
            double[] perCard = new double[52];
            for (int c = 0; c < 52; c++) {
                double sum = 0;
                for (int h : holding[c]) {
                    sum += opponent[h];
                }
                perCard[c] = sum;
            }
            float[] out = new float[size()];
            for (int h = 0; h < out.length; h++) {
                out[h] = (float) (total - perCard[cards[h][0]] - perCard[cards[h][1]]) + opponent[h];
            }
            return out;
        }

        /** The value at a fold, per unit lost; on river card {@code r} (or none, −1). */
        float[] foldValue(int r, float[] opponent) {
            float[] out = compatible(opponent);
            if (r >= 0) {
                float[] mask = rivers[r].mask;
                for (int h = 0; h < out.length; h++) {
                    out[h] *= mask[h];
                }
            }
            return out;
        }

        /**
         * On river card {@code r}, for each hand that misses it, (opponent weight it beats) − (weight
         * that beats it), card removal included. With hands sorted by strength, the weight below a
         * hand's run of equal hands is a prefix sum, less the prefix sums of the hands that hold
         * either of its cards (no other hand holds both); the weight above it likewise.
         */
        float[] showdown(int r, float[] opponent) {
            River river = rivers[r];
            int m = river.order.length;
            float[] weights = new float[m];
            for (int k = 0; k < m; k++) {
                weights[k] = opponent[river.order[k]];
            }
            double[] below = new double[m + 1];
            for (int k = 0; k < m; k++) {
                below[k + 1] = below[k] + weights[k];
            }
            double[] cardBelow = new double[river.byCard.length + 52];
            for (int c = 0; c < 52; c++) {
                int from = river.cardStart[c];
                int to = river.cardStart[c + 1];
                double sum = 0;
                cardBelow[from + c] = 0;
                for (int t = 0; t < to - from; t++) {
                    sum += weights[river.byCard[from + t]];
                    cardBelow[from + c + t + 1] = sum;
                }
            }
            double total = below[m];
            float[] out = new float[size()];
            for (int k = 0; k < m; k++) {
                int i = river.order[k];
                int ca = cards[i][0];
                int cb = cards[i][1];
                double weaker = below[river.start[k]] - cardBelow[river.firstA[k]] - cardBelow[river.firstB[k]];
                double aboveA = cardBelow[river.cardStart[ca + 1] + ca] - cardBelow[river.lastA[k]];
                double aboveB = cardBelow[river.cardStart[cb + 1] + cb] - cardBelow[river.lastB[k]];
                double stronger = (total - below[river.end[k]]) - aboveA - aboveB;
                out[i] = (float) (weaker - stronger);
            }
            return out;
        }

        /** Turn weights on river card {@code r}, without the hands that hold it. */
        float[] onRiver(int r, float[] weights) {
            float[] mask = rivers[r].mask;
            float[] out = new float[weights.length];
            for (int h = 0; h < out.length; h++) {
                out[h] = weights[h] * mask[h];
            }
            return out;
        }
    }

    /** One river card: who misses it, and the hands that do in order of strength. */
    private static final class River {
        final int card;
        /** 1 where a hand misses this card, 0 where it holds it. */
        final float[] mask;
        /** Hands that miss the card, from weakest to strongest on the full board. */
        final int[] order;
        /** For each card, the positions in {@code order} of the hands that hold it. */
        final int[] byCard;
        final int[] cardStart = new int[53];
        /** For each position: where its run of equal hands starts and ends, and prefix-sum slots. */
        final int[] start;
        final int[] end;
        final int[] firstA;
        final int[] firstB;
        final int[] lastA;
        final int[] lastB;

        River(int[] board, int card, int[][] cards) {
            this.card = card;
            int n = cards.length;
            mask = new float[n];
            int[] scores = new int[n];
            int[] seven = {0, 0, board[0], board[1], board[2], board[3], card};
            List<Integer> valid = new ArrayList<>();
            for (int h = 0; h < n; h++) {
                if (cards[h][0] != card && cards[h][1] != card) {
                    mask[h] = 1;
                    seven[0] = cards[h][0];
                    seven[1] = cards[h][1];
                    scores[h] = FastHand.score(seven, 7);
                    valid.add(h);
                }
            }
            Integer[] sorted = valid.toArray(new Integer[0]);
            Arrays.sort(sorted, (a, b) -> Integer.compare(scores[a], scores[b])); // stable, as in the trainer
            int m = sorted.length;
            order = new int[m];
            for (int k = 0; k < m; k++) {
                order[k] = sorted[k];
            }
            int[][] lists = new int[52][];
            int[] count = new int[52];
            for (int k = 0; k < m; k++) {
                count[cards[order[k]][0]]++;
                count[cards[order[k]][1]]++;
            }
            for (int c = 0; c < 52; c++) {
                lists[c] = new int[count[c]];
            }
            int[] filled = new int[52];
            for (int k = 0; k < m; k++) {
                for (int c : cards[order[k]]) {
                    lists[c][filled[c]++] = k;
                }
            }
            byCard = new int[2 * m];
            int at = 0;
            for (int c = 0; c < 52; c++) {
                cardStart[c] = at;
                System.arraycopy(lists[c], 0, byCard, at, lists[c].length);
                at += lists[c].length;
            }
            cardStart[52] = at;
            start = new int[m];
            end = new int[m];
            firstA = new int[m];
            firstB = new int[m];
            lastA = new int[m];
            lastB = new int[m];
            int s = 0;
            while (s < m) {
                int e = s;
                while (e < m && scores[order[e]] == scores[order[s]]) {
                    e++;
                }
                for (int k = s; k < e; k++) {
                    int a = cards[order[k]][0];
                    int b = cards[order[k]][1];
                    start[k] = s;
                    end[k] = e;
                    firstA[k] = before(lists, a, s);
                    firstB[k] = before(lists, b, s);
                    lastA[k] = before(lists, a, e);
                    lastB[k] = before(lists, b, e);
                }
                s = e;
            }
        }

        /** The prefix-sum slot of card {@code c} before position {@code k}: one extra slot per card. */
        private int before(int[][] lists, int c, int k) {
            int[] list = lists[c];
            int below = 0;
            while (below < list.length && list[below] < k) {
                below++;
            }
            return cardStart[c] + c + below;
        }
    }

    /** A solved turn: for every turn decision, each hand's average strategy. */
    public static final class Solution {
        private final Map<Long, Integer> index;
        private final List<Node> nodes;
        private final Table[] turn;
        /** Each river card's tables, kept only when asked for ({@link #exploitability}). */
        private final Table[][] rivers;
        private final int[] handOfCombo;
        private final int hands;
        private final int[] board;

        private Solution(Map<Long, Integer> index, List<Node> nodes, Table[] turn, Table[][] rivers,
                int[] handOfCombo, int hands, int[] board) {
            this.index = index;
            this.nodes = nodes;
            this.turn = turn;
            this.rivers = rivers;
            this.handOfCombo = handOfCombo;
            this.hands = hands;
            this.board = board;
        }

        /**
         * The average strategy of hand {@code combo} at turn decision {@code state}, in the order of
         * its legal actions, or {@code null} if {@code state} is not a turn decision of this subgame or
         * the hand was left out.
         */
        public double[] probabilities(AbstractHand state, int combo) {
            if (state.street() != 2) {
                return null;
            }
            Integer at = index.get(state.nodeKey());
            int hand = handOfCombo[combo];
            if (at == null || hand < 0) {
                return null;
            }
            Node node = nodes.get(at);
            return turn[node.slot].average(node.actions.length, hands, hand);
        }

        /**
         * How much the average strategy could be beaten inside this subgame, per unit of joint range
         * weight, in big blinds. Needs a solution solved with its river tables kept.
         */
        public double exploitability(double[][] ranges) {
            if (rivers == null) {
                throw new IllegalStateException("This solution was solved without keeping its river tables.");
            }
            Hands set = new Hands(board, c -> handOfCombo[c] >= 0);
            float[][] r = new float[2][set.size()];
            for (int p = 0; p < 2; p++) {
                for (int h = 0; h < set.size(); h++) {
                    r[p][h] = (float) ranges[p][set.combo[h]];
                }
            }
            double total = 0;
            for (int me = 0; me < 2; me++) {
                float[] best = bestResponse(0, -1, me, r[1 - me], set);
                for (int h = 0; h < set.size(); h++) {
                    total += (double) best[h] * (double) r[me][h];
                }
            }
            float[] compatible = set.compatible(r[1]);
            double mass = 0;
            for (int h = 0; h < set.size(); h++) {
                mass += (double) compatible[h] * (double) r[0][h];
            }
            return mass > 0 ? total / (2 * mass) : 0;
        }

        private float[] bestResponse(int at, int river, int me, float[] opponent, Hands set) {
            Node node = nodes.get(at);
            int n = set.size();
            switch (node.kind) {
                case FOLD -> {
                    float sign = node.folder == me ? -node.amount : node.amount;
                    float[] out = set.foldValue(river, opponent);
                    for (int h = 0; h < n; h++) {
                        out[h] = sign * out[h];
                    }
                    return out;
                }
                case SHOWDOWN -> {
                    float[] out = set.showdown(river, opponent);
                    for (int h = 0; h < n; h++) {
                        out[h] = node.amount * out[h];
                    }
                    return out;
                }
                case DEAL -> {
                    float[] out = new float[n];
                    for (int r = 0; r < RIVERS; r++) {
                        float[] v = bestResponse(node.child, r, me, set.onRiver(r, opponent), set);
                        for (int h = 0; h < n; h++) {
                            out[h] += v[h];
                        }
                    }
                    for (int h = 0; h < n; h++) {
                        out[h] /= RIVERS_PER_PAIR;
                    }
                    return out;
                }
                default -> {
                    if (node.player == me) {
                        float[] best = new float[n];
                        Arrays.fill(best, Float.NEGATIVE_INFINITY);
                        for (int child : node.children) {
                            float[] v = bestResponse(child, river, me, opponent, set);
                            for (int h = 0; h < n; h++) {
                                best[h] = Math.max(best[h], v[h]);
                            }
                        }
                        return best;
                    }
                    Table table = river >= 0 ? rivers[river][node.slot] : turn[node.slot];
                    double[][] averages = new double[n][];
                    for (int h = 0; h < n; h++) {
                        averages[h] = table.average(node.actions.length, n, h);
                    }
                    float[] value = new float[n];
                    for (int a = 0; a < node.children.length; a++) {
                        float[] reach = new float[n];
                        for (int h = 0; h < n; h++) {
                            reach[h] = opponent[h] * (float) averages[h][a];
                        }
                        float[] v = bestResponse(node.children[a], river, me, reach, set);
                        for (int h = 0; h < n; h++) {
                            value[h] += v[h];
                        }
                    }
                    return value;
                }
            }
        }
    }

    /**
     * Solves the subgame that starts at {@code root} (on the turn, before anyone acts) for
     * {@code iterations} rounds of discounted CFR. {@code board} holds the four cards out (at least);
     * {@code ranges[p][combo]} is how likely player {@code p} is to hold each pair of hole cards, up
     * to a constant. The river cards are walked as jobs of {@code parallel}.
     *
     * @param keepRivers whether the solution keeps every river card's tables, which only
     *     {@link Solution#exploitability} needs (they take about as much memory as the solve)
     */
    public static Solution solve(AbstractHand root, int[] board, double[][] ranges, int iterations,
            Parallel parallel, boolean keepRivers) {
        return solveCore(root, board, ranges, iterations, parallel, keepRivers, -1, null, null);
    }

    /** Which gadget safe re-solving uses ({@link #solveSafe}). */
    public enum Safety {
        /** Each opponent hand may take its allowed value instead of playing. */
        RESOLVE,
        /** The opponent plays the hands that gain most over their allowed values. */
        MAXMARGIN
    }

    /**
     * Safe turn re-solving (`turn::solve_safe` in the trainer): the subgame does not trust
     * {@code opponent}'s range. Each of that player's hands may win at most what it could win
     * against the blueprint ({@code buckets}, {@code table}) by playing perfectly from here, over the
     * blueprint's whole tree. With {@link Safety#MAXMARGIN} the opponent chooses which hands to play
     * by how much each could win over that value, per unit of the bot's weight against it, and the
     * bot makes the largest margin as small as it can; the believed range then plays no part.
     */
    public static Solution solveSafe(AbstractHand root, int[] board, double[][] ranges, int iterations,
            Parallel parallel, boolean keepRivers, int opponent, Safety safety, CardBuckets buckets,
            BlueprintTable table) {
        int[] four = Arrays.copyOf(board, 4);
        return solveCore(root, board, ranges, iterations, parallel, keepRivers, opponent, safety,
                (set, botReach) -> blueprintValues(root, four, set, 1 - opponent, botReach, buckets, table, parallel));
    }

    /** What each hand of the gadget's player may win, given the subgame's hands and the bot's weights. */
    @FunctionalInterface
    private interface Allowed {
        float[] values(Hands set, float[] botReach);
    }

    /**
     * For each hand of the bot's opponent, its best-response counterfactual value at turn state
     * {@code state} against the bot ({@code bot}, reaching here with {@code botReach}) playing the
     * blueprint, over the blueprint's whole tree.
     */
    private static float[] blueprintValues(AbstractHand state, int[] four, Hands set, int bot, float[] botReach,
            CardBuckets buckets, BlueprintTable table, Parallel parallel) {
        int[] board = {four[0], four[1], four[2], four[3], 0};
        return bestAgainstBlueprint(state, set, -1, bot, botReach, buckets.rangeBuckets(2, board), board, buckets,
                table, parallel);
    }

    private static float[] bestAgainstBlueprint(AbstractHand state, Hands set, int river, int bot, float[] botReach,
            int[] stateBuckets, int[] board, CardBuckets buckets, BlueprintTable table, Parallel parallel) {
        int n = set.size();
        float bb = AbstractHand.BIG_BLIND;
        if (none(botReach)) {
            return new float[n];
        }
        boolean terminal = state.terminal();
        if (river < 0 && (state.street() == 3 || (terminal && state.folder() < 0))) {
            float[][] cards = new float[RIVERS][];
            parallel.forEach(RIVERS, r -> {
                int[] five = {board[0], board[1], board[2], board[3], set.rivers[r].card};
                cards[r] = bestAgainstBlueprint(state, set, r, bot, set.onRiver(r, botReach),
                        buckets.rangeBuckets(3, five), five, buckets, table, Parallel.SEQUENTIAL);
            });
            // Added in card order, so the sum is the same however the cards were run.
            float[] out = new float[n];
            for (float[] v : cards) {
                for (int h = 0; h < n; h++) {
                    out[h] += v[h];
                }
            }
            for (int h = 0; h < n; h++) {
                out[h] /= RIVERS_PER_PAIR;
            }
            return out;
        }
        if (terminal) {
            float[] v;
            if (state.folder() >= 0) {
                float lost = state.committed(state.folder()) / bb;
                float sign = state.folder() == bot ? lost : -lost;
                v = set.foldValue(river, botReach);
                for (int h = 0; h < n; h++) {
                    v[h] *= sign;
                }
            } else {
                v = set.showdown(river, botReach);
                float stake = Math.min(state.committed(0), state.committed(1)) / bb;
                for (int h = 0; h < n; h++) {
                    v[h] *= stake;
                }
            }
            return v;
        }
        int[] legal = state.legalActions();
        if (state.toAct() == bot) {
            Map<Integer, double[]> byBucket = new HashMap<>();
            double[][] probs = new double[n][];
            for (int h = 0; h < n; h++) {
                int b = stateBuckets[set.combo[h]];
                probs[h] = byBucket.computeIfAbsent(b, x -> table.strategyOrCall(state.key(x), legal));
            }
            float[] out = new float[n];
            for (int a = 0; a < legal.length; a++) {
                float[] reach = new float[n];
                for (int h = 0; h < n; h++) {
                    reach[h] = botReach[h] * (float) probs[h][a];
                }
                float[] v = bestAgainstBlueprint(state.apply(legal[a]), set, river, bot, reach, stateBuckets, board,
                        buckets, table, parallel);
                for (int h = 0; h < n; h++) {
                    out[h] += v[h];
                }
            }
            return out;
        }
        float[] best = new float[n];
        Arrays.fill(best, Float.NEGATIVE_INFINITY);
        for (int action : legal) {
            float[] v = bestAgainstBlueprint(state.apply(action), set, river, bot, botReach, stateBuckets, board,
                    buckets, table, parallel);
            for (int h = 0; h < n; h++) {
                best[h] = Math.max(best[h], v[h]);
            }
        }
        return best;
    }

    /** The re-solving gadget, as in the trainer: see {@code Gadget} in `turn.rs`. */
    private static final class Gadget {
        final int player;
        final Safety safety;
        final float[] values;
        final float[] mass;
        final Table table;

        Gadget(int player, Safety safety, float[] values, float[] mass, int n) {
            this.player = player;
            this.safety = safety;
            this.values = values;
            this.mass = mass;
            this.table = new Table(safety == Safety.RESOLVE ? 2 : 1, n);
        }

        float[] choice(int n) {
            if (safety == Safety.RESOLVE) {
                return table.strategy(2, n);
            }
            float total = 0;
            for (float r : table.regrets) {
                total += Math.max(r, 0f);
            }
            float[] q = new float[n];
            for (int h = 0; h < n; h++) {
                q[h] = total > 0 ? Math.max(table.regrets[h], 0f) / total : 1f / n;
            }
            return q;
        }

        /** The weights the player enters the subgame with, and those its average strategy is kept with. */
        float[][] entering(float[] range, float[] choice) {
            int n = range.length;
            float[] w = new float[n];
            if (safety == Safety.RESOLVE) {
                for (int h = 0; h < n; h++) {
                    w[h] = range[h] * choice[h];
                }
                return new float[][] {w, w};
            }
            for (int h = 0; h < n; h++) {
                w[h] = mass[h] > 0 ? choice[h] / mass[h] : 0;
            }
            return new float[][] {w, range.clone()};
        }

        void update(float[] value, float[] choice, float[] range) {
            int n = value.length;
            if (safety == Safety.RESOLVE) {
                for (int h = 0; h < n; h++) {
                    float play = choice[h];
                    float take = choice[n + h];
                    float mixed = play * value[h] + take * values[h];
                    table.regrets[h] += value[h] - mixed;
                    table.regrets[n + h] += values[h] - mixed;
                    table.sums[h] += range[h] * play;
                    table.sums[n + h] += range[h] * take;
                }
                return;
            }
            float[] margin = new float[n];
            float mixed = 0;
            for (int h = 0; h < n; h++) {
                margin[h] = mass[h] > 0 ? (value[h] - values[h]) / mass[h] : -Float.MAX_VALUE;
            }
            for (int h = 0; h < n; h++) {
                if (mass[h] > 0) {
                    mixed += choice[h] * margin[h];
                }
            }
            for (int h = 0; h < n; h++) {
                if (mass[h] > 0) {
                    table.regrets[h] += margin[h] - mixed;
                    table.sums[h] += choice[h];
                }
            }
        }
    }

    private static Solution solveCore(AbstractHand root, int[] board, double[][] ranges, int iterations,
            Parallel parallel, boolean keepRivers, int gadgetPlayer, Safety safety, Allowed allowed) {
        if (root.street() != 2) {
            throw new IllegalArgumentException("Turn re-solving starts on the turn.");
        }
        double[] floor = new double[2];
        for (int p = 0; p < 2; p++) {
            double max = 0;
            for (double w : ranges[p]) {
                max = Math.max(max, w);
            }
            floor[p] = HAND_FLOOR * max;
        }
        int[] four = Arrays.copyOf(board, 4);
        Hands set = new Hands(four, c -> ranges[0][c] > floor[0] || ranges[1][c] > floor[1]);
        int n = set.size();
        Tree tree = new Tree();
        tree.build(root, false);
        int[] handOfCombo = new int[Cards.COMBOS];
        Arrays.fill(handOfCombo, -1);
        for (int h = 0; h < n; h++) {
            handOfCombo[set.combo[h]] = h;
        }
        float[][] reach = new float[2][n];
        for (int p = 0; p < 2; p++) {
            for (int h = 0; h < n; h++) {
                reach[p][h] = (float) ranges[p][set.combo[h]];
            }
        }
        Table[] turn = new Table[tree.turn.size()];
        for (int i = 0; i < turn.length; i++) {
            turn[i] = new Table(tree.turn.get(i), n);
        }
        Table[][] rivers = new Table[RIVERS][tree.river.size()];
        for (int r = 0; r < RIVERS; r++) {
            for (int i = 0; i < tree.river.size(); i++) {
                rivers[r][i] = new Table(tree.river.get(i), n);
            }
        }
        Walker walker = new Walker(tree.nodes, set, tree.deals, parallel);
        Gadget gadget = gadgetPlayer < 0 ? null
                : new Gadget(gadgetPlayer, safety, allowed.values(set, reach[1 - gadgetPlayer]),
                        set.compatible(reach[1 - gadgetPlayer]), n);
        for (int t = 1; t <= iterations; t++) {
            for (int traverser = 0; traverser < 2; traverser++) {
                float[] own = reach[traverser];
                float[] opponent = reach[1 - traverser];
                float[] choice = null;
                if (gadget != null) {
                    // The gadget's player enters the subgame with the weights the gadget chooses.
                    choice = gadget.choice(n);
                    float[][] entering = gadget.entering(reach[gadget.player], choice);
                    if (gadget.player == traverser) {
                        own = entering[1];
                    } else {
                        opponent = entering[0];
                    }
                }
                float[][][] dealt = walker.rivers(turn, rivers, traverser, own, opponent);
                float[] value = walker.turn(turn, dealt, 0, traverser, own, opponent);
                if (gadget != null && gadget.player == traverser) {
                    gadget.update(value, choice, reach[traverser]);
                }
            }
            double x = t;
            float positive = (float) (Math.pow(x, 1.5) / (Math.pow(x, 1.5) + 1.0));
            double ratio = x / (x + 1.0);
            float average = (float) (ratio * ratio);
            for (Table table : turn) {
                table.discount(positive, average);
            }
            if (gadget != null) {
                gadget.table.discount(positive, average);
            }
            parallel.forEach(RIVERS, r -> {
                for (Table table : rivers[r]) {
                    table.discount(positive, average);
                }
            });
        }
        return new Solution(tree.index, tree.nodes, turn, keepRivers ? rivers : null, handOfCombo, n, four);
    }

    /** As {@link #solve(AbstractHand, int[], double[][], int, Parallel, boolean)}, without the river tables. */
    public static Solution solve(AbstractHand root, int[] board, double[][] ranges, int iterations, Parallel parallel) {
        return solve(root, board, ranges, iterations, parallel, false);
    }

    /** The actions kept at a river decision: fold, call, all-in and the pot-sized raise where there is one. */
    private static int[] riverActions(AbstractHand state) {
        int[] legal = state.legalActions();
        boolean hasPot = false;
        for (int a : legal) {
            hasPot |= a == AbstractHand.RAISE + 1;
        }
        int potSized = hasPot ? AbstractHand.RAISE + 1 : AbstractHand.RAISE;
        int[] out = new int[legal.length];
        int k = 0;
        for (int a : legal) {
            if (a == AbstractHand.FOLD || a == AbstractHand.CALL || a == AbstractHand.ALL_IN || a == potSized) {
                out[k++] = a;
            }
        }
        return Arrays.copyOf(out, k);
    }

    /** The subgame's shape: its nodes, the turn decisions by key, each table's action count, the deals. */
    private static final class Tree {
        final List<Node> nodes = new ArrayList<>();
        final Map<Long, Integer> index = new HashMap<>();
        final List<Integer> turn = new ArrayList<>();
        final List<Integer> river = new ArrayList<>();
        int deals;

        int build(AbstractHand state, boolean onRiver) {
            int at = nodes.size();
            Node node = new Node();
            nodes.add(node);
            boolean allInShowdown = state.terminal() && state.folder() < 0;
            if (!onRiver && (state.street() == 3 || allInShowdown)) {
                node.kind = DEAL;
                node.slot = deals++;
                node.child = build(state, true);
                return at;
            }
            float bb = AbstractHand.BIG_BLIND;
            if (state.terminal()) {
                if (state.folder() >= 0) {
                    node.kind = FOLD;
                    node.folder = state.folder();
                    node.amount = state.committed(state.folder()) / bb;
                } else {
                    node.kind = SHOWDOWN;
                    node.amount = Math.min(state.committed(0), state.committed(1)) / bb;
                }
                return at;
            }
            node.kind = DECISION;
            node.player = state.toAct();
            node.actions = state.street() == 3 ? riverActions(state) : state.legalActions();
            List<Integer> tables = onRiver ? river : turn;
            tables.add(node.actions.length);
            node.slot = tables.size() - 1;
            if (!onRiver) {
                index.put(state.nodeKey(), at);
            }
            node.children = new int[node.actions.length];
            for (int a = 0; a < node.actions.length; a++) {
                node.children[a] = build(state.apply(node.actions[a]), onRiver);
            }
            return at;
        }
    }

    /** One discounted-CFR walk: a child of a decision, walked with the given weights. */
    @FunctionalInterface
    private interface Child {
        float[] walk(int at, float[] own, float[] opponent);
    }

    /** One CFR step at a decision with table {@code table}; the traverser's value of each hand. */
    private static float[] decide(Table table, int player, int traverser, int[] children, float[] own,
            float[] opponent, Child child) {
        int n = own.length;
        int actions = children.length;
        float[] strategy = table.strategy(actions, n);
        float[] value = new float[n];
        if (player == traverser) {
            float[][] values = new float[actions][];
            for (int a = 0; a < actions; a++) {
                float[] reach = new float[n];
                for (int h = 0; h < n; h++) {
                    reach[h] = own[h] * strategy[a * n + h];
                }
                float[] v = child.walk(children[a], reach, opponent);
                for (int h = 0; h < n; h++) {
                    value[h] += strategy[a * n + h] * v[h];
                }
                values[a] = v;
            }
            for (int a = 0; a < actions; a++) {
                float[] v = values[a];
                for (int h = 0; h < n; h++) {
                    table.regrets[a * n + h] += v[h] - value[h];
                    table.sums[a * n + h] += own[h] * strategy[a * n + h];
                }
            }
        } else {
            for (int a = 0; a < actions; a++) {
                float[] reach = new float[n];
                for (int h = 0; h < n; h++) {
                    reach[h] = opponent[h] * strategy[a * n + h];
                }
                float[] v = child.walk(children[a], own, reach);
                for (int h = 0; h < n; h++) {
                    value[h] += v[h];
                }
            }
        }
        return value;
    }

    private static boolean none(float[] weights) {
        for (float w : weights) {
            if (w != 0) {
                return false;
            }
        }
        return true;
    }

    /**
     * Walks the tree for one player's update, in two passes. The turn's strategy does not change
     * during a walk, so the weights that reach each deal are known in advance: first each river card
     * is walked on its own ({@link #rivers}), from the root through the turn's strategy into that
     * card's river, updating its tables; then the turn is walked once ({@link #turn}), adding up at
     * each deal what the river cards returned.
     */
    private static final class Walker {
        private final List<Node> nodes;
        private final Hands set;
        private final int deals;
        private final Parallel parallel;

        Walker(List<Node> nodes, Hands set, int deals, Parallel parallel) {
            this.nodes = nodes;
            this.set = set;
            this.deals = deals;
            this.parallel = parallel;
        }

        /** What each river card's walk returned at each deal: {@code [card][deal]}, null where no weight reached. */
        float[][][] rivers(Table[] turn, Table[][] rivers, int traverser, float[] own, float[] opponent) {
            int n = set.size();
            float[][] strategies = new float[turn.length][];
            for (int i = 0; i < turn.length; i++) {
                strategies[i] = turn[i].strategy(turn[i].regrets.length / n, n);
            }
            float[][][] dealt = new float[RIVERS][][];
            parallel.forEach(RIVERS, r -> {
                float[][] out = new float[deals][];
                toRiver(rivers[r], r, strategies, 0, traverser, own, opponent, out);
                dealt[r] = out;
            });
            return dealt;
        }

        private void toRiver(Table[] tables, int r, float[][] strategies, int at, int traverser, float[] own,
                float[] opponent, float[][] out) {
            if (none(opponent)) {
                return;
            }
            Node node = nodes.get(at);
            if (node.kind == DEAL) {
                out[node.slot] = river(tables, r, node.child, traverser, set.onRiver(r, own), set.onRiver(r, opponent));
            } else if (node.kind == DECISION) {
                int n = own.length;
                float[] strategy = strategies[node.slot];
                for (int a = 0; a < node.children.length; a++) {
                    float[] reach = new float[n];
                    float[] from = node.player == traverser ? own : opponent;
                    for (int h = 0; h < n; h++) {
                        reach[h] = from[h] * strategy[a * n + h];
                    }
                    if (node.player == traverser) {
                        toRiver(tables, r, strategies, node.children[a], traverser, reach, opponent, out);
                    } else {
                        toRiver(tables, r, strategies, node.children[a], traverser, own, reach, out);
                    }
                }
            }
        }

        float[] turn(Table[] tables, float[][][] dealt, int at, int traverser, float[] own, float[] opponent) {
            int n = set.size();
            if (none(opponent)) {
                return new float[n];
            }
            Node node = nodes.get(at);
            switch (node.kind) {
                case FOLD -> {
                    float sign = node.folder == traverser ? -node.amount : node.amount;
                    float[] v = set.foldValue(-1, opponent);
                    for (int h = 0; h < n; h++) {
                        v[h] *= sign;
                    }
                    return v;
                }
                case DEAL -> {
                    // Added in card order, so the sum is the same however the cards were run.
                    float[] out = new float[n];
                    for (float[][] card : dealt) {
                        float[] v = card[node.slot];
                        if (v != null) {
                            for (int h = 0; h < n; h++) {
                                out[h] += v[h];
                            }
                        }
                    }
                    for (int h = 0; h < n; h++) {
                        out[h] /= RIVERS_PER_PAIR;
                    }
                    return out;
                }
                case DECISION -> {
                    return decide(tables[node.slot], node.player, traverser, node.children, own, opponent,
                            (c, o, p) -> turn(tables, dealt, c, traverser, o, p));
                }
                default -> throw new IllegalStateException("Showdowns are on the river.");
            }
        }

        private float[] river(Table[] tables, int r, int at, int traverser, float[] own, float[] opponent) {
            int n = set.size();
            if (none(opponent)) {
                return new float[n];
            }
            Node node = nodes.get(at);
            switch (node.kind) {
                case FOLD -> {
                    float sign = node.folder == traverser ? -node.amount : node.amount;
                    float[] v = set.foldValue(r, opponent);
                    for (int h = 0; h < n; h++) {
                        v[h] *= sign;
                    }
                    return v;
                }
                case SHOWDOWN -> {
                    float[] v = set.showdown(r, opponent);
                    for (int h = 0; h < n; h++) {
                        v[h] *= node.amount;
                    }
                    return v;
                }
                case DECISION -> {
                    return decide(tables[node.slot], node.player, traverser, node.children, own, opponent,
                            (c, o, p) -> river(tables, r, c, traverser, o, p));
                }
                default -> throw new IllegalStateException("The river is dealt once.");
            }
        }
    }
}
