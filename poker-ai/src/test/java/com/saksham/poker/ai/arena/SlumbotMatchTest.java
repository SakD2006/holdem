package com.saksham.poker.ai.arena;

import static org.assertj.core.api.Assertions.assertThat;
import static org.assertj.core.api.Assertions.assertThatThrownBy;

import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import com.fasterxml.jackson.databind.node.ObjectNode;
import com.saksham.poker.ai.BotStrategy;
import com.saksham.poker.ai.Decision;
import com.saksham.poker.ai.Observation;
import java.io.IOException;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.Deque;
import java.util.List;
import java.util.Random;
import org.junit.jupiter.api.Test;

/** A match against a scripted Slumbot: what the bot is shown and what it sends back. */
class SlumbotMatchTest {

    private static final ObjectMapper JSON = new ObjectMapper();

    /** Answers in order; checks that each action sent is the one the script expects. */
    private static final class Scripted implements SlumbotApi {
        final Deque<String> answers = new ArrayDeque<>();
        final Deque<String> expected = new ArrayDeque<>();
        final List<String> tokens = new ArrayList<>();

        Scripted answer(String json) {
            answers.add(json.replace('\'', '"'));
            return this;
        }

        Scripted expect(String incr) {
            expected.add(incr);
            return this;
        }

        @Override
        public JsonNode newHand(String token) throws IOException {
            tokens.add(token);
            return JSON.readTree(answers.remove());
        }

        @Override
        public JsonNode act(String token, String incr) throws IOException {
            tokens.add(token);
            assertThat(incr).isEqualTo(expected.remove());
            return JSON.readTree(answers.remove());
        }

        @Override
        public JsonNode login(String username, String password) {
            throw new AssertionError("not used");
        }
    }

    /** Calls a raise, checks when it may, and records what it saw. */
    private static final class Recorder extends BotStrategy {
        final List<Observation> seen = new ArrayList<>();

        @Override
        public String name() {
            return "recorder";
        }

        @Override
        protected Decision choose(Observation seen, Random random) {
            this.seen.add(seen);
            return seen.canCheck() ? Decision.check() : Decision.call();
        }
    }

    @Test
    void plays_both_seats_and_feeds_the_bot_only_public_information() throws IOException {
        Scripted slumbot = new Scripted()
                // Hand 1: the bot is the big blind; Slumbot raises, the bot calls and checks down.
                .answer("{'action':'b200','client_pos':0,'hole_cards':['Ac','9d'],'board':[],'token':'t1'}")
                .expect("c").answer("{'action':'b200c/','client_pos':0,'hole_cards':['Ac','9d'],"
                        + "'board':['Kh','9c','4s'],'token':'t1'}")
                .expect("k").answer("{'action':'b200c/kk/','client_pos':0,'hole_cards':['Ac','9d'],"
                        + "'board':['Kh','9c','4s','2d'],'token':'t2'}")
                .expect("k").answer("{'action':'b200c/kk/kk/','client_pos':0,'hole_cards':['Ac','9d'],"
                        + "'board':['Kh','9c','4s','2d','7h'],'token':'t2'}")
                .expect("k").answer("{'action':'b200c/kk/kk/kk','client_pos':0,'hole_cards':['Ac','9d'],"
                        + "'board':['Kh','9c','4s','2d','7h'],'bot_hole_cards':['Qs','Qd'],'winnings':-200,'baseline_winnings':300,"
                        + "'token':'t2'}")
                // Hand 2: the bot is the button; it limps, Slumbot raises and keeps betting.
                .answer("{'action':'','client_pos':1,'hole_cards':['Th','Tc'],'board':[],'token':'t2'}")
                .expect("c").answer("{'action':'cb400','client_pos':1,'hole_cards':['Th','Tc'],'board':[],"
                        + "'token':'t2'}")
                .expect("c").answer("{'action':'cb400c/b400','client_pos':1,'hole_cards':['Th','Tc'],"
                        + "'board':['2s','5d','8c'],'token':'t2'}")
                .expect("c").answer("{'action':'cb400c/b400c/k','client_pos':1,'hole_cards':['Th','Tc'],"
                        + "'board':['2s','5d','8c','Jh'],'token':'t2'}")
                .expect("k").answer("{'action':'cb400c/b400c/kk/b1000','client_pos':1,'hole_cards':['Th','Tc'],"
                        + "'board':['2s','5d','8c','Jh','3d'],'token':'t2'}")
                .expect("c").answer("{'action':'cb400c/b400c/kk/b1000c','client_pos':1,'hole_cards':['Th','Tc'],"
                        + "'board':['2s','5d','8c','Jh','3d'],'bot_hole_cards':['Ah','Ad'],'winnings':-1800,"
                        + "'token':'t2'}");
        Recorder bot = new Recorder();
        List<ObjectNode> log = new ArrayList<>();
        SlumbotMatch.Result result = new SlumbotMatch(slumbot, bot, new Random(1)).play(2, null, log::add);

        assertThat(slumbot.expected).isEmpty();
        assertThat(slumbot.answers).isEmpty();
        assertThat(result.winnings()).containsExactly(-200L, -1800L);
        assertThat(result.mbbPerHand()).isEqualTo(-10_000);
        assertThat(result.baselines()).containsExactly(300L);
        assertThat(result.baselineMbbPerHand()).isEqualTo(3_000);
        assertThat(result.token()).isEqualTo("t2");
        // The first request had no token; later ones use the newest token Slumbot gave.
        assertThat(slumbot.tokens.get(0)).isNull();
        assertThat(slumbot.tokens.get(3)).isEqualTo("t2");
        assertThat(log).hasSize(2);
        assertThat(log.get(1).get("sent")).hasSize(5);

        // What the bot saw at its first decision of each hand.
        Observation first = bot.seen.get(0);
        assertThat(first.toCall()).isEqualTo(100);
        assertThat(first.pot()).isEqualTo(300);
        assertThat(first.history().smallBlind()).isFalse();
        Observation button = bot.seen.get(4);
        assertThat(button.toCall()).isEqualTo(50);
        assertThat(button.history().smallBlind()).isTrue();
        assertThat(button.history().actions()).isEmpty();
        // Its last decision: facing the river bet of 1,000 into 1,600.
        Observation river = bot.seen.get(bot.seen.size() - 1);
        assertThat(river.pot()).isEqualTo(2_600);
        assertThat(river.toCall()).isEqualTo(1_000);
        // It never saw Slumbot's cards before the hand was over: no observation carries them.
        assertThat(bot.seen).allSatisfy(o -> assertThat(o.holeCards()).doesNotContainAnyElementsOf(
                com.saksham.poker.common.card.Card.parseAll("Qs Qd Ah Ad")));
    }

    @Test
    void an_error_from_slumbot_stops_the_match() {
        Scripted slumbot = new Scripted().answer("{'error_msg':'Unknown token'}");
        assertThatThrownBy(() -> new SlumbotMatch(slumbot, new Recorder(), new Random(1)).play(1, "x", r -> { }))
                .isInstanceOf(IOException.class).hasMessageContaining("Unknown token");
    }
}
