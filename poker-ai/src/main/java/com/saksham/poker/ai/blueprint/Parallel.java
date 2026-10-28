package com.saksham.poker.ai.blueprint;

import java.util.function.IntConsumer;

/**
 * Runs a number of independent jobs, such as one per river card in {@link TurnSolver}. This module
 * starts no threads of its own: {@link #SEQUENTIAL} runs the jobs one after another, and the
 * server can supply one that spreads them over its own threads.
 */
@FunctionalInterface
public interface Parallel {

    /** Runs the jobs one after another, on the calling thread. */
    Parallel SEQUENTIAL = (count, job) -> {
        for (int i = 0; i < count; i++) {
            job.accept(i);
        }
    };

    /**
     * Runs {@code job} once for each of {@code 0 .. count − 1} and returns when all have finished.
     * Jobs may run at the same time; each touches only its own data. Everything a job wrote must be
     * visible to the caller afterwards.
     */
    void forEach(int count, IntConsumer job);
}
