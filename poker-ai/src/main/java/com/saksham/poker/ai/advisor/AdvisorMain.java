package com.saksham.poker.ai.advisor;

import com.saksham.poker.ai.Strategies;
import com.saksham.poker.ai.blueprint.AbstractHand;
import com.saksham.poker.ai.blueprint.AbstractionData;
import com.saksham.poker.ai.blueprint.BlueprintStrategy;
import com.saksham.poker.ai.blueprint.BlueprintTable;
import com.saksham.poker.ai.blueprint.Parallel;
import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.ByteBuffer;
import java.nio.channels.FileChannel;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Random;
import java.util.concurrent.ForkJoinPool;
import java.util.stream.IntStream;

/**
 * Starts the typed-in advisor ({@link AdvisorSession}) with the trained strategies.
 *
 * <pre>
 * AdvisorMain [--abstraction trainer/runs/abstraction-h200.bin] [--resolve 200] [--turn 100]
 *             [--blueprints trainer/runs/bp-h200-60000000.bin,trainer/runs/bp-deep.bin]
 * </pre>
 *
 * <p>With several blueprints, each hand uses the one trained nearest its stack depth.
 */
public final class AdvisorMain {

    private AdvisorMain() {
    }

    public static void main(String[] args) throws IOException {
        String abstraction = "trainer/runs/abstraction-h200.bin";
        String blueprints = "trainer/runs/bp-h200-60000000.bin,trainer/runs/bp-deep.bin";
        int resolve = 200;
        int turn = 100;
        for (int i = 0; i < args.length; i += 2) {
            if (i + 1 == args.length) {
                throw new IllegalArgumentException("Option " + args[i] + " needs a value.");
            }
            switch (args[i]) {
                case "--abstraction" -> abstraction = args[i + 1];
                case "--blueprints" -> blueprints = args[i + 1];
                case "--resolve" -> resolve = Integer.parseInt(args[i + 1]);
                case "--turn" -> turn = Integer.parseInt(args[i + 1]);
                default -> throw new IllegalArgumentException("Unknown option " + args[i] + ".");
            }
        }
        AbstractionData buckets = AbstractionData.read(map(abstraction));
        ForkJoinPool pool = new ForkJoinPool(Runtime.getRuntime().availableProcessors());
        Parallel parallel = (count, job) -> pool.submit(() -> IntStream.range(0, count).parallel().forEach(job)).join();
        List<AdvisorSession.Bot> bots = new ArrayList<>();
        for (String file : blueprints.split(",")) {
            if (!Files.exists(Path.of(file))) {
                System.out.println("No file " + file + "; going on without it.");
                continue;
            }
            BlueprintTable table = BlueprintTable.read(map(file));
            // Without adaptation the Expert bot is a plain BlueprintStrategy.
            bots.add(new AdvisorSession.Bot(
                    (BlueprintStrategy) Strategies.expert(buckets, table, resolve, turn, true, false, parallel),
                    (int) (table.tree().stack() / AbstractHand.BIG_BLIND)));
        }
        if (bots.isEmpty()) {
            throw new IllegalArgumentException("No blueprint file found; see trainer/README.md for how to train one.");
        }
        try {
            BufferedReader in = new BufferedReader(new InputStreamReader(System.in, StandardCharsets.UTF_8));
            new AdvisorSession(in, System.out, depth -> nearest(bots, depth), new Random()).run();
        } finally {
            pool.shutdownNow();
        }
    }

    /** The bot whose trained depth is nearest by ratio. */
    static AdvisorSession.Bot nearest(List<AdvisorSession.Bot> bots, double depth) {
        AdvisorSession.Bot best = bots.get(0);
        for (AdvisorSession.Bot bot : bots) {
            if (Math.abs(Math.log(depth / bot.trainedDepth())) < Math.abs(Math.log(depth / best.trainedDepth()))) {
                best = bot;
            }
        }
        return best;
    }

    private static ByteBuffer map(String file) throws IOException {
        try (FileChannel channel = FileChannel.open(Path.of(file))) {
            return channel.map(FileChannel.MapMode.READ_ONLY, 0, channel.size());
        }
    }
}
