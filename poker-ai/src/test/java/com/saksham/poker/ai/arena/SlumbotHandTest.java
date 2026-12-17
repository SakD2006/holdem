package com.saksham.poker.ai.arena;

import static org.assertj.core.api.Assertions.assertThat;
import static org.assertj.core.api.Assertions.assertThatThrownBy;

import com.saksham.poker.ai.Decision;
import com.saksham.poker.ai.HandHistory.PublicAction;
import com.saksham.poker.ai.Observation;
import com.saksham.poker.ai.TableObserver;
import com.saksham.poker.common.action.ActionType;
import com.saksham.poker.common.card.Card;
import com.saksham.poker.common.protocol.server.PotsUpdated;
import com.saksham.poker.common.protocol.server.StreetDealt;
import java.util.List;
import org.junit.jupiter.api.Test;

/** Slumbot's action strings, read the way its own documentation and sample client read them. */
class SlumbotHandTest {

    private static final List<Card> HOLE = Card.parseAll("Ac 9d");
    private static final List<Card> BOARD = Card.parseAll("Kh 9c 4s 2d 7h");

    private static Observation observe(SlumbotHand hand) {
        TableObserver observer = new TableObserver();
        hand.messages().forEach(observer::accept);
        SlumbotHand.Request q = hand.request();
        return observer.observe(q.canCheck(), q.toCall(), q.canBet(), q.canRaise(), q.minRaiseTo(), q.maxRaiseTo());
    }

    @Test
    void the_documented_example_leaves_the_big_blind_facing_a_river_bet() {
        // From Slumbot's API page: b200c/kk/kk/kb200, with the client in the big blind.
        SlumbotHand hand = new SlumbotHand(1, 0, HOLE, "b200c/kk/kk/kb200", BOARD);
        assertThat(hand.over()).isFalse();
        assertThat(hand.request()).isEqualTo(new SlumbotHand.Request(false, 200, false, true, 400, 19_800));
        Observation seen = observe(hand);
        assertThat(seen.pot()).isEqualTo(600);
        assertThat(seen.toCall()).isEqualTo(200);
        assertThat(seen.stack()).isEqualTo(19_800);
        assertThat(seen.board()).isEqualTo(BOARD);
        assertThat(seen.history().headsUp()).isTrue();
        assertThat(seen.history().smallBlind()).isFalse();
        assertThat(seen.history().myStack()).isEqualTo(20_000);
        assertThat(seen.history().actions()).containsExactly(
                new PublicAction(0, false, ActionType.RAISE, 200, false),
                new PublicAction(0, true, ActionType.CALL, 200, false),
                new PublicAction(1, true, ActionType.CHECK, 0, false),
                new PublicAction(1, false, ActionType.CHECK, 0, false),
                new PublicAction(2, true, ActionType.CHECK, 0, false),
                new PublicAction(2, false, ActionType.CHECK, 0, false),
                new PublicAction(3, true, ActionType.CHECK, 0, false),
                new PublicAction(3, false, ActionType.BET, 200, false));
    }

    @Test
    void the_small_blind_acts_first_before_the_flop_and_the_big_blind_after_it() {
        assertThat(new SlumbotHand(1, 1, HOLE, "", List.of()).request())
                .isEqualTo(new SlumbotHand.Request(false, 50, false, true, 200, 20_000));
        assertThat(new SlumbotHand(1, 0, HOLE, "", List.of()).request()).isNull();
        // A limp is called; the big blind may check or raise.
        assertThat(new SlumbotHand(1, 0, HOLE, "c", List.of()).request())
                .isEqualTo(new SlumbotHand.Request(true, 0, false, true, 200, 20_000));
        // After the big blind checks, the flop: big blind first, and only once the cards are known.
        assertThat(new SlumbotHand(1, 0, HOLE, "ck/", List.of()).request()).isNull();
        assertThat(new SlumbotHand(1, 0, HOLE, "ck/", BOARD.subList(0, 3)).request())
                .isEqualTo(new SlumbotHand.Request(true, 0, true, false, 100, 19_900));
        assertThat(new SlumbotHand(1, 1, HOLE, "ck/", BOARD.subList(0, 3)).request()).isNull();
    }

    @Test
    void a_raise_must_grow_by_the_last_raise_and_bets_count_on_their_street_only() {
        SlumbotHand hand = new SlumbotHand(1, 1, HOLE, "b300b900", List.of());
        // Raised from 300 to 900: the next raise must be at least 600 more.
        assertThat(hand.request()).isEqualTo(new SlumbotHand.Request(false, 600, false, true, 1_500, 20_000));
        hand = new SlumbotHand(1, 0, HOLE, "b200c/b400", BOARD.subList(0, 3));
        assertThat(hand.request()).isNull(); // the big blind bet first on the flop; the button is to act
        hand = new SlumbotHand(1, 1, HOLE, "b200c/b400", BOARD.subList(0, 3));
        assertThat(hand.request()).isEqualTo(new SlumbotHand.Request(false, 400, false, true, 800, 19_800));
    }

    @Test
    void an_all_in_deals_the_remaining_streets_without_action() {
        SlumbotHand hand = new SlumbotHand(1, 0, HOLE, "b20000c///", BOARD);
        assertThat(hand.over()).isTrue();
        assertThat(hand.request()).isNull();
        assertThat(hand.messages().stream().filter(m -> m instanceof StreetDealt)).hasSize(3);
        assertThat(hand.messages().stream().filter(m -> m instanceof PotsUpdated)).hasSize(4);
        // Facing the shove, the big blind may only call or fold.
        assertThat(new SlumbotHand(1, 0, HOLE, "b20000", List.of()).request())
                .isEqualTo(new SlumbotHand.Request(false, 19_900, false, false, 0, 0));
    }

    @Test
    void a_fold_ends_the_hand() {
        assertThat(new SlumbotHand(1, 1, HOLE, "f", List.of()).over()).isTrue();
        assertThat(new SlumbotHand(1, 0, HOLE, "b200f", List.of()).over()).isTrue();
    }

    @Test
    void decisions_are_written_in_slumbots_notation() {
        assertThat(SlumbotHand.incr(Decision.fold())).isEqualTo("f");
        assertThat(SlumbotHand.incr(Decision.check())).isEqualTo("k");
        assertThat(SlumbotHand.incr(Decision.call())).isEqualTo("c");
        assertThat(SlumbotHand.incr(Decision.raise(600))).isEqualTo("b600");
        assertThat(SlumbotHand.incr(Decision.bet(150))).isEqualTo("b150");
    }

    @Test
    void impossible_strings_are_refused() {
        assertThatThrownBy(() -> new SlumbotHand(1, 0, HOLE, "k", List.of())).isInstanceOf(IllegalArgumentException.class);
        assertThatThrownBy(() -> new SlumbotHand(1, 0, HOLE, "b100", List.of())).isInstanceOf(IllegalArgumentException.class);
        assertThatThrownBy(() -> new SlumbotHand(1, 0, HOLE, "fc", List.of())).isInstanceOf(IllegalArgumentException.class);
        assertThatThrownBy(() -> new SlumbotHand(1, 0, HOLE, "b20001", List.of())).isInstanceOf(IllegalArgumentException.class);
    }
}
