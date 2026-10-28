package com.saksham.poker.ai.arena;

import com.saksham.poker.ai.BotStrategy;
import com.saksham.poker.ai.Decision;
import com.saksham.poker.ai.Observation;
import com.saksham.poker.common.action.ActionType;
import java.util.Random;

/**
 * A test opponent that attacks the bet sizes a bot knows: it plays as {@code inner} does, but every
 * bet or raise it makes is 0.7 or 1.4 times the share of the pot {@code inner} chose (at random),
 * so its sizes fall between, below and above the ones the Expert bot's tree has.
 */
public final class SizeAttacker extends BotStrategy {

    private final BotStrategy inner;

    public SizeAttacker(BotStrategy inner) {
        this.inner = inner;
    }

    @Override
    public String name() {
        return "sizer";
    }

    @Override
    protected Decision choose(Observation seen, Random random) {
        Decision d = inner.decide(seen, random);
        if (d.type() != ActionType.BET && d.type() != ActionType.RAISE) {
            return d;
        }
        double pot = seen.pot() + seen.toCall();
        double share = (d.amount() - seen.highestBet()) / pot;
        double changed = share * (random.nextBoolean() ? 0.7 : 1.4);
        long to = seen.highestBet() + Math.round(changed * pot);
        if (to >= seen.maxRaiseTo()) {
            return new Decision(ActionType.ALL_IN, 0);
        }
        to = Math.max(to, seen.minRaiseTo());
        return d.type() == ActionType.BET ? Decision.bet(to) : Decision.raise(to);
    }
}
