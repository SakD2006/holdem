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
import java.util.Arrays;
import java.util.List;
import java.util.Random;
import org.junit.jupiter.api.Test;

/** Bets the tree has no size for: added at their real size where the bot searches. */
class OffTreeBetTest {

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

    /** The big blind checks on {@code street} after a limp and checks, and faces a bet of {@code bet}. */
    private static Observation facing(String hole, String board, int street, long bet) {
        List<PublicAction> actions = new ArrayList<>(List.of(
                new PublicAction(0, false, ActionType.CALL, 100, false),
                new PublicAction(0, true, ActionType.CHECK, 100, false)));
        for (int s = 1; s < street; s++) {
            actions.add(new PublicAction(s, true, ActionType.CHECK, 0, false));
            actions.add(new PublicAction(s, false, ActionType.CHECK, 0, false));
        }
        actions.add(new PublicAction(street, true, ActionType.CHECK, 0, false));
        actions.add(new PublicAction(street, false, ActionType.BET, bet, false));
        HandHistory history = new HandHistory(true, false, 50, 100, 10_000, 10_000, actions);
        Opponent opponent = new Opponent(0, 9_900 - bet, bet, 0, false, false, 0, Tendencies.TYPICAL);
        return new Observation(Card.parseAll(hole), Card.parseAll(board), 200 + bet, bet, false, false, true, 2 * bet,
                9_900, 9_900, 0, 100, 2, 2, 1, 1, List.of(opponent), false, history);
    }

    @Test
    void an_extra_size_is_legal_at_its_point_in_size_order_and_nowhere_else() {
        AbstractHand flop = AbstractHand.start().apply(AbstractHand.CALL).apply(AbstractHand.CALL);
        AbstractHand extended = flop.withExtra(flop, 150);
        assertThat(extended.legalActions()).containsExactly(AbstractHand.CALL, AbstractHand.RAISE, AbstractHand.EXTRA,
                AbstractHand.RAISE + 1, AbstractHand.RAISE + 2, AbstractHand.ALL_IN);
        assertThat(extended.raiseTo(AbstractHand.EXTRA)).isEqualTo(150);
        AbstractHand bet = extended.apply(AbstractHand.EXTRA);
        assertThat(bet.streetBet(1 - bet.toAct())).isEqualTo(150);
        assertThat(bet.toCall(bet.toAct())).isEqualTo(150);
        assertThat(bet.nodeKey()).isNotEqualTo(extended.apply(AbstractHand.RAISE + 1).nodeKey());
        // Elsewhere in the hand the extra size is not offered.
        assertThat(extended.apply(AbstractHand.CALL).legalActions()).doesNotContain(AbstractHand.EXTRA);
        // A size the tree already has, or one that would be all-in, adds nothing.
        assertThat(flop.withExtra(flop, 200).legalActions()).isEqualTo(flop.legalActions());
        assertThat(flop.withExtra(flop, 20_000).legalActions()).isEqualTo(flop.legalActions());
    }

    @Test
    void an_off_tree_river_bet_is_solved_at_its_real_size() {
        Observation seen = facing("7c 3d", "Kh 9d 4s 2c 7h", 3, 150);
        BlueprintStrategy.Replay rounded = BlueprintStrategy.Replay.of(seen, BUCKETS, EMPTY, 0, null, false, false);
        BlueprintStrategy.Replay exact = BlueprintStrategy.Replay.of(seen, BUCKETS, EMPTY, 0, null, false, true);
        assertThat(rounded.hand.toCall(rounded.me)).isIn(100L, 200L);
        assertThat(exact.hand.toCall(exact.me)).isEqualTo(150);
        RiverSolver.Solution solution = RiverSolver.solve(exact.riverRoot, exact.board, exact.riverRanges, 10);
        assertThat(solution.probabilities(exact.hand, Cards.comboIndex(exact.hole[0], exact.hole[1]))).isNotNull();
        BlueprintStrategy bot = new BlueprintStrategy(BUCKETS, EMPTY, NEVER, 10);
        assertThat(bot.decide(seen, new Random(1))).isNotNull();
    }

    @Test
    void an_off_tree_turn_bet_is_solved_at_its_real_size_with_turn_search() {
        BlueprintStrategy bot = new BlueprintStrategy(BUCKETS, EMPTY, NEVER, 0, 3, true, Parallel.SEQUENTIAL);
        Observation seen = facing("7c 3d", "Kh 9d 4s 2c", 2, 300);
        BlueprintStrategy.Replay replay = BlueprintStrategy.Replay.of(seen, BUCKETS, EMPTY, 0, bot::turn, true, false);
        assertThat(replay.hand.toCall(replay.me)).isEqualTo(300);
        assertThat(replay.turnSolution).isNotNull();
        int covered = 0;
        for (int c = 0; c < Cards.COMBOS; c += 3) {
            if (replay.turnSolution.probabilities(replay.hand, c) != null) {
                covered++;
            }
        }
        assertThat(covered).as("hands the turn solution covers after the real bet").isGreaterThan(100);
        // The opponent's range follows the real bet: hands that would rather check lose weight.
        double[] before = replay.turnRanges[0];
        double[] after = replay.ranges.publicRange(0);
        assertThat(Arrays.equals(before, after)).isFalse();
        assertThat(bot.decide(seen, new Random(1))).isNotNull();
    }
}
