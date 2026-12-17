package com.saksham.poker.ai.arena;

import com.saksham.poker.ai.AdaptiveStrategy;
import com.saksham.poker.ai.BotStrategy;
import com.saksham.poker.ai.Tendencies;
import com.saksham.poker.ai.blueprint.AbstractionData;
import com.saksham.poker.ai.blueprint.AdaptiveBlueprintStrategy;
import com.saksham.poker.ai.blueprint.BlueprintStrategy;
import com.saksham.poker.ai.blueprint.BlueprintTable;
import com.saksham.poker.ai.blueprint.LocalBestResponse;
import com.saksham.poker.ai.blueprint.Parallel;
import java.io.IOException;
import java.util.List;

/**
 * Measures how far the Expert bot can be beaten, with local best response, from a terminal.
 *
 * <pre>
 * LbrMain --abstraction FILE --blueprint FILE [--bot blueprint|blueprint-adaptive] [--model caller]
 *         [--model-hands 2000] [--deals 2000] [--seed 1] [--resolve 200] [--resolve-turn 0] [--safe-turn yes]
 * </pre>
 *
 * With {@code --model}, the adaptive bot first plays that opponent in the arena for
 * {@code --model-hands} hands, and LBR then faces it with what it learned, held fixed. Without it,
 * the bot has no notes (and the adaptive bot plays as the blueprint).
 */
public final class LbrMain {

    private LbrMain() {
    }

    public static void main(String[] args) {
        String abstractionFile = null;
        String blueprintFile = null;
        String kind = "blueprint";
        String model = null;
        int modelHands = 2_000;
        int deals = 2_000;
        long seed = 1;
        int resolve = 200;
        int turn = 0;
        boolean safe = false;
        try {
            for (int i = 0; i + 1 < args.length; i += 2) {
                switch (args[i]) {
                    case "--abstraction" -> abstractionFile = args[i + 1];
                    case "--blueprint" -> blueprintFile = args[i + 1];
                    case "--bot" -> kind = args[i + 1];
                    case "--model" -> model = args[i + 1];
                    case "--model-hands" -> modelHands = Integer.parseInt(args[i + 1]);
                    case "--deals" -> deals = Integer.parseInt(args[i + 1]);
                    case "--seed" -> seed = Long.parseLong(args[i + 1]);
                    case "--resolve" -> resolve = Integer.parseInt(args[i + 1]);
                    case "--resolve-turn" -> turn = Integer.parseInt(args[i + 1]);
                    case "--safe-turn" -> safe = args[i + 1].equals("yes");
                    default -> throw new IllegalArgumentException("Unknown option " + args[i] + ".");
                }
            }
            if (args.length % 2 != 0) {
                throw new IllegalArgumentException("Option " + args[args.length - 1] + " needs a value.");
            }
            if (abstractionFile == null || blueprintFile == null) {
                throw new IllegalArgumentException("LBR needs --abstraction FILE and --blueprint FILE.");
            }
            AbstractionData buckets = AbstractionData.read(ArenaMain.map(abstractionFile));
            BlueprintTable table = BlueprintTable.read(ArenaMain.map(blueprintFile));
            BlueprintStrategy bot = switch (kind) {
                case "blueprint" -> new BlueprintStrategy(buckets, table, new AdaptiveStrategy(600), resolve, turn, safe,
                        Parallel.SEQUENTIAL);
                case "blueprint-adaptive" -> new AdaptiveBlueprintStrategy(buckets, table, new AdaptiveStrategy(600),
                        resolve, turn, safe, Parallel.SEQUENTIAL);
                default -> throw new IllegalArgumentException("--bot is blueprint or blueprint-adaptive.");
            };
            Tendencies habits = Tendencies.TYPICAL;
            if (model != null) {
                BotStrategy opponent = ArenaMain.strategy(model, 600);
                Arena arena = new Arena(List.of(new Arena.Entrant("learner", bot), new Arena.Entrant(model, opponent)));
                habits = arena.learnedAbout(0, 1, modelHands, seed);
                System.out.println("notes on " + model + " after " + modelHands + " hands: " + habits);
            }
            int threads = Runtime.getRuntime().availableProcessors();
            long started = System.nanoTime();
            LocalBestResponse.Result r = new LocalBestResponse(bot, habits, LocalBestResponse.POSTFLOP)
                    .run(deals, seed, threads);
            System.out.printf("lbr %s model=%s deals=%d %+.1f %.1f mbb/hand (%+.1f bb/100)%n", kind,
                    model == null ? "none" : model, deals, r.mbbPerHand(), r.mbbMargin(), r.bbPer100());
            System.out.printf("%.1f seconds on %d threads%n", (System.nanoTime() - started) / 1e9, threads);
        } catch (IllegalArgumentException e) {
            System.err.println(e.getMessage());
            System.exit(2);
        } catch (IOException e) {
            System.err.println("Could not read a blueprint file: " + e.getMessage());
            System.exit(2);
        }
    }
}
