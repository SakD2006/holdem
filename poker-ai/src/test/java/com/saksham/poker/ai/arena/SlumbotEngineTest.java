package com.saksham.poker.ai.arena;

import static org.assertj.core.api.Assertions.assertThat;
import static org.junit.jupiter.api.Assumptions.assumeTrue;

import com.saksham.poker.ai.BotStrategy;
import com.saksham.poker.ai.Decision;
import com.saksham.poker.ai.Observation;
import com.saksham.poker.ai.Strategies;
import com.saksham.poker.ai.blueprint.AbstractionData;
import com.saksham.poker.ai.blueprint.BlueprintTable;
import com.saksham.poker.ai.blueprint.Parallel;
import com.saksham.poker.engine.rules.LegalActions;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Random;
import org.junit.jupiter.api.Test;

/**
 * Whole matches against {@link EngineSlumbot}, a Slumbot stand-in refereed by our rules engine: the
 * client's reading of Slumbot's notation must agree with the engine at every decision.
 */
class SlumbotEngineTest {

    /** Raises often, to every size from the minimum to all-in, and checks its limits against the engine. */
    private static final class Checking extends BotStrategy {
        final EngineSlumbot server;
        int decisions;

        Checking(EngineSlumbot server) {
            this.server = server;
        }

        @Override
        public String name() {
            return "checking";
        }

        @Override
        protected Decision choose(Observation seen, Random random) {
            LegalActions legal = server.clientLegal;
            assertThat(seen.canCheck()).isEqualTo(legal.canCheck());
            assertThat(seen.toCall()).isEqualTo(legal.callAmount());
            assertThat(seen.canBet()).isEqualTo(legal.canBet());
            assertThat(seen.canRaise()).isEqualTo(legal.canRaise());
            if (legal.canBet() || legal.canRaise()) {
                assertThat(seen.minRaiseTo()).isEqualTo(legal.minRaiseTo());
                assertThat(seen.maxRaiseTo()).isEqualTo(legal.maxRaiseTo());
            }
            decisions++;
            double u = random.nextDouble();
            if ((seen.canBet() || seen.canRaise()) && u < 0.4) {
                double v = random.nextDouble();
                long to = v < 0.4 ? seen.minRaiseTo() : v < 0.6 ? seen.maxRaiseTo()
                        : seen.minRaiseTo() + (long) (random.nextDouble() * (seen.maxRaiseTo() - seen.minRaiseTo()));
                return seen.canBet() ? Decision.bet(to) : Decision.raise(to);
            }
            return seen.canCheck() ? Decision.check() : u < 0.7 ? Decision.call() : Decision.fold();
        }
    }

    @Test
    void the_client_agrees_with_the_engine_over_thousands_of_random_hands() throws IOException {
        EngineSlumbot server = new EngineSlumbot(11);
        Checking bot = new Checking(server);
        List<String> actions = new ArrayList<>();
        SlumbotMatch.Result result = new SlumbotMatch(server, bot, new Random(5)).play(3_000, null,
                record -> actions.add(record.get("answers").get(record.get("answers").size() - 1).get("action")
                        .asText()));
        assertThat(result.winnings()).isEqualTo(server.nets);
        assertThat(bot.decisions).isGreaterThan(6_000);
        assertThat(actions).allMatch(EngineSlumbot::slumbotNotation);
        // The random play reached all-ins with streets left to deal, and folds on every street.
        assertThat(actions).anyMatch(a -> a.contains("20000c//"));
        assertThat(actions).anyMatch(a -> a.chars().filter(c -> c == '/').count() == 3 && a.endsWith("f"));
    }

    @Test
    void the_expert_bot_plays_a_match_through_the_client() throws IOException {
        Path abstraction = Path.of("../trainer/runs/abstraction-h200.bin");
        Path blueprint = Path.of("../trainer/runs/bp-h200-60000000.bin");
        assumeTrue(Files.exists(abstraction) && Files.exists(blueprint), "needs the trained files in trainer/runs");
        BotStrategy expert = Strategies.expert(AbstractionData.read(ArenaMain.map(abstraction.toString())),
                BlueprintTable.read(ArenaMain.map(blueprint.toString())), 50, 0, false, false, Parallel.SEQUENTIAL);
        EngineSlumbot server = new EngineSlumbot(3);
        SlumbotMatch.Result result = new SlumbotMatch(server, expert, new Random(1)).play(200, null, r -> { });
        assertThat(result.winnings()).isEqualTo(server.nets);
        assertThat(result.hands()).isEqualTo(200);
    }
}
