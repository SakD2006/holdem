package com.saksham.poker.ai.blueprint;

import static org.assertj.core.api.Assertions.assertThat;

import com.saksham.poker.ai.BotStrategy;
import com.saksham.poker.ai.Decision;
import com.saksham.poker.ai.HandHistory;
import com.saksham.poker.ai.HandHistory.PublicAction;
import com.saksham.poker.ai.Observation;
import com.saksham.poker.ai.Opponent;
import com.saksham.poker.ai.Tendencies;
import com.saksham.poker.common.action.ActionType;
import com.saksham.poker.common.card.Card;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import java.util.Random;
import org.junit.jupiter.api.Test;

/** The playing bot with turn search: it plays the turn solution and follows turn actions with it. */
class TurnSearchTest {

    /** A blueprint that never trained anywhere: it checks or calls every time. */
    private static final BlueprintTable EMPTY = BlueprintTable.read(ByteBuffer.allocate(16).order(ByteOrder.LITTLE_ENDIAN)
            .put("HOLDEMBP".getBytes(StandardCharsets.US_ASCII)).putLong(0).flip());

    private static final BotStrategy NEVER = new BotStrategy() {
        @Override
        public String name() {
            return "never";
        }

        @Override
        protected Decision choose(Observation seen, Random random) {
            throw new AssertionError("heads-up hands never reach the fallback");
        }
    };

    private static final CardBuckets BUCKETS = new CategoryBuckets();
    private static final BlueprintStrategy SEARCHING = new BlueprintStrategy(BUCKETS, EMPTY, NEVER, 0, 3,
            Parallel.SEQUENTIAL);

    /** The big blind after a limped pot checked through the flop, and, on the river, the turn too. */
    private static Observation seen(String hole, String board) {
        List<PublicAction> actions = new ArrayList<>(List.of(
                new PublicAction(0, false, ActionType.CALL, 100, false),
                new PublicAction(0, true, ActionType.CHECK, 100, false),
                new PublicAction(1, true, ActionType.CHECK, 0, false),
                new PublicAction(1, false, ActionType.CHECK, 0, false)));
        List<Card> cards = Card.parseAll(board);
        if (cards.size() == 5) {
            actions.add(new PublicAction(2, true, ActionType.CHECK, 0, false));
            actions.add(new PublicAction(2, false, ActionType.CHECK, 0, false));
        }
        HandHistory history = new HandHistory(true, false, 50, 100, 10_000, 10_000, actions);
        Opponent opponent = new Opponent(0, 9_900, 0, 0, false, false, 0, Tendencies.TYPICAL);
        return new Observation(Card.parseAll(hole), cards, 200, 0, true, true, false, 100,
                9_900, 9_900, 0, 100, 2, 2, 1, 0, List.of(opponent), false, history);
    }

    @Test
    void on_the_turn_the_bot_plays_the_turn_solution_solved_once_per_hand() {
        Observation turn = seen("7c 3d", "Kh 9d 4s 2c");
        BlueprintStrategy.Replay replay = BlueprintStrategy.Replay.of(turn, BUCKETS, EMPTY, 0, SEARCHING::turn);
        assertThat(replay.turnRoot).isNotNull();
        replay.turnSolution = SEARCHING.turn(replay);
        assertThat(SEARCHING.turn(replay)).as("the thread's cached solution").isSameAs(replay.turnSolution);

        int[] board = java.util.Arrays.copyOf(replay.board, 4);
        TurnSolver.Solution again = TurnSolver.solve(replay.turnRoot, board, replay.turnRanges, 3, Parallel.SEQUENTIAL);
        int[] legal = replay.hand.legalActions();
        double[] hands = new double[Cards.COMBOS];
        java.util.Arrays.fill(hands, 1);
        double[][] policies = SEARCHING.policies(Tendencies.TYPICAL, replay, legal, hands, null);
        int solved = 0;
        for (int c = 0; c < Cards.COMBOS; c += 5) {
            double[] expected = again.probabilities(replay.hand, c);
            if (expected != null) {
                assertThat(policies[c]).isEqualTo(expected);
                solved++;
            }
        }
        assertThat(solved).isGreaterThan(100);
        assertThat(SEARCHING.decide(turn, new Random(3))).isNotNull();
    }

    @Test
    void turn_actions_are_followed_with_the_turn_solution() {
        Observation river = seen("7c 3d", "Kh 9d 4s 2c 7h");
        BlueprintStrategy.Replay blueprint = BlueprintStrategy.Replay.of(river, BUCKETS, EMPTY, 0, null);
        BlueprintStrategy.Replay searched = BlueprintStrategy.Replay.of(river, BUCKETS, EMPTY, 0, SEARCHING::turn);
        assertThat(searched.turnSolution).isNotNull();
        // The empty blueprint checks with every hand, so its turn checks say nothing; the turn
        // solution bets some hands, so its checks do.
        int changed = 0;
        for (int c = 0; c < Cards.COMBOS; c++) {
            if (blueprint.riverRanges[0][c] != searched.riverRanges[0][c]) {
                changed++;
            }
        }
        assertThat(changed).isGreaterThan(50);
        assertThat(SEARCHING.decide(river, new Random(3))).isNotNull();
    }

    @Test
    void with_safe_turn_search_the_bot_plays_the_safe_solution() {
        BlueprintStrategy safe = new BlueprintStrategy(BUCKETS, EMPTY, NEVER, 0, 3, true, Parallel.SEQUENTIAL);
        Observation turn = seen("7c 3d", "Kh 9d 4s 2c");
        BlueprintStrategy.Replay replay = BlueprintStrategy.Replay.of(turn, BUCKETS, EMPTY, 0, safe::turn);
        replay.turnSolution = safe.turn(replay);
        TurnSolver.Solution expected = TurnSolver.solveSafe(replay.turnRoot, replay.board, replay.turnRanges, 3,
                Parallel.SEQUENTIAL, false, 1 - replay.me, TurnSolver.Safety.MAXMARGIN, BUCKETS, EMPTY);
        TurnSolver.Solution trusting = TurnSolver.solve(replay.turnRoot, replay.board, replay.turnRanges, 3,
                Parallel.SEQUENTIAL);
        int differ = 0;
        for (int c = 0; c < Cards.COMBOS; c += 5) {
            double[] p = replay.turnSolution.probabilities(replay.hand, c);
            assertThat(p).isEqualTo(expected.probabilities(replay.hand, c));
            if (p != null && !java.util.Arrays.equals(p, trusting.probabilities(replay.hand, c))) {
                differ++;
            }
        }
        assertThat(differ).as("hands the safe solution plays differently").isPositive();
    }

    @Test
    void local_best_response_faces_the_bot_with_its_turn_search() {
        BlueprintStrategy plain = new BlueprintStrategy(BUCKETS, EMPTY, NEVER, 0);
        LocalBestResponse.Result searched = new LocalBestResponse(SEARCHING, Tendencies.TYPICAL,
                LocalBestResponse.POSTFLOP).run(3, 4, 1);
        LocalBestResponse.Result calling = new LocalBestResponse(plain, Tendencies.TYPICAL,
                LocalBestResponse.POSTFLOP).run(3, 4, 1);
        assertThat(searched.hands()).isEqualTo(6);
        assertThat(searched.bbPer100()).isNotEqualTo(calling.bbPer100());
    }
}
