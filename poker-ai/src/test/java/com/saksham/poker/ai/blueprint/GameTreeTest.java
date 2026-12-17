package com.saksham.poker.ai.blueprint;

import static org.assertj.core.api.Assertions.assertThat;
import static org.assertj.core.api.Assertions.assertThatThrownBy;

import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.charset.StandardCharsets;
import org.junit.jupiter.api.Test;

/** The two game trees, and blueprint files that say which one they are for. */
class GameTreeTest {

    @Test
    void the_deep_tree_opens_to_four_sizes_and_three_bets_to_two_at_200_big_blinds() {
        AbstractHand root = AbstractHand.start(GameTree.DEEP);
        assertThat(root.tree()).isEqualTo(GameTree.DEEP);
        assertThat(root.legalActions()).containsExactly(AbstractHand.FOLD, AbstractHand.CALL, AbstractHand.RAISE,
                AbstractHand.RAISE + 1, AbstractHand.RAISE + 2, AbstractHand.RAISE + 3, AbstractHand.ALL_IN);
        assertThat(root.raiseTo(AbstractHand.RAISE)).isEqualTo(200);
        assertThat(root.raiseTo(AbstractHand.RAISE + 1)).isEqualTo(250);
        assertThat(root.raiseTo(AbstractHand.RAISE + 2)).isEqualTo(300);
        assertThat(root.raiseTo(AbstractHand.RAISE + 3)).isEqualTo(400);
        assertThat(root.raiseTo(AbstractHand.ALL_IN)).isEqualTo(20_000);
        AbstractHand facing = root.apply(AbstractHand.RAISE + 2);
        assertThat(facing.raiseTo(AbstractHand.RAISE)).isEqualTo(900);
        assertThat(facing.raiseTo(AbstractHand.RAISE + 1)).isEqualTo(1_200);
        // The same betting on the two trees is a different information set.
        assertThat(root.key(5)).isNotEqualTo(AbstractHand.start().key(5));
        assertThat(AbstractHand.start().tree()).isEqualTo(GameTree.SHALLOW);
    }

    @Test
    void an_extra_size_never_collides_with_a_raise_of_the_deep_tree() {
        AbstractHand flop = AbstractHand.start(GameTree.DEEP).apply(AbstractHand.CALL).apply(AbstractHand.CALL);
        AbstractHand extended = flop.withExtra(flop, 150);
        assertThat(extended.legalActions()).containsExactly(AbstractHand.CALL, AbstractHand.RAISE, AbstractHand.EXTRA,
                AbstractHand.RAISE + 1, AbstractHand.RAISE + 2, AbstractHand.ALL_IN);
        assertThat(AbstractHand.EXTRA).isGreaterThan(AbstractHand.RAISE + 3);
        assertThat(extended.apply(AbstractHand.EXTRA).streetBet(1)).isEqualTo(150);
    }

    private static ByteBuffer file(String magic, int tree, int width, long key, float... sums) {
        ByteBuffer b = ByteBuffer.allocate(64).order(ByteOrder.LITTLE_ENDIAN);
        b.put(magic.getBytes(StandardCharsets.US_ASCII));
        if (magic.equals("HOLDEMB2")) {
            b.putInt(tree).putInt(width);
        }
        b.putLong(1).putLong(key);
        for (float x : sums) {
            b.putFloat(x);
        }
        return b.flip();
    }

    @Test
    void a_blueprint_file_names_its_tree_and_width() {
        BlueprintTable deep = BlueprintTable.read(file("HOLDEMB2", 1, 7, 42, 1, 0, 0, 0, 0, 0, 3));
        assertThat(deep.tree()).isEqualTo(GameTree.DEEP);
        assertThat(deep.probabilities(42, 7)).containsExactly(0.25, 0, 0, 0, 0, 0, 0.75);
        BlueprintTable old = BlueprintTable.read(file("HOLDEMBP", 0, 6, 42, 1, 1, 0, 0, 0, 2));
        assertThat(old.tree()).isEqualTo(GameTree.SHALLOW);
        assertThat(old.probabilities(42, 6)).containsExactly(0.25, 0.25, 0, 0, 0, 0.5);
        assertThatThrownBy(() -> BlueprintTable.read(file("HOLDEMB2", 9, 7, 42, 1, 1, 1, 1, 1, 1, 1)))
                .isInstanceOf(IllegalArgumentException.class);
    }
}
