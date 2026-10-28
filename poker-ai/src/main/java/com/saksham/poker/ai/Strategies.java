package com.saksham.poker.ai;

import com.saksham.poker.ai.blueprint.AdaptiveBlueprintStrategy;
import com.saksham.poker.ai.blueprint.BlueprintStrategy;
import com.saksham.poker.ai.blueprint.BlueprintTable;
import com.saksham.poker.ai.blueprint.Parallel;
import com.saksham.poker.ai.blueprint.CardBuckets;
import com.saksham.poker.common.protocol.dto.BotLevel;

/** The strategy that goes with each level a host can choose. */
public final class Strategies {

    /** Enough deals for a winning chance steady to a couple of percent, in a few milliseconds. */
    static final int MEDIUM_DEALS = 600;
    static final int HARD_DEALS = 800;

    private Strategies() {
    }

    /**
     * The strategy for a level.
     *
     * @throws IllegalArgumentException for {@link BotLevel#EXPERT}, which needs trained files: see
     *     {@link #expert}
     */
    public static BotStrategy forLevel(BotLevel level) {
        return switch (level) {
            case EASY -> new RuleBasedStrategy(RuleBasedStrategy.Style.EASY);
            case MEDIUM -> new MonteCarloStrategy(MEDIUM_DEALS);
            case HARD -> new AdaptiveStrategy(HARD_DEALS);
            case EXPERT -> throw new IllegalArgumentException("The Expert level plays a trained blueprint; use expert().");
        };
    }

    /**
     * The Expert level: a trained blueprint, heads-up, with the river re-solved and its play bent,
     * within bounds, toward what each opponent's habits give away; the Hard level's play when more
     * than two players are dealt in. Stateless, so one can serve every Expert bot (what it knows of
     * an opponent lives in each bot's own {@link TableObserver}).
     *
     * @param resolveIterations iterations of river re-solving, or 0 to play the river buckets
     */
    public static BotStrategy expert(CardBuckets buckets, BlueprintTable blueprint, int resolveIterations) {
        return expert(buckets, blueprint, resolveIterations, true);
    }

    /**
     * The Expert level, with or without its adaptation layer. Without it the bot plays the
     * blueprint (river re-solved) whoever it faces: harder to exploit, which matters against
     * strong players, who punish its deviations.
     *
     * @param adapt whether to bend the blueprint toward each opponent's habits
     */
    public static BotStrategy expert(CardBuckets buckets, BlueprintTable blueprint, int resolveIterations,
            boolean adapt) {
        return expert(buckets, blueprint, resolveIterations, 0, adapt, Parallel.SEQUENTIAL);
    }

    /**
     * The Expert level, with turn search if {@code turnIterations} is above 0: the turn and river
     * re-solved for every hand when the turn card comes ({@code TurnSolver}), its river cards run
     * on {@code parallel}.
     */
    public static BotStrategy expert(CardBuckets buckets, BlueprintTable blueprint, int resolveIterations,
            int turnIterations, boolean adapt, Parallel parallel) {
        return expert(buckets, blueprint, resolveIterations, turnIterations, false, adapt, parallel);
    }

    /** As above; with {@code safeTurn}, the turn is re-solved safely (Maxmargin). */
    public static BotStrategy expert(CardBuckets buckets, BlueprintTable blueprint, int resolveIterations,
            int turnIterations, boolean safeTurn, boolean adapt, Parallel parallel) {
        AdaptiveStrategy fallback = new AdaptiveStrategy(HARD_DEALS);
        return adapt
                ? new AdaptiveBlueprintStrategy(buckets, blueprint, fallback, resolveIterations, turnIterations, safeTurn,
                        parallel)
                : new BlueprintStrategy(buckets, blueprint, fallback, resolveIterations, turnIterations, safeTurn,
                        parallel);
    }
}
