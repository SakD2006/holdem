package com.saksham.poker.ai.arena;

import com.fasterxml.jackson.databind.JsonNode;
import java.io.IOException;

/**
 * The three calls of Slumbot's web API (https://slumbot.com/slumbot/api). Each answer is the JSON
 * Slumbot sent: {@code action}, {@code client_pos}, {@code hole_cards}, {@code board} and {@code token}
 * during a hand, plus {@code winnings} (and {@code bot_hole_cards} after a showdown) at its end, or
 * {@code error_msg}. {@link SlumbotMain} talks to the real server; tests use a scripted one.
 */
public interface SlumbotApi {

    /** Starts a hand. The token may be null on the very first call. */
    JsonNode newHand(String token) throws IOException;

    /** Sends one action in Slumbot's notation: {@code k}, {@code c}, {@code f} or {@code bN}. */
    JsonNode act(String token, String incr) throws IOException;

    /** Logs in to a registered account and returns the answer holding its token. */
    JsonNode login(String username, String password) throws IOException;
}
