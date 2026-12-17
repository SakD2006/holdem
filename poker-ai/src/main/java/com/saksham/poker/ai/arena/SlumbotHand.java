package com.saksham.poker.ai.arena;

import com.saksham.poker.ai.Decision;
import com.saksham.poker.common.action.ActionType;
import com.saksham.poker.common.card.Card;
import com.saksham.poker.common.protocol.ServerMessage;
import com.saksham.poker.common.protocol.dto.PotInfo;
import com.saksham.poker.common.protocol.dto.ShownHandInfo;
import com.saksham.poker.common.protocol.server.BlindPosted;
import com.saksham.poker.common.protocol.server.HandEnded;
import com.saksham.poker.common.protocol.server.HandStarted;
import com.saksham.poker.common.protocol.server.HoleCards;
import com.saksham.poker.common.protocol.server.PlayerActed;
import com.saksham.poker.common.protocol.server.PotsUpdated;
import com.saksham.poker.common.protocol.server.Showdown;
import com.saksham.poker.common.protocol.server.StreetDealt;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;

/**
 * One hand against Slumbot, read from the action string its API sends. It turns the string into the
 * messages our server would send the bot's seat, so the bot is fed through its usual
 * {@link com.saksham.poker.ai.TableObserver} and sees only what a person in its seat would, and it
 * turns the bot's {@link Decision} back into Slumbot's notation.
 *
 * <p>Slumbot's rules: blinds of 50 and 100, stacks of 20,000 reset every hand. Position 1 is the small
 * blind and button, first to act before the flop; position 0 is the big blind, first after it. The
 * action string uses {@code k} (check), {@code c} (call), {@code f} (fold) and {@code bN} (bet or raise
 * so that the player's chips on this street total N), with {@code /} between streets.
 *
 * <p>The bot always sits in seat 0 and Slumbot in seat 1. Pure: no I/O.
 */
public final class SlumbotHand {

    public static final long SMALL_BLIND = 50;
    public static final long BIG_BLIND = 100;
    public static final long STACK = 20_000;
    private static final String[] STREETS = {"PREFLOP", "FLOP", "TURN", "RIVER"};
    private static final int[] BOARD_SIZE = {0, 3, 4, 5};

    /** What the rules allow the bot right now, in the terms of {@link com.saksham.poker.ai.TableObserver#observe}. */
    public record Request(boolean canCheck, long toCall, boolean canBet, boolean canRaise, long minRaiseTo,
            long maxRaiseTo) {
    }

    private final long smallBlind;
    private final long bigBlind;
    private final long startStack;
    private final long handNo;
    private final int clientPos;
    private final List<Card> hole;
    private final List<ServerMessage> messages = new ArrayList<>();

    // Betting state by position (0 = big blind, 1 = small blind).
    private final long[] committed = new long[2];
    private final long[] streetBet = new long[2];
    private final boolean[] acted = new boolean[2];
    private long currentBet;
    private long minRaise;
    private int street;
    private int toAct;
    private boolean folded;
    private boolean streetClosed;
    /** Whether the current street's cards have been announced; true before the flop. */
    private boolean dealt = true;

    /**
     * Replays a hand.
     *
     * @param handNo a number for the hand, carried into {@link HandStarted}
     * @param clientPos the bot's position as Slumbot gives it: 0 big blind, 1 small blind
     * @param hole the bot's cards
     * @param action Slumbot's action string so far
     * @param board the community cards so far
     */
    public SlumbotHand(long handNo, int clientPos, List<Card> hole, String action, List<Card> board) {
        this(handNo, clientPos, hole, action, board, SMALL_BLIND, BIG_BLIND, STACK);
    }

    /** Replays a hand in the same notation at other stakes; {@code startStack} is each player's chips at the start. */
    public SlumbotHand(long handNo, int clientPos, List<Card> hole, String action, List<Card> board, long smallBlind,
            long bigBlind, long startStack) {
        if (smallBlind <= 0 || bigBlind < smallBlind || startStack <= bigBlind) {
            throw new IllegalArgumentException("Blinds must be positive and stacks larger than the big blind.");
        }
        this.smallBlind = smallBlind;
        this.bigBlind = bigBlind;
        this.startStack = startStack;
        if (clientPos != 0 && clientPos != 1) {
            throw new IllegalArgumentException("client_pos must be 0 or 1, got " + clientPos + ".");
        }
        this.handNo = handNo;
        this.clientPos = clientPos;
        this.hole = List.copyOf(hole);
        start();
        replay(action == null ? "" : action, board == null ? List.of() : board);
    }

    private int seat(int pos) {
        return pos == clientPos ? 0 : 1;
    }

    private void start() {
        int button = seat(1);
        messages.add(new HandStarted(handNo, button, button, seat(0), smallBlind, bigBlind,
                Map.of(0, startStack, 1, startStack)));
        messages.add(new BlindPosted(seat(1), smallBlind, false, false));
        messages.add(new BlindPosted(seat(0), bigBlind, true, false));
        messages.add(new HoleCards(0, hole));
        committed[0] = streetBet[0] = bigBlind;
        committed[1] = streetBet[1] = smallBlind;
        currentBet = bigBlind;
        minRaise = bigBlind;
        street = 0;
        toAct = 1;
    }

    private long stack(int pos) {
        return startStack - committed[pos];
    }

    private boolean someoneAllIn() {
        return stack(0) == 0 || stack(1) == 0;
    }

    private void replay(String action, List<Card> board) {
        int i = 0;
        while (i < action.length()) {
            char c = action.charAt(i++);
            if (c == '/') {
                continue;
            }
            if (folded || street > 3) {
                throw new IllegalArgumentException("Action after the hand ended in \"" + action + "\".");
            }
            switch (c) {
                case 'k' -> {
                    if (streetBet[toAct] != currentBet) {
                        throw new IllegalArgumentException("Check facing a bet in \"" + action + "\".");
                    }
                    act(ActionType.CHECK, 0);
                }
                case 'c' -> {
                    long pay = Math.min(stack(toAct), currentBet - streetBet[toAct]);
                    if (pay <= 0) {
                        throw new IllegalArgumentException("Call with nothing to call in \"" + action + "\".");
                    }
                    act(ActionType.CALL, pay);
                }
                case 'f' -> {
                    messages.add(new PlayerActed(seat(toAct), ActionType.FOLD, 0, streetBet[toAct], stack(toAct),
                            false));
                    folded = true;
                }
                case 'b' -> {
                    int j = i;
                    while (i < action.length() && Character.isDigit(action.charAt(i))) {
                        i++;
                    }
                    if (i == j) {
                        throw new IllegalArgumentException("Bet without an amount in \"" + action + "\".");
                    }
                    long to = Long.parseLong(action.substring(j, i));
                    long pay = to - streetBet[toAct];
                    if (to <= currentBet || pay > stack(toAct)) {
                        throw new IllegalArgumentException("Bet to " + to + " is not legal in \"" + action + "\".");
                    }
                    minRaise = Math.max(minRaise, to - currentBet);
                    ActionType type = currentBet == 0 ? ActionType.BET : ActionType.RAISE;
                    currentBet = to;
                    acted[1 - toAct] = false;
                    act(type, pay);
                }
                default -> throw new IllegalArgumentException("Unexpected '" + c + "' in \"" + action + "\".");
            }
            if (streetClosed) {
                nextStreet(board);
            }
        }
        // Streets already dealt with no action left, as after an all-in.
        while (!folded && street <= 3 && streetClosed) {
            nextStreet(board);
        }
        dealAvailable(board);
    }

    private void act(ActionType type, long pay) {
        committed[toAct] += pay;
        streetBet[toAct] += pay;
        acted[toAct] = true;
        messages.add(new PlayerActed(seat(toAct), type, pay, streetBet[toAct], stack(toAct), stack(toAct) == 0));
        int other = 1 - toAct;
        if (streetBet[0] == streetBet[1] && acted[0] && acted[1] || type == ActionType.CALL && someoneAllIn()) {
            streetClosed = true;
        } else {
            toAct = other;
        }
    }

    /** Collects the street's bets and moves on; the next street's cards come with {@link #dealAvailable}. */
    private void nextStreet(List<Card> board) {
        if (!streetClosed) {
            return;
        }
        messages.add(new PotsUpdated(List.of(new PotInfo(committed[0] + committed[1], List.of(0, 1)))));
        streetClosed = false;
        street++;
        streetBet[0] = streetBet[1] = 0;
        acted[0] = acted[1] = false;
        currentBet = 0;
        minRaise = bigBlind;
        toAct = 0;
        dealt = false;
        if (street <= 3) {
            dealAvailable(board);
            if (someoneAllIn()) {
                streetClosed = true; // nobody can act; the next street follows at once
            }
        }
    }

    private void dealAvailable(List<Card> board) {
        if (dealt || street < 1 || street > 3 || board.size() < BOARD_SIZE[street]) {
            return;
        }
        List<Card> sofar = List.copyOf(board.subList(0, BOARD_SIZE[street]));
        messages.add(new StreetDealt(STREETS[street], sofar.subList(BOARD_SIZE[street - 1], BOARD_SIZE[street]),
                sofar));
        dealt = true;
    }

    /** Every message for the hand so far, oldest first. */
    public List<ServerMessage> messages() {
        return List.copyOf(messages);
    }

    /** True once a player has folded or the river's betting is over. */
    public boolean over() {
        return folded || street > 3;
    }

    /** How many community cards must be out before anyone can act; more than the board has while a street waits. */
    public int boardNeeded() {
        return over() ? 0 : BOARD_SIZE[street];
    }

    /** The bot's limits if it is the bot's turn, or null. */
    public Request request() {
        return toAct == clientPos ? limits() : null;
    }

    /** The limits of whoever is to act, or null if nobody is (the hand is over or cards are due). */
    public Request limits() {
        if (over() || streetClosed || street >= 1 && !dealt) {
            return null;
        }
        int me = toAct;
        int other = 1 - me;
        long toCall = Math.min(stack(me), currentBet - streetBet[me]);
        long allInTo = streetBet[me] + stack(me);
        boolean mayRaise = stack(other) > 0 && stack(me) > toCall;
        if (!mayRaise) {
            return new Request(toCall == 0, toCall, false, false, 0, 0);
        }
        long fullRaiseTo = currentBet == 0 ? bigBlind : currentBet + minRaise;
        return new Request(toCall == 0, toCall, currentBet == 0, currentBet > 0, Math.min(fullRaiseTo, allInTo),
                allInTo);
    }

    /** The messages that end the hand: cards shown at a showdown, then the result. */
    public List<ServerMessage> ending(long winnings, List<Card> slumbotCards) {
        List<ServerMessage> end = new ArrayList<>();
        if (!folded && slumbotCards != null && slumbotCards.size() == 2) {
            end.add(new Showdown(List.of(new ShownHandInfo(0, hole, ""), new ShownHandInfo(1, slumbotCards, ""))));
        }
        end.add(new HandEnded(List.of(), Map.of(0, winnings, 1, -winnings),
                Map.of(0, startStack + winnings, 1, startStack - winnings)));
        return end;
    }

    /** The bot's decision in Slumbot's notation. Bets and raises give the bot's street total. */
    public static String incr(Decision decision) {
        return switch (decision.type()) {
            case FOLD -> "f";
            case CHECK -> "k";
            case CALL -> "c";
            case BET, RAISE -> "b" + decision.amount();
            default -> throw new IllegalArgumentException("Not a decision Slumbot takes: " + decision);
        };
    }
}
