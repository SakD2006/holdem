package com.saksham.poker.ai.arena;

import com.saksham.poker.ai.BotStrategy;
import com.saksham.poker.ai.Decision;
import com.saksham.poker.ai.Observation;
import com.saksham.poker.ai.Strategies;
import com.saksham.poker.ai.blueprint.AbstractionData;
import com.saksham.poker.ai.blueprint.BlueprintTable;
import com.saksham.poker.ai.blueprint.Parallel;
import java.io.IOException;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Random;
import java.util.concurrent.ForkJoinPool;
import java.util.stream.IntStream;

/**
 * Measures how long the Expert bot takes to decide, street by street, and how much memory it uses,
 * playing real hands in the arena, one table at a time.
 *
 * <pre>
 * DecisionTimeMain --abstraction FILE --blueprint FILE [--hands 200] [--resolve 200] [--turn 100]
 *                  [--threads all] [--opponent solid] [--seed 1] [--safe yes]
 * </pre>
 */
public final class DecisionTimeMain {

    private DecisionTimeMain() {
    }

    /** Wraps a strategy and notes how long each decision took, by street. */
    private static final class Timed extends BotStrategy {
        private final BotStrategy inner;
        private final List<List<Double>> millis = List.of(new ArrayList<>(), new ArrayList<>(), new ArrayList<>(),
                new ArrayList<>());
        private long peakBytes;

        Timed(BotStrategy inner) {
            this.inner = inner;
        }

        @Override
        public String name() {
            return inner.name();
        }

        @Override
        protected synchronized Decision choose(Observation seen, Random random) {
            long started = System.nanoTime();
            Decision d = inner.decide(seen, random);
            double ms = (System.nanoTime() - started) / 1e6;
            int street = seen.board().isEmpty() ? 0 : seen.board().size() - 2;
            millis.get(street).add(ms);
            Runtime rt = Runtime.getRuntime();
            peakBytes = Math.max(peakBytes, rt.totalMemory() - rt.freeMemory());
            return d;
        }
    }

    public static void main(String[] args) throws IOException {
        String abstractionFile = null;
        String blueprintFile = null;
        int hands = 200;
        int resolve = 200;
        int turn = 100;
        int threads = Runtime.getRuntime().availableProcessors();
        String opponent = "solid";
        long seed = 1;
        boolean safe = true;
        for (int i = 0; i + 1 < args.length; i += 2) {
            switch (args[i]) {
                case "--abstraction" -> abstractionFile = args[i + 1];
                case "--blueprint" -> blueprintFile = args[i + 1];
                case "--hands" -> hands = Integer.parseInt(args[i + 1]);
                case "--resolve" -> resolve = Integer.parseInt(args[i + 1]);
                case "--turn" -> turn = Integer.parseInt(args[i + 1]);
                case "--threads" -> threads = Integer.parseInt(args[i + 1]);
                case "--opponent" -> opponent = args[i + 1];
                case "--seed" -> seed = Long.parseLong(args[i + 1]);
                case "--safe" -> safe = args[i + 1].equals("yes");
                default -> throw new IllegalArgumentException("Unknown option " + args[i] + ".");
            }
        }
        if (abstractionFile == null || blueprintFile == null) {
            throw new IllegalArgumentException("Needs --abstraction FILE and --blueprint FILE.");
        }
        AbstractionData buckets = AbstractionData.read(ArenaMain.map(abstractionFile));
        BlueprintTable table = BlueprintTable.read(ArenaMain.map(blueprintFile));
        ForkJoinPool pool = new ForkJoinPool(threads);
        Parallel parallel = threads <= 1 ? Parallel.SEQUENTIAL
                : (count, job) -> pool.submit(() -> IntStream.range(0, count).parallel().forEach(job)).join();
        Timed bot = new Timed(Strategies.expert(buckets, table, resolve, turn, safe, false, parallel));
        Arena arena = new Arena(List.of(new Arena.Entrant("expert", bot),
                new Arena.Entrant(opponent, ArenaMain.strategy(opponent, 600))));
        long started = System.nanoTime();
        arena.play(hands, seed, 1);
        System.out.printf("%d hands in %.1f s; river %d iterations, turn %d iterations, %d threads%n", hands,
                (System.nanoTime() - started) / 1e9, resolve, turn, threads);
        String[] names = {"preflop", "flop", "turn", "river"};
        for (int s = 0; s < 4; s++) {
            List<Double> ms = new ArrayList<>(bot.millis.get(s));
            if (ms.isEmpty()) {
                continue;
            }
            Collections.sort(ms);
            System.out.printf("%-8s %5d decisions  median %8.1f ms  90%% %8.1f  99%% %8.1f  max %8.1f%n", names[s],
                    ms.size(), at(ms, 0.5), at(ms, 0.9), at(ms, 0.99), ms.get(ms.size() - 1));
        }
        System.out.printf("peak heap in use %.0f MB (strategy files are mapped, outside the heap)%n",
                bot.peakBytes / 1e6);
        pool.shutdownNow();
    }

    private static double at(List<Double> sorted, double q) {
        return sorted.get(Math.min(sorted.size() - 1, (int) Math.floor(q * sorted.size())));
    }
}
