package com.saksham.poker.ai.blueprint;

/**
 * How the Expert bot searches during play.
 *
 * @param riverIterations iterations of river re-solving, or 0 to play the river buckets
 * @param turnIterations iterations of turn re-solving, or 0 to play the turn buckets
 * @param safeTurn whether the turn is re-solved safely ({@link TurnSolver#solveSafe}, Maxmargin)
 * @param exactSizes whether an opponent's bet the tree has no size for is solved at its real size on
 *     the streets that are searched, rather than rounded to a size the tree has
 * @param parallel how a turn solve runs its river cards
 */
public record Search(int riverIterations, int turnIterations, boolean safeTurn, boolean exactSizes,
        Parallel parallel) {

    /** River re-solving only, with exact sizes. */
    public static Search river(int iterations) {
        return new Search(iterations, 0, false, true, Parallel.SEQUENTIAL);
    }

    /** The same search with or without exact sizes. */
    public Search withExactSizes(boolean exact) {
        return new Search(riverIterations, turnIterations, safeTurn, exact, parallel);
    }
}
