package com.saksham.poker.ai.blueprint;

/**
 * The stacks and bet sizes of the blueprint's game, as in `trainer/src/holdem/game.rs` ({@code Tree}).
 * Each tree has its own information sets, and a blueprint file says which one it was trained on.
 */
public enum GameTree {

    /** 100 big blinds; the tree of every blueprint trained before trees had names. */
    SHALLOW(0, 10_000, new double[][] {{0.5, 1.0, 2.0}, {1.0}, {1.0}}, new double[][] {{0.5, 1.0, 2.0}, {1.0}, {1.0}}),

    /**
     * 200 big blinds, as Slumbot and the computer poker competition play. Opening raises to 2, 2.5,
     * 3 or 4 big blinds; a raise of an open by the pot or one and a half pots.
     */
    DEEP(1, 20_000, new double[][] {{0.5, 0.75, 1.0, 1.5}, {1.0, 1.5}, {1.0}},
            new double[][] {{0.5, 1.0, 2.0}, {1.0}, {1.0}});

    private final int id;
    private final long stack;
    private final double[][] preflop;
    private final double[][] postflop;

    GameTree(int id, long stack, double[][] preflop, double[][] postflop) {
        this.id = id;
        this.stack = stack;
        this.preflop = preflop;
        this.postflop = postflop;
    }

    /** Its number in blueprint files. */
    public int id() {
        return id;
    }

    /** Each player's chips at the start of a hand. */
    public long stack() {
        return stack;
    }

    /** Raise sizes on a street, as fractions of the pot, by how many raises it has seen. */
    double[][] sizes(int street) {
        return street == 0 ? preflop : postflop;
    }

    /** The tree a blueprint file names. */
    public static GameTree byId(int id) {
        for (GameTree tree : values()) {
            if (tree.id == id) {
                return tree;
            }
        }
        throw new IllegalArgumentException("Unknown game tree " + id + " in a blueprint file.");
    }
}
