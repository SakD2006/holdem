package com.saksham.poker.ai.blueprint;

import static org.assertj.core.api.Assertions.assertThat;
import static org.assertj.core.api.Assertions.within;

import com.saksham.poker.ai.BotStrategy;
import com.saksham.poker.ai.Decision;
import com.saksham.poker.ai.FoldProfile;
import com.saksham.poker.ai.HandHistory;
import com.saksham.poker.ai.HandHistory.PublicAction;
import com.saksham.poker.ai.Observation;
import com.saksham.poker.ai.Opponent;
import com.saksham.poker.ai.Tendencies;
import com.saksham.poker.ai.sim.FastHand;
import com.saksham.poker.common.action.ActionType;
import com.saksham.poker.common.card.Card;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.charset.StandardCharsets;
import java.util.List;
import java.util.Random;
import org.junit.jupiter.api.Test;

/** Local best response sees the bot exactly as it plays, and the win table agrees with RangeEquity. */
class LocalBestResponseTest {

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
    private static final String TURN = "Kh 9d 4s 2c";

    private static int[] codes(String cards) {
        return Card.parseAll(cards).stream().mapToInt(FastHand::code).toArray();
    }

    /** The big blind, first to act on the turn after a limped pot checked through the flop. */
    private static Observation turnFirst(int[] hole, Tendencies habits) {
        HandHistory history = new HandHistory(true, false, 50, 100, 10_000, 10_000, List.of(
                new PublicAction(0, false, ActionType.CALL, 100, false),
                new PublicAction(0, true, ActionType.CHECK, 100, false),
                new PublicAction(1, true, ActionType.CHECK, 0, false),
                new PublicAction(1, false, ActionType.CHECK, 0, false)));
        Opponent opponent = new Opponent(0, 9_900, 0, 0, false, false, 0, habits);
        List<Card> cards = Card.parseAll(TURN);
        List<Card> mine = List.of(card(hole[0]), card(hole[1]));
        return new Observation(mine, cards, 200, 0, true, true, false, 100,
                9_900, 9_900, 0, 100, 2, 2, 1, 0, List.of(opponent), false, history);
    }

    private static Card card(int code) {
        for (Card c : Card.parseAll("2c 2d 2h 2s 3c 3d 3h 3s 4c 4d 4h 4s 5c 5d 5h 5s 6c 6d 6h 6s 7c 7d 7h 7s 8c 8d 8h 8s "
                + "9c 9d 9h 9s Tc Td Th Ts Jc Jd Jh Js Qc Qd Qh Qs Kc Kd Kh Ks Ac Ad Ah As")) {
            if (FastHand.code(c) == code) {
                return c;
            }
        }
        throw new IllegalArgumentException("No card " + code);
    }

    /** Seen for 300 hands, folding 90% to a first bet at every size. */
    private static Tendencies overFolder() {
        Tendencies t = Tendencies.TYPICAL;
        double[] rates = AdaptiveBlueprintStrategy.BLUEPRINT_FOLDS.rates();
        int[] counts = new int[FoldProfile.CELLS];
        for (int size = 0; size < FoldProfile.SIZES; size++) {
            rates[FoldProfile.cell(false, size)] = 0.9;
            counts[FoldProfile.cell(false, size)] = 200;
        }
        return new Tendencies(t.entersPot(), t.raisesPreflop(), t.foldsToRaisePreflop(), 0.9, t.aggression(),
                t.bluffs(), 300, new FoldProfile(rates, counts));
    }

    @Test
    void the_win_table_matches_range_equity_on_the_turn_and_river() {
        Random random = new Random(3);
        for (String board : List.of(TURN, "Kh 9d 4s 2c Ah")) {
            int[] cards = codes(board);
            WinTable table = WinTable.of(java.util.Arrays.copyOf(cards, 5), cards.length, random);
            double[] everyone = new double[Cards.COMBOS];
            java.util.Arrays.fill(everyone, 1);
            for (int trial = 0; trial < 20; trial++) {
                int c = random.nextInt(Cards.COMBOS);
                int[] hole = Cards.combo(c);
                if (uses(hole, cards)) {
                    continue;
                }
                double[] expected = RangeEquity.winChances(hole, java.util.Arrays.copyOf(cards, 5), cards.length,
                        everyone, random);
                double[] row = table.row(c);
                for (int other = 0; other < Cards.COMBOS; other++) {
                    assertThat(row[other]).as("%s against %s on %s", c, other, board).isCloseTo(expected[other],
                            within(1e-9));
                }
            }
        }
    }

    private static boolean uses(int[] hole, int[] board) {
        for (int b : board) {
            if (hole[0] == b || hole[1] == b) {
                return true;
            }
        }
        return false;
    }

    @Test
    void the_batch_policy_is_what_the_adaptive_bot_plays_with_each_hand() {
        AdaptiveBlueprintStrategy adaptive = new AdaptiveBlueprintStrategy(BUCKETS, EMPTY, NEVER, 0);
        Tendencies habits = overFolder();
        int[] board = java.util.Arrays.copyOf(codes(TURN), 5);
        Observation anyone = turnFirst(codes("7c 3d"), habits);
        BlueprintStrategy.Replay shared = BlueprintStrategy.Replay.of(anyone, BUCKETS, EMPTY, adaptive.temper(anyone), null);
        int[] legal = shared.hand.legalActions();
        double[] hands = new double[Cards.COMBOS];
        for (int c = 0; c < Cards.COMBOS; c++) {
            hands[c] = uses(Cards.combo(c), codes(TURN)) ? 0 : 1;
        }
        double[][] batch = adaptive.policies(habits, shared, legal, hands, WinTable.of(board, 4, new Random(1)));
        int deviated = 0;
        for (int c = 0; c < Cards.COMBOS; c += 7) {
            if (hands[c] == 0) {
                assertThat(batch[c]).isNull();
                continue;
            }
            Observation seen = turnFirst(Cards.combo(c), habits);
            BlueprintStrategy.Replay own = BlueprintStrategy.Replay.of(seen, BUCKETS, EMPTY, adaptive.temper(seen), null);
            int bucket = BUCKETS.bucket(2, own.hole[0], own.hole[1], own.board);
            double[] base = EMPTY.strategyOrCall(own.hand.key(bucket), legal);
            double[] live = adaptive.adjust(seen, own, legal, base, new Random(5));
            for (int i = 0; i < legal.length; i++) {
                assertThat(batch[c][i]).isCloseTo(live[i], within(1e-9));
            }
            if (live[0] < 0.999) {
                deviated++;
            }
        }
        assertThat(deviated).as("hands where the model moved the bot").isPositive();
    }

    @Test
    void with_no_notes_the_adaptive_bot_is_exactly_as_exploitable_as_the_blueprint() {
        BlueprintStrategy plain = new BlueprintStrategy(BUCKETS, EMPTY, NEVER, 0);
        AdaptiveBlueprintStrategy adaptive = new AdaptiveBlueprintStrategy(BUCKETS, EMPTY, NEVER, 0);
        LocalBestResponse.Result a = new LocalBestResponse(plain, Tendencies.TYPICAL, LocalBestResponse.POSTFLOP)
                .run(16, 8, 2);
        LocalBestResponse.Result b = new LocalBestResponse(adaptive, Tendencies.TYPICAL, LocalBestResponse.POSTFLOP)
                .run(16, 8, 2);
        assertThat(b.bbPer100()).isEqualTo(a.bbPer100());
        assertThat(a.hands()).isEqualTo(32);
    }

    @Test
    void lbr_beats_a_bot_that_never_bets_or_folds() {
        BlueprintStrategy calling = new BlueprintStrategy(BUCKETS, EMPTY, NEVER, 0);
        LocalBestResponse.Result r = new LocalBestResponse(calling, Tendencies.TYPICAL, LocalBestResponse.POSTFLOP)
                .run(40, 2, 2);
        assertThat(r.bbPer100()).isPositive();
    }
}
