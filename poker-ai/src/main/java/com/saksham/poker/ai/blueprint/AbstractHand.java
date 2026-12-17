package com.saksham.poker.ai.blueprint;

import java.util.Arrays;

/**
 * The betting of one hand in the blueprint's game (`trainer/src/holdem/game.rs`): heads-up, blinds
 * 50 and 100, player 0 the small blind and button, with the stacks and bet sizes of a
 * {@link GameTree}. On {@link GameTree#SHALLOW} both players start with 100 big blinds; the first bet
 * or raise of a street may be half the pot, the pot or twice the pot; the next two raises are
 * pot-sized; all-in is always allowed; after three raises a player may only fold, call or move
 * all-in. "Pot" means the pot after calling.
 *
 * <p>Immutable: {@link #apply} returns a new hand. Cards are not part of it; the information-set
 * key takes the player's bucket as an argument.
 *
 * <p>A search can add the real size of a bet the tree does not have ({@link #withExtra}): at that
 * one point the bet is then also legal, as {@link #EXTRA}. Hands derived from this one keep it.
 */
public final class AbstractHand {

    public static final int SMALL_BLIND = 50;
    public static final int BIG_BLIND = 100;

    public static final int FOLD = 0;
    public static final int CALL = 1;
    public static final int ALL_IN = 2;
    /** {@code RAISE + i} raises by the tree's {@code i}-th size of the pot at this level. */
    public static final int RAISE = 3;

    /** A raise to a size added with {@link #withExtra}, where there is one; above every tree's raises. */
    public static final int EXTRA = 15;

    private static final long[] NONE = {};
    public static final int SHOWDOWN = 4;
    private static final int STREET_MARK = 255;

    private final GameTree tree;
    private int street;
    private final long[] committed = new long[2];
    private final long[] streetBet = new long[2];
    private int toAct;
    private int raises;
    private long lastRaise;
    private final boolean[] acted = new boolean[2];
    private int folded = -1;
    private long pathHash;
    /** Extra raise sizes: at the point whose path is {@code extraAt[i]}, a raise to {@code extraTo[i]}. */
    private long[] extraAt = NONE;
    private long[] extraTo = NONE;

    private AbstractHand(GameTree tree) {
        this.tree = tree;
    }

    /** A new hand on the {@link GameTree#SHALLOW} tree, with the blinds posted. */
    public static AbstractHand start() {
        return start(GameTree.SHALLOW);
    }

    /** A new hand on {@code tree}, with the blinds posted. */
    public static AbstractHand start(GameTree tree) {
        AbstractHand h = new AbstractHand(tree);
        h.committed[0] = SMALL_BLIND;
        h.committed[1] = BIG_BLIND;
        h.streetBet[0] = SMALL_BLIND;
        h.streetBet[1] = BIG_BLIND;
        h.lastRaise = BIG_BLIND;
        // The shallow tree keeps the hash its blueprints were trained with; others start apart.
        h.pathHash = 0xCBF2_9CE4_8422_2325L ^ tree.id() * 0x9E37_79B9_7F4A_7C15L;
        return h;
    }

    private AbstractHand copy() {
        AbstractHand h = new AbstractHand(tree);
        h.street = street;
        System.arraycopy(committed, 0, h.committed, 0, 2);
        System.arraycopy(streetBet, 0, h.streetBet, 0, 2);
        h.toAct = toAct;
        h.raises = raises;
        h.lastRaise = lastRaise;
        h.acted[0] = acted[0];
        h.acted[1] = acted[1];
        h.folded = folded;
        h.pathHash = pathHash;
        h.extraAt = extraAt;
        h.extraTo = extraTo;
        return h;
    }

    /**
     * This hand, where at the point {@code at} (a decision reached from here) a raise to {@code to}
     * chips on the street is also legal, as {@link #EXTRA}. The size is raised to the smallest legal
     * raise there if below it; a size that makes the player all-in is left to {@link #ALL_IN}.
     */
    public AbstractHand withExtra(AbstractHand at, long to) {
        AbstractHand h = copy();
        h.extraAt = Arrays.copyOf(extraAt, extraAt.length + 1);
        h.extraTo = Arrays.copyOf(extraTo, extraTo.length + 1);
        int me = at.toAct;
        long least = at.streetBet[1 - me] + Math.max(at.lastRaise, BIG_BLIND);
        h.extraAt[extraAt.length] = at.pathHash;
        h.extraTo[extraTo.length] = Math.max(to, least);
        return h;
    }

    /** The extra size at this point, or -1. */
    private long extraHere() {
        for (int i = 0; i < extraAt.length; i++) {
            if (extraAt[i] == pathHash) {
                return extraTo[i];
            }
        }
        return -1;
    }

    /** The tree this hand is played on. */
    public GameTree tree() {
        return tree;
    }

    /** 0 preflop, 1 flop, 2 turn, 3 river, {@link #SHOWDOWN} at the end without a fold. */
    public int street() {
        return street;
    }

    /** True when nobody is to act: a fold or a showdown. */
    public boolean terminal() {
        return folded >= 0 || street == SHOWDOWN;
    }

    /** Whose turn it is (0 small blind, 1 big blind). */
    public int toAct() {
        return toAct;
    }

    /** Who folded, or -1. */
    public int folder() {
        return folded;
    }

    public long committed(int player) {
        return committed[player];
    }

    public long streetBet(int player) {
        return streetBet[player];
    }

    public long pot() {
        return committed[0] + committed[1];
    }

    public long toCall(int player) {
        return streetBet[1 - player] - streetBet[player];
    }

    private long behind(int player) {
        return tree.stack() - committed[player];
    }

    /**
     * What a raise action makes the acting player's total bet on this street, or -1 if that size
     * is not allowed here.
     */
    public long raiseTo(int action) {
        int me = toAct;
        long allIn = streetBet[me] + behind(me);
        if (action == ALL_IN) {
            return allIn;
        }
        if (action == EXTRA) {
            long to = extraHere();
            return to > streetBet[1 - me] && to < allIn ? to : -1;
        }
        double[][] sizes = tree.sizes(street);
        if (raises >= sizes.length || action - RAISE >= sizes[raises].length) {
            return -1;
        }
        double fraction = sizes[raises][action - RAISE];
        long increase = Math.max(Math.max(Math.round(fraction * (double) (pot() + toCall(me))), lastRaise), BIG_BLIND);
        long to = streetBet[1 - me] + increase;
        return to < allIn ? to : -1;
    }

    /** The legal actions, in the order the blueprint stores its probabilities. */
    public int[] legalActions() {
        int me = toAct;
        int[] out = new int[8];
        int n = 0;
        if (toCall(me) > 0) {
            out[n++] = FOLD;
        }
        out[n++] = CALL;
        if (behind(me) > toCall(me) && behind(1 - me) > 0) {
            long previous = 0;
            long extra = raiseTo(EXTRA);
            double[][] sizes = tree.sizes(street);
            if (raises < sizes.length) {
                for (int i = 0; i < sizes[raises].length; i++) {
                    long to = raiseTo(RAISE + i);
                    if (extra > previous && extra < to) {
                        out[n++] = EXTRA;
                        previous = extra;
                    }
                    if (to >= 0 && to != previous) {
                        out[n++] = RAISE + i;
                        previous = to;
                    }
                }
            }
            if (extra > previous) {
                out[n++] = EXTRA;
            }
            out[n++] = ALL_IN;
        }
        return Arrays.copyOf(out, n);
    }

    /** The hand after the player to act takes {@code action}, which must be legal. */
    public AbstractHand apply(int action) {
        AbstractHand next = copy();
        int me = toAct;
        switch (action) {
            case FOLD -> {
                next.folded = me;
                next.record(FOLD);
            }
            case CALL -> {
                long amount = Math.min(toCall(me), behind(me));
                next.committed[me] += amount;
                next.streetBet[me] += amount;
                next.acted[me] = true;
                next.record(CALL);
                boolean matched = next.streetBet[0] == next.streetBet[1] || next.behind(me) == 0;
                if (next.acted[1 - me] && matched) {
                    next.nextStreet();
                } else {
                    next.toAct = 1 - me;
                }
            }
            default -> {
                long to = raiseTo(action);
                if (to < 0) {
                    throw new IllegalArgumentException("Raise " + action + " is not allowed here.");
                }
                long increase = to - streetBet[1 - me];
                next.lastRaise = Math.max(next.lastRaise, increase);
                next.committed[me] += to - streetBet[me];
                next.streetBet[me] = to;
                next.raises++;
                next.acted[0] = false;
                next.acted[1] = false;
                next.acted[me] = true;
                next.toAct = 1 - me;
                next.record(action);
                if (action == EXTRA) {
                    next.pathHash = (next.pathHash ^ (to + 0x10000L)) * 0x0000_0100_0000_01B3L;
                }
            }
        }
        return next;
    }

    private void record(int code) {
        pathHash = (pathHash ^ (code + 1L)) * 0x0000_0100_0000_01B3L;
    }

    private void nextStreet() {
        boolean someoneAllIn = behind(0) == 0 || behind(1) == 0;
        street = someoneAllIn ? SHOWDOWN : street + 1;
        streetBet[0] = 0;
        streetBet[1] = 0;
        acted[0] = false;
        acted[1] = false;
        raises = 0;
        lastRaise = BIG_BLIND;
        toAct = 1;
        if (street != SHOWDOWN) {
            record(STREET_MARK);
        }
    }

    /** The information set of whoever holds a hand in {@code bucket} at this point. */
    public long key(int bucket) {
        long z = pathHash ^ ((long) bucket << 48) ^ ((long) street << 60);
        z = (z ^ (z >>> 30)) * 0xBF58_476D_1CE4_E5B9L;
        z = (z ^ (z >>> 27)) * 0x94D0_49BB_1331_11EBL;
        return z ^ (z >>> 31);
    }

    /** The same point for both players: the key a river subgame uses for its decisions. */
    long nodeKey() {
        return key(0);
    }
}
