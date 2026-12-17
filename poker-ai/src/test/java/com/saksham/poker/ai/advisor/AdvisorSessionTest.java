package com.saksham.poker.ai.advisor;

import static org.assertj.core.api.Assertions.assertThat;

import com.saksham.poker.ai.Strategies;
import com.saksham.poker.ai.blueprint.BlueprintStrategy;
import com.saksham.poker.ai.blueprint.BlueprintTable;
import com.saksham.poker.ai.blueprint.CategoryBuckets;
import com.saksham.poker.ai.blueprint.Parallel;
import java.io.BufferedReader;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.PrintStream;
import java.io.StringReader;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.charset.StandardCharsets;
import java.util.List;
import java.util.Random;
import org.junit.jupiter.api.Test;

/** Hands typed into the advisor, with an empty blueprint, which checks or calls until a search takes over. */
class AdvisorSessionTest {

    private static AdvisorSession.Bot bot(int depth) {
        ByteBuffer empty = ByteBuffer.allocate(16).order(ByteOrder.LITTLE_ENDIAN);
        empty.put("HOLDEMBP".getBytes(StandardCharsets.US_ASCII)).putLong(0).flip();
        return new AdvisorSession.Bot((BlueprintStrategy) Strategies.expert(new CategoryBuckets(),
                BlueprintTable.read(empty), 20, 0, true, false, Parallel.SEQUENTIAL), depth);
    }

    private static String play(String... lines) throws IOException {
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        new AdvisorSession(new BufferedReader(new StringReader(String.join("\n", lines) + "\n")),
                new PrintStream(bytes, true, StandardCharsets.UTF_8), depth -> bot(100), new Random(1)).run();
        return bytes.toString(StandardCharsets.UTF_8);
    }

    private static int count(String text, String part) {
        return text.split(java.util.regex.Pattern.quote(part), -1).length - 1;
    }

    @Test
    void a_hand_is_followed_from_the_button_to_the_river() throws IOException {
        String out = play("5/10", "y", "1000", "ah 10d", "", "k", "As 7c 2d", "20", "", "9h", "k", "", "3s", "50",
                "c", "", "", "n", "", "Kc Kd", "quit");
        assertThat(out).contains("Pot 15, 5 to call.").contains(">>> CALL 5").contains("Pot 40, 20 to call.")
                .contains("Pot 60, 0 to call.").contains("Pot 110, 50 to call.")
                .contains("No more decisions in this hand.").contains("--- Hand 2 ---").contains("Blinds [Enter = 5/10]")
                .contains("Pot 15, 5 to call").endsWith("Bye.\n");
    }

    @Test
    void the_big_blind_acts_second_before_the_flop_and_first_after_it() throws IOException {
        String out = play("50/100", "n", "", "KsKd", "300", "c", "Qs 7c 2d");
        assertThat(out.indexOf("Opponent did")).isLessThan(out.indexOf(">>>"));
        assertThat(out).contains("Pot 400, 200 to call.").contains("Pot 600, 0 to call.");
    }

    @Test
    void an_all_in_larger_than_the_smaller_stack_can_only_be_called_or_folded() throws IOException {
        String out = play("50/100", "n", "4000", "KsKd", "9000", "500", "c");
        assertThat(out).contains("3900 to call").contains("Nobody can raise here").contains("No more decisions")
                .contains("trained at 100");
    }

    @Test
    void mistakes_are_explained_and_asked_again() throws IOException {
        String out = play("50", "50/100", "y", "", "Ah Ah", "Ah Zd", "Ah", "Ah Kd", "k", "150", "banana", "300", "c",
                "Ah 2c 3c");
        assertThat(out).contains("Ah is already out").contains("Unknown rank 'Z'").contains("That needs 2 cards")
                .contains("There is a bet of 50 to call").contains("The smallest is 200")
                .contains("I don't understand \"banana\"");
        assertThat(count(out, "Ah is already out")).isEqualTo(2);
    }

    @Test
    void undo_takes_back_one_entry_and_new_abandons_the_hand() throws IOException {
        String out = play("0.5/1", "y", "", "AhKd", "3", "undo", "c", "k", "new", "25/50", "n", "", "AhKd", "c");
        assertThat(count(out, "Pot 1.5, 0.5 to call.")).isEqualTo(2);
        assertThat(out).contains("Flop (3 cards)").contains("--- Hand 2 ---")
                .contains("before the blinds [Enter = 100]").contains("Pot 100, 0 to call.");
    }

    @Test
    void the_strategy_trained_nearest_the_stacks_is_used() {
        List<AdvisorSession.Bot> bots = List.of(bot(100), bot(200));
        assertThat(AdvisorMain.nearest(bots, 130).trainedDepth()).isEqualTo(100);
        assertThat(AdvisorMain.nearest(bots, 150).trainedDepth()).isEqualTo(200);
    }
}
