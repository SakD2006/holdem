package com.saksham.poker.server.player;

import com.saksham.poker.ai.blueprint.Parallel;
import java.util.concurrent.ForkJoinPool;
import java.util.concurrent.ForkJoinWorkerThread;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.function.IntConsumer;
import java.util.stream.IntStream;

/**
 * The threads an Expert bot's turn search runs its river cards on ({@link Parallel}): one per core,
 * shared by every Expert bot on this server. A bot thinks on a bot-thinker thread, which waits here
 * while the river cards are solved; no room thread ever does.
 */
public final class TurnSearchThreads implements Parallel, AutoCloseable {

    private final ForkJoinPool pool;

    public TurnSearchThreads(int threads) {
        AtomicInteger number = new AtomicInteger();
        this.pool = new ForkJoinPool(threads, p -> {
            ForkJoinWorkerThread thread = ForkJoinPool.defaultForkJoinWorkerThreadFactory.newThread(p);
            thread.setName("turn-search-" + number.incrementAndGet());
            thread.setDaemon(true);
            return thread;
        }, null, false);
    }

    @Override
    public void forEach(int count, IntConsumer job) {
        // A parallel stream started inside the pool runs on the pool's threads; join makes every
        // job's writes visible here.
        pool.submit(() -> IntStream.range(0, count).parallel().forEach(job)).join();
    }

    @Override
    public void close() {
        pool.shutdownNow();
    }
}
