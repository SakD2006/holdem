package com.saksham.poker.ai.blueprint;

import com.saksham.poker.ai.sim.FastHand;
import java.util.random.RandomGenerator;

/**
 * How often every pair of hole cards beats every other at showdown on one board, ties counting
 * half: {@link RangeEquity} for all 1,326 hands at once. Local best response asks for the
 * strategy's play with every hand it could hold, and each of those needs its winning chances, so
 * they are worked out once per board instead of once per hand.
 *
 * <p>Exact on the river and the turn, as {@link RangeEquity} is. On the flop every pair shares one
 * sample of run-outs, skipping those that use one of its cards.
 */
final class WinTable {

    /** Random run-outs on the flop, as many as {@link RangeEquity} uses. */
    static final int FLOP_RUNOUTS = 60;

    /** Points (1 a win, 0.5 a tie) of hand h against hand c, at [h][c]. */
    private final float[][] points;
    /** Run-outs counted for each pair; null when every pair counts the same number. */
    private final byte[][] counted;
    private final int everyPair;

    private WinTable(float[][] points, byte[][] counted, int everyPair) {
        this.points = points;
        this.counted = counted;
        this.everyPair = everyPair;
    }

    /**
     * The table for the first {@code shown} cards of {@code board} (3, 4 or 5); {@code random}
     * draws the flop's run-outs.
     */
    static WinTable of(int[] board, int shown, RandomGenerator random) {
        if (shown < 3 || shown > 5) {
            throw new IllegalArgumentException("A win table needs a flop, turn or river, not " + shown + " cards.");
        }
        long used = 0;
        for (int i = 0; i < shown; i++) {
            used |= 1L << board[i];
        }
        int[][] runouts;
        if (shown == 5) {
            runouts = new int[][] {{}};
        } else if (shown == 4) {
            runouts = new int[52 - 4][];
            int n = 0;
            for (int c = 0; c < 52; c++) {
                if ((used & 1L << c) == 0) {
                    runouts[n++] = new int[] {c};
                }
            }
        } else {
            runouts = new int[FLOP_RUNOUTS][];
            for (int r = 0; r < runouts.length; r++) {
                long taken = used;
                runouts[r] = new int[2];
                for (int k = 0; k < 2; k++) {
                    int c;
                    do {
                        c = random.nextInt(52);
                    } while ((taken & 1L << c) != 0);
                    taken |= 1L << c;
                    runouts[r][k] = c;
                }
            }
        }
        long[] masks = new long[Cards.COMBOS];
        for (int c = 0; c < Cards.COMBOS; c++) {
            int[] h = Cards.combo(c);
            masks[c] = 1L << h[0] | 1L << h[1];
        }
        float[][] points = new float[Cards.COMBOS][Cards.COMBOS];
        byte[][] counted = shown == 3 ? new byte[Cards.COMBOS][Cards.COMBOS] : null;
        int[] scores = new int[Cards.COMBOS];
        int[] seven = new int[7];
        for (int[] runout : runouts) {
            long boardMask = used;
            for (int i = 0; i < shown; i++) {
                seven[2 + i] = board[i];
            }
            for (int i = 0; i < runout.length; i++) {
                seven[2 + shown + i] = runout[i];
                boardMask |= 1L << runout[i];
            }
            for (int c = 0; c < Cards.COMBOS; c++) {
                if ((masks[c] & boardMask) != 0) {
                    scores[c] = -1;
                    continue;
                }
                int[] h = Cards.combo(c);
                seven[0] = h[0];
                seven[1] = h[1];
                scores[c] = FastHand.score(seven, 7);
            }
            for (int h = 0; h < Cards.COMBOS; h++) {
                int mine = scores[h];
                if (mine < 0) {
                    continue;
                }
                float[] row = points[h];
                byte[] counts = counted == null ? null : counted[h];
                long mask = masks[h];
                for (int c = h + 1; c < Cards.COMBOS; c++) {
                    int theirs = scores[c];
                    if (theirs < 0 || (masks[c] & mask) != 0) {
                        continue;
                    }
                    float won = mine > theirs ? 1 : mine == theirs ? 0.5f : 0;
                    row[c] += won;
                    points[c][h] += 1 - won;
                    if (counts != null) {
                        counts[c]++;
                        counted[c][h]++;
                    }
                }
            }
        }
        // On the river one showdown per pair; on the turn every pair skips the same 4 cards.
        int everyPair = shown == 5 ? 1 : 52 - 4 - 4;
        return new WinTable(points, counted, everyPair);
    }

    /**
     * Hand {@code h}'s chance of beating each hand (by {@link Cards#comboIndex}); 0 for hands that
     * share a card with it or the board.
     */
    double[] row(int h) {
        double[] out = new double[Cards.COMBOS];
        float[] p = points[h];
        byte[] n = counted == null ? null : counted[h];
        for (int c = 0; c < Cards.COMBOS; c++) {
            int count = n == null ? everyPair : n[c] & 0xFF;
            out[c] = count > 0 ? (double) p[c] / count : 0;
        }
        return out;
    }
}
