package com.saksham.poker.ai.arena;

import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import com.fasterxml.jackson.databind.node.ArrayNode;
import com.fasterxml.jackson.databind.node.ObjectNode;
import com.saksham.poker.ai.BotStrategy;
import com.saksham.poker.ai.Decision;
import com.saksham.poker.ai.Observation;
import com.saksham.poker.ai.TableObserver;
import com.saksham.poker.common.card.Card;
import com.saksham.poker.common.protocol.ServerMessage;
import java.io.IOException;
import java.util.ArrayList;
import java.util.List;
import java.util.Random;
import java.util.function.Consumer;

/**
 * Plays hands against Slumbot through its API. Every answer is replayed by {@link SlumbotHand} into
 * the messages our server would send, which a {@link TableObserver} turns into the bot's
 * {@link Observation}: the bot is fed exactly as at one of our tables and learns nothing a person in
 * its seat would not. One thread; the bot may use its own helpers for search.
 */
public final class SlumbotMatch {

    /** The outcome of the hands played: chips won by the bot in each, in order. */
    public record Result(List<Long> winnings, String token) {

        public int hands() {
            return winnings.size();
        }

        /** Mean result in milli-big-blinds per hand. */
        public double mbbPerHand() {
            return winnings.stream().mapToLong(Long::longValue).average().orElse(0) * 1000 / SlumbotHand.BIG_BLIND;
        }

        /** Half-width of the 95% interval of {@link #mbbPerHand}. */
        public double margin() {
            int n = hands();
            if (n < 2) {
                return Double.NaN;
            }
            double mean = mbbPerHand();
            double sum = 0;
            for (long w : winnings) {
                double x = w * 1000.0 / SlumbotHand.BIG_BLIND - mean;
                sum += x * x;
            }
            return 1.96 * Math.sqrt(sum / (n - 1) / n);
        }
    }

    private static final ObjectMapper JSON = new ObjectMapper();

    private final SlumbotApi api;
    private final BotStrategy bot;
    private final Random random;
    private final TableObserver observer = new TableObserver();

    public SlumbotMatch(SlumbotApi api, BotStrategy bot, Random random) {
        this.api = api;
        this.bot = bot;
        this.random = random;
    }

    /**
     * Plays {@code hands} hands.
     *
     * @param token a session or login token, or null
     * @param log receives one JSON record per finished hand: every answer and every action sent
     */
    public Result play(int hands, String token, Consumer<ObjectNode> log) throws IOException {
        List<Long> winnings = new ArrayList<>();
        for (int n = 0; n < hands; n++) {
            ObjectNode record = JSON.createObjectNode();
            record.put("hand", n);
            ArrayNode answers = record.putArray("answers");
            ArrayNode sent = record.putArray("sent");
            JsonNode r = checked(api.newHand(token));
            int fed = 0;
            while (true) {
                answers.add(r);
                if (r.hasNonNull("token")) {
                    token = r.get("token").asText();
                }
                SlumbotHand hand = new SlumbotHand(n, r.get("client_pos").asInt(), cards(r.get("hole_cards")),
                        r.path("action").asText(""), cards(r.get("board")));
                List<ServerMessage> messages = hand.messages();
                for (; fed < messages.size(); fed++) {
                    observer.accept(messages.get(fed));
                }
                if (r.has("winnings")) {
                    long won = r.get("winnings").asLong();
                    hand.ending(won, cards(r.get("bot_hole_cards"))).forEach(observer::accept);
                    winnings.add(won);
                    record.put("winnings", won);
                    break;
                }
                SlumbotHand.Request q = hand.request();
                if (q == null) {
                    throw new IOException("Slumbot's answer leaves the hand unfinished but not the bot's turn: " + r);
                }
                Observation seen = observer.observe(q.canCheck(), q.toCall(), q.canBet(), q.canRaise(), q.minRaiseTo(),
                        q.maxRaiseTo());
                Decision decision = bot.decide(seen, random);
                String incr = SlumbotHand.incr(decision);
                sent.add(incr);
                r = checked(api.act(token, incr));
            }
            log.accept(record);
        }
        return new Result(List.copyOf(winnings), token);
    }

    private static JsonNode checked(JsonNode r) throws IOException {
        if (r == null || r.has("error_msg")) {
            throw new IOException("Slumbot refused: " + (r == null ? "no answer" : r.get("error_msg").asText()));
        }
        return r;
    }

    private static List<Card> cards(JsonNode array) {
        List<Card> out = new ArrayList<>();
        if (array != null && array.isArray()) {
            for (JsonNode c : array) {
                out.add(Card.parse(c.asText()));
            }
        }
        return out;
    }
}
