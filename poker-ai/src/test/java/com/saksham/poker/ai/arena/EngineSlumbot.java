package com.saksham.poker.ai.arena;

import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import com.fasterxml.jackson.databind.node.ArrayNode;
import com.fasterxml.jackson.databind.node.ObjectNode;
import com.saksham.poker.common.card.Card;
import com.saksham.poker.common.action.Bet;
import com.saksham.poker.common.action.Call;
import com.saksham.poker.common.action.Check;
import com.saksham.poker.common.action.Fold;
import com.saksham.poker.common.action.PlayerAction;
import com.saksham.poker.common.action.Raise;
import com.saksham.poker.engine.card.Deck;
import com.saksham.poker.engine.event.ActionRequested;
import com.saksham.poker.engine.event.GameEvent;
import com.saksham.poker.engine.event.HoleCardsDealt;
import com.saksham.poker.engine.event.PlayerActed;
import com.saksham.poker.engine.event.ShowdownRevealed;
import com.saksham.poker.engine.event.StreetDealt;
import com.saksham.poker.common.exception.GameRuleException;
import com.saksham.poker.engine.hand.HandConfig;
import com.saksham.poker.engine.hand.HoldemHand;
import com.saksham.poker.engine.rules.LegalActions;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Map;
import java.util.Random;

/**
 * A stand-in for Slumbot's server, refereed by our own rules engine: it deals real hands, plays a
 * random but legal opponent, and answers in Slumbot's format (action string, positions, cards,
 * winnings). It lets a whole match be checked offline against the engine, the authority on the
 * rules. Engine seat 0 is the client, seat 1 the opponent; as on Slumbot, the client starts in the big
 * blind and the seats alternate.
 */
final class EngineSlumbot implements SlumbotApi {

    private static final ObjectMapper JSON = new ObjectMapper();
    private final Random random;
    private final List<Card> cards = new ArrayList<>(Deck.standardOrder());
    private HoldemHand hand;
    private int handNo;
    private int clientPos;
    private StringBuilder action;
    private List<Card> hole = List.of();
    private List<Card> theirs = List.of();
    private boolean showdown;
    /** The engine's limits at the client's current turn, for tests to compare with. */
    LegalActions clientLegal;
    /** The engine's net result for the client in each finished hand. */
    final List<Long> nets = new ArrayList<>();

    EngineSlumbot(long seed) {
        this.random = new Random(seed);
    }

    @Override
    public JsonNode newHand(String token) {
        Collections.shuffle(cards, random);
        clientPos = handNo % 2 == 0 ? 0 : 1; // 0: the client is the big blind
        handNo++;
        int button = clientPos == 1 ? 0 : 1;
        hand = new HoldemHand(new HandConfig(SlumbotHand.SMALL_BLIND, SlumbotHand.BIG_BLIND, button,
                Map.of(0, SlumbotHand.STACK, 1, SlumbotHand.STACK)), new Deck(cards));
        action = new StringBuilder();
        showdown = false;
        List<GameEvent> started = hand.start();
        if (hand.smallBlindSeat() != button) {
            throw new AssertionError("heads-up, the button posts the small blind");
        }
        return advance(started);
    }

    @Override
    public JsonNode act(String token, String incr) {
        PlayerAction a = switch (incr.charAt(0)) {
            case 'f' -> new Fold();
            case 'k' -> new Check();
            case 'c' -> new Call();
            case 'b' -> {
                long to = Long.parseLong(incr.substring(1));
                yield clientLegal.canBet() ? new Bet(to) : new Raise(to);
            }
            default -> throw new AssertionError("bad incr " + incr);
        };
        try {
            return advance(hand.apply(0, a));
        } catch (GameRuleException e) {
            throw new AssertionError("the client sent an illegal action " + incr + " after " + action, e);
        }
    }

    @Override
    public JsonNode login(String username, String password) {
        throw new UnsupportedOperationException();
    }

    /** Plays the opponent until the client must act or the hand ends, then answers. */
    private JsonNode advance(List<GameEvent> events) {
        while (true) {
            ActionRequested turn = record(events);
            if (turn == null) {
                return answer(true);
            }
            if (turn.seat() == 0) {
                clientLegal = turn.legal();
                return answer(false);
            }
            try {
                events = hand.apply(1, opponent(turn.legal()));
            } catch (GameRuleException e) {
                throw new AssertionError(e);
            }
        }
    }

    private ActionRequested record(List<GameEvent> events) {
        ActionRequested turn = null;
        for (GameEvent event : events) {
            if (event instanceof HoleCardsDealt e) {
                if (e.seat() == 0) {
                    hole = e.cards();
                } else {
                    theirs = e.cards();
                }
            } else if (event instanceof PlayerActed e) {
                action.append(switch (e.type()) {
                    case FOLD -> "f";
                    case CHECK -> "k";
                    case CALL -> "c";
                    default -> "b" + e.streetBet();
                });
            } else if (event instanceof StreetDealt) {
                action.append('/');
            } else if (event instanceof ShowdownRevealed) {
                showdown = true;
            } else if (event instanceof ActionRequested e) {
                turn = e;
            }
        }
        return turn;
    }

    private PlayerAction opponent(LegalActions legal) {
        double u = random.nextDouble();
        if ((legal.canBet() || legal.canRaise()) && u < 0.35) {
            double v = random.nextDouble();
            long to = v < 0.4 ? legal.minRaiseTo() : v < 0.6 ? legal.maxRaiseTo()
                    : legal.minRaiseTo() + (long) (random.nextDouble() * (legal.maxRaiseTo() - legal.minRaiseTo()));
            return legal.canBet() ? new Bet(to) : new Raise(to);
        }
        if (legal.canCheck()) {
            return new Check();
        }
        return u < 0.5 ? new Fold() : new Call();
    }

    private JsonNode answer(boolean over) {
        ObjectNode r = JSON.createObjectNode();
        r.put("action", action.toString());
        r.put("client_pos", clientPos);
        ArrayNode h = r.putArray("hole_cards");
        hole.forEach(c -> h.add(c.toString()));
        ArrayNode b = r.putArray("board");
        hand.board().forEach(c -> b.add(c.toString()));
        r.put("token", "engine");
        if (over) {
            long net = hand.result().net(0);
            nets.add(net);
            r.put("winnings", net);
            if (showdown) {
                ArrayNode t = r.putArray("bot_hole_cards");
                theirs.forEach(c -> t.add(c.toString()));
            }
        }
        return r;
    }

    /** True if the answer's actions written so far are only of the kinds Slumbot uses. */
    static boolean slumbotNotation(String action) {
        return action.matches("([kcf]|b\\d+|/)*");
    }
}
