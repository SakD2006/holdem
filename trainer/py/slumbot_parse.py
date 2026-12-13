"""Reads a Slumbot match log (one JSON line per hand, from SlumbotMain) into plain hand records.

Slumbot's action string: k check, c call, f fold, bN a bet or raise to a street total of N chips,
"/" ends a betting round. Blinds 50 and 100, stacks 20,000 (200 big blinds). client_pos 0 means
our agent is the big blind, 1 the button (small blind), who acts first before the flop and last
after it.
"""
import json
import re

SMALL_BLIND, BIG_BLIND, STACK = 50, 100, 20_000
TOKEN = re.compile(r"b\d+|[kcf/]")

# The deep tree (trainer/src/holdem/game.rs, DEEP): raise sizes as fractions of pot + to-call,
# by how many raises the round has seen; any number of raises may also go all-in.
PREFLOP_SIZES = [[0.5, 0.75, 1.0, 1.5], [1.0, 1.5], [1.0]]
POSTFLOP_SIZES = [[0.5, 1.0, 2.0], [1.0], [1.0]]


def on_tree(street, raises, fraction, all_in):
    if all_in:
        return True
    sizes = (PREFLOP_SIZES if street == 0 else POSTFLOP_SIZES)
    if raises >= len(sizes):
        return False
    return any(abs(fraction - s) <= 0.05 * s + 0.02 for s in sizes[raises])


def parse_hand(line):
    """One log line -> dict with seat, cards, board, result and the list of actions."""
    h = json.loads(line)
    last = h["answers"][-1]
    us_bb = last["client_pos"] == 0
    # Players by position: 0 = button (small blind), 1 = big blind.
    us = 1 if us_bb else 0
    committed = [SMALL_BLIND, BIG_BLIND]  # chips in the pot, all rounds
    street_bet = [SMALL_BLIND, BIG_BLIND]
    street, raises, actor = 0, 0, 0
    actions = []
    chance_pots = []  # chips each player had in when a new round's cards came (equal then)
    for tok in TOKEN.findall(last["action"]):
        if tok == "/":
            chance_pots.append(committed[0])
            street += 1
            street_bet = [0, 0]
            raises, actor = 0, 1
            continue
        other = 1 - actor
        pot = committed[0] + committed[1]
        to_call = street_bet[other] - street_bet[actor]
        a = {"street": street, "who": "us" if actor == us else "slumbot", "kind": tok[0],
             "pot": pot, "to_call": to_call, "raises": raises}
        if tok == "c":
            committed[actor] += to_call
            street_bet[actor] = street_bet[other]
        elif tok[0] == "b":
            to = int(tok[1:])
            add = to - street_bet[actor]
            increase = to - street_bet[other]
            a["to"] = to
            a["add"] = add
            a["fraction"] = increase / (pot + to_call)
            a["all_in"] = committed[actor] + add >= STACK
            a["on_tree"] = on_tree(street, raises, a["fraction"], a["all_in"])
            committed[actor] += add
            street_bet[actor] = to
            raises += 1
        actions.append(a)
        actor = other
    # An all-in call leaves the remaining rounds without actions; their cards still came.
    board = last["board"]
    while len(chance_pots) < {0: 0, 3: 1, 4: 2, 5: 3}[len(board)]:
        chance_pots.append(committed[0])
    return {
        "hand": h["hand"],
        "seat": "big blind" if us_bb else "button",
        "ours": last["hole_cards"],
        "theirs": last["bot_hole_cards"],
        "board": board,
        "winnings": h["winnings"],
        "baseline": last.get("baseline_winnings"),
        "actions": actions,
        "chance_pots": chance_pots,
        "street_reached": street,
        "folder": next((a["who"] for a in actions if a["kind"] == "f"), None),
        "committed": committed,
    }


def read(path):
    with open(path) as f:
        return [parse_hand(line) for line in f if line.strip()]
