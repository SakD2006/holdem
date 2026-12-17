package com.saksham.poker.ai.advisor;

import com.saksham.poker.ai.Decision;
import com.saksham.poker.ai.Observation;
import com.saksham.poker.ai.TableObserver;
import com.saksham.poker.ai.arena.SlumbotHand;
import com.saksham.poker.ai.blueprint.BlueprintStrategy;
import com.saksham.poker.common.action.ActionType;
import com.saksham.poker.common.card.Card;
import java.io.BufferedReader;
import java.io.IOException;
import java.io.PrintStream;
import java.math.BigDecimal;
import java.math.RoundingMode;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.Deque;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Random;

/**
 * The conversation with the person at the keyboard: asks for each hand as it is played and prints the
 * bot's advice whenever it is their turn. Hands are kept in {@link SlumbotHand}'s notation, with both
 * stacks set to the smaller one, since chips the other player cannot match never matter.
 */
public final class AdvisorSession {

    /** Chips are held in hundredths, so that blinds such as 0.50/1 work. */
    private static final int UNIT = 100;
    private static final String[] STREETS = {"", "Flop (3 cards)", "Turn card", "River card"};
    private static final String HELP = """
            Cards: rank then suit, such as Ah Td 9c (suits: c d h s).
            Actions: k = check, c = call, f = fold, a = all-in, or a number such as 300 for a bet or raise.
            A number is the player's TOTAL bet on this street: raising a bet of 100 up to 300 is 300, not 200.
            Any time: undo = take back the last entry, new = next hand, help, quit.""";

    /** The bot for a stack depth, and the depth it was trained for, both in big blinds. */
    public record Bot(BlueprintStrategy strategy, int trainedDepth) {
    }

    /** Chooses the bot for a stack depth in big blinds. */
    public interface Bots {
        Bot forDepth(double bigBlinds);
    }

    /** A hand as entered so far. */
    private record State(String action, List<Card> board) {
    }

    /** Typed at any prompt to leave what is being asked. */
    private static final class Command extends RuntimeException {
        private static final long serialVersionUID = 1L;
        private final String word;

        Command(String word) {
            super(word, null, false, false);
            this.word = word;
        }
    }

    private final BufferedReader in;
    private final PrintStream out;
    private final Bots bots;
    private final Random random;
    private long smallBlind;
    private long bigBlind;
    private long stack;
    private boolean button;
    private long handNo;

    public AdvisorSession(BufferedReader in, PrintStream out, Bots bots, Random random) {
        this.in = in;
        this.out = out;
        this.bots = bots;
        this.random = random;
    }

    /** Runs until the person quits or the input ends. */
    public void run() throws IOException {
        out.println("Heads-up advisor. For games against bots, players who have agreed to it, and hand review.");
        out.println(HELP);
        try {
            while (true) {
                try {
                    hand();
                } catch (Command c) {
                    quitIfAsked(c);
                }
            }
        } catch (Command quit) {
            out.println("Bye.");
        }
    }

    private static void quitIfAsked(Command c) {
        if (c.word.equals("quit")) {
            throw c;
        }
    }

    private void blinds() throws IOException {
        while (true) {
            String answer = ask(smallBlind == 0 ? "Blinds, small/big, such as 50/100"
                    : "Blinds [Enter = " + text(smallBlind) + "/" + text(bigBlind) + "]");
            if (answer.isEmpty() && smallBlind > 0) {
                return;
            }
            String[] parts = answer.split("[/\\s]+");
            try {
                long small = chips(parts[0]);
                long big = chips(parts.length == 2 ? parts[1] : "");
                if (small <= 0 || big < small) {
                    throw new IllegalArgumentException("The big blind must be at least the small blind.");
                }
                if (big != bigBlind) {
                    stack = Math.max(stack, 100 * big); // a new default; the stack is asked next
                }
                smallBlind = small;
                bigBlind = big;
                return;
            } catch (IllegalArgumentException e) {
                out.println("  " + e.getMessage());
            }
        }
    }

    private void hand() throws IOException {
        handNo++;
        out.println("\n--- Hand " + handNo + " ---");
        blinds();
        button = askButton(handNo == 1 || !button);
        stack = askStack();
        List<Card> hole = askCards("Your cards", 2, List.of());
        double depth = (double) stack / bigBlind;
        Bot bot = bots.forDepth(depth);
        if (depth < 0.7 * bot.trainedDepth() || depth > 1.4 * bot.trainedDepth()) {
            out.printf(Locale.ROOT, "  Note: stacks are %.0f big blinds, but this strategy was trained at %d. "
                    + "Expect weaker advice.%n", depth, bot.trainedDepth());
        }
        Deque<State> before = new ArrayDeque<>();
        State now = new State("", List.of());
        while (true) {
            SlumbotHand hand = replay(hole, now);
            if (hand.over()) {
                out.println(now.action().endsWith("f") ? "Hand over." : "No more decisions in this hand.");
                String answer = null;
                try {
                    answer = ask("Enter for the next hand, or undo");
                } catch (Command c) {
                    if (!c.word.equals("undo")) {
                        throw c;
                    }
                }
                if (answer != null) {
                    return;
                }
                now = before.pop();
                continue;
            }
            try {
                State next;
                if (hand.limits() == null) {
                    next = deal(hand, hole, now);
                } else if (hand.request() != null) {
                    Decision advice = advise(bot.strategy(), hand);
                    next = new State(now.action() + askAction("You did [Enter = as advised]", hand.limits(), advice),
                            now.board());
                } else {
                    next = new State(now.action() + askAction("Opponent did", hand.limits(), null), now.board());
                }
                before.push(now);
                now = next;
            } catch (Command c) {
                if (!c.word.equals("undo")) {
                    throw c;
                }
                if (before.isEmpty()) {
                    out.println("  Starting this hand again.");
                    handNo--;
                    button = !button;
                    return;
                }
                now = before.pop();
            }
        }
    }

    private SlumbotHand replay(List<Card> hole, State s) {
        return new SlumbotHand(handNo, button ? 1 : 0, hole, s.action(), s.board(), smallBlind, bigBlind, stack);
    }

    private State deal(SlumbotHand hand, List<Card> hole, State now) throws IOException {
        int need = hand.boardNeeded();
        List<Card> used = new ArrayList<>(hole);
        used.addAll(now.board());
        List<Card> board = new ArrayList<>(now.board());
        board.addAll(askCards(STREETS[need - 2], need - board.size(), used));
        return new State(now.action(), List.copyOf(board));
    }

    /** Prints what the bot would do and how often, and returns its pick. */
    private Decision advise(BlueprintStrategy bot, SlumbotHand hand) {
        TableObserver observer = new TableObserver();
        hand.messages().forEach(observer::accept);
        SlumbotHand.Request q = hand.request();
        Observation seen = observer.observe(q.canCheck(), q.toCall(), q.canBet(), q.canRaise(), q.minRaiseTo(),
                q.maxRaiseTo());
        out.printf("%nPot %s, %s to call.%s%n", text(seen.pot()), text(seen.toCall()),
                seen.board().size() >= 4 ? " Thinking..." : "");
        out.flush();
        List<BlueprintStrategy.Option> options = bot.options(seen, random);
        if (options.isEmpty()) {
            Decision decision = rounded(bot.decide(seen, random), q);
            out.println(">>> " + words(decision, q));
            out.println("    (The trained strategy cannot follow this hand; this is the simpler bot's answer.)");
            return decision;
        }
        double x = random.nextDouble();
        Decision pick = options.get(0).decision();
        for (BlueprintStrategy.Option option : options) {
            if (x < option.chance()) {
                pick = option.decision();
                break;
            }
            x -= option.chance();
        }
        pick = rounded(pick, q);
        out.println(">>> " + words(pick, q));
        StringBuilder mix = new StringBuilder();
        for (BlueprintStrategy.Option option : options) {
            if (option.chance() >= 0.005) {
                mix.append(mix.isEmpty() ? "    Full mix: " : ", ").append(words(rounded(option.decision(), q), q)
                        .toLowerCase(Locale.ROOT)).append(String.format(Locale.ROOT, " %.0f%%", 100 * option.chance()));
            }
        }
        out.println(mix);
        return pick;
    }

    /** A bet in whole chips where the blinds are whole chips. */
    private Decision rounded(Decision d, SlumbotHand.Request q) {
        if (d.type() != ActionType.BET && d.type() != ActionType.RAISE || d.amount() == q.maxRaiseTo()
                || smallBlind % UNIT != 0 || bigBlind % UNIT != 0) {
            return d;
        }
        long to = (d.amount() + UNIT / 2) / UNIT * UNIT;
        return new Decision(d.type(), Math.max(q.minRaiseTo(), Math.min(q.maxRaiseTo(), to)));
    }

    private String words(Decision d, SlumbotHand.Request q) {
        return switch (d.type()) {
            case CALL -> "CALL " + text(q.toCall());
            case BET, RAISE -> d.amount() == q.maxRaiseTo() ? "ALL-IN (to " + text(d.amount()) + ")"
                    : (d.type() == ActionType.BET ? "BET " : "RAISE to ") + text(d.amount());
            default -> d.type().name();
        };
    }

    private String askAction(String prompt, SlumbotHand.Request q, Decision advice) throws IOException {
        while (true) {
            String answer = ask(prompt);
            if (answer.isEmpty() && advice != null) {
                return SlumbotHand.incr(advice);
            }
            try {
                return action(answer, q);
            } catch (IllegalArgumentException e) {
                out.println("  " + e.getMessage());
            }
        }
    }

    private String action(String answer, SlumbotHand.Request q) {
        boolean mayRaise = q.canBet() || q.canRaise();
        switch (answer) {
            case "k", "x", "check" -> {
                if (!q.canCheck()) {
                    throw new IllegalArgumentException("There is a bet of " + text(q.toCall()) + " to call.");
                }
                return "k";
            }
            case "c", "call" -> {
                return q.canCheck() ? "k" : "c";
            }
            case "f", "fold" -> {
                return "f";
            }
            case "a", "allin", "all-in", "all in" -> {
                return mayRaise ? "b" + q.maxRaiseTo() : "c";
            }
            default -> {
                String number = answer.replaceFirst("^(raise|bet|r|b)\\s*(to\\s*)?", "");
                if (!number.matches("[0-9]*\\.?[0-9]+")) {
                    throw new IllegalArgumentException(
                            "I don't understand \"" + answer + "\". Type help for what to enter.");
                }
                long to = chips(number);
                if (!mayRaise) {
                    throw new IllegalArgumentException("Nobody can raise here: call or fold.");
                }
                if (to < q.minRaiseTo()) {
                    throw new IllegalArgumentException("The smallest is " + text(q.minRaiseTo())
                            + ". Enter the total bet on this street.");
                }
                return "b" + Math.min(to, q.maxRaiseTo()); // more than the smaller stack is all-in
            }
        }
    }

    private boolean askButton(boolean usual) throws IOException {
        while (true) {
            String answer = ask("Are you the dealer button (small blind)? y/n [Enter = " + (usual ? "y" : "n") + "]");
            switch (answer) {
                case "" -> {
                    return usual;
                }
                case "y", "yes" -> {
                    return true;
                }
                case "n", "no" -> {
                    return false;
                }
                default -> out.println("  Please type y or n.");
            }
        }
    }

    private long askStack() throws IOException {
        while (true) {
            String answer = ask("The smaller of the two stacks, before the blinds [Enter = " + text(stack) + "]");
            try {
                long chips = answer.isEmpty() ? stack : chips(answer);
                if (chips <= bigBlind) {
                    throw new IllegalArgumentException("It must be more than the big blind.");
                }
                return chips;
            } catch (IllegalArgumentException e) {
                out.println("  " + e.getMessage());
            }
        }
    }

    private List<Card> askCards(String prompt, int count, List<Card> used) throws IOException {
        while (true) {
            String answer = ask(prompt).replace("10", "t").replaceAll("[\\s,]+", "");
            StringBuilder cards = new StringBuilder(answer);
            for (int i = 0; i < cards.length(); i += 2) {
                cards.setCharAt(i, Character.toUpperCase(cards.charAt(i)));
            }
            try {
                List<Card> read = Card.parseAll(cards.toString());
                if (read.size() != count) {
                    throw new IllegalArgumentException("That needs " + count + (count == 1 ? " card." : " cards."));
                }
                HashSet<Card> all = new HashSet<>(used);
                for (Card card : read) {
                    if (!all.add(card)) {
                        throw new IllegalArgumentException(card + " is already out.");
                    }
                }
                return read;
            } catch (IllegalArgumentException e) {
                out.println("  " + e.getMessage());
            }
        }
    }

    /** One answer, trimmed and in lower case. Throws {@link Command} for a command or the end of the input. */
    private String ask(String prompt) throws IOException {
        while (true) {
            out.print(prompt + ": ");
            out.flush();
            String line = in.readLine();
            String word = line == null ? "quit" : line.trim().toLowerCase(Locale.ROOT);
            switch (word) {
                case "undo", "u" -> throw new Command("undo");
                case "new" -> throw new Command("new");
                case "quit", "q", "exit" -> throw new Command("quit");
                case "help", "?" -> out.println(HELP);
                default -> {
                    return word;
                }
            }
        }
    }

    private static long chips(String number) {
        try {
            return new BigDecimal(number.trim()).multiply(BigDecimal.valueOf(UNIT)).setScale(0, RoundingMode.HALF_UP)
                    .longValueExact();
        } catch (ArithmeticException | NumberFormatException e) {
            throw new IllegalArgumentException("I don't understand \"" + number + "\". Type help for what to enter.");
        }
    }

    private static String text(long chips) {
        BigDecimal value = BigDecimal.valueOf(chips, 2).stripTrailingZeros();
        return (value.scale() < 0 ? value.setScale(0) : value).toPlainString();
    }
}
