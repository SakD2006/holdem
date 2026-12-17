//! Exact all-in equity of one hand against another, by dealing every possible rest of the board.
//!
//! Used to take the luck of the cards out of a match log (`trainer equity`, then
//! `py/slumbot_aivat.py`): the value of a hand checked down from any point is its equity times the
//! pot, and the change of that value when a card falls is luck, not play.

use std::thread;

use super::eval::{score, Card};

/// The share of the pot `ours` wins against `theirs` (ties count half), averaged over every way
/// to complete `board` (0 to 5 cards) from the 52 - 4 - |board| unseen cards.
pub fn equity(ours: [Card; 2], theirs: [Card; 2], board: &[Card]) -> f64 {
    assert!(board.len() <= 5, "a board has at most five cards");
    let mut used = 0u64;
    for &c in ours.iter().chain(theirs.iter()).chain(board.iter()) {
        assert!(used & (1 << c) == 0, "card {c} dealt twice");
        used |= 1 << c;
    }
    let deck: Vec<Card> = (0..52u8).filter(|c| used & (1 << c) == 0).collect();
    let missing = 5 - board.len();
    let mut a = [0u8; 7];
    let mut b = [0u8; 7];
    a[..2].copy_from_slice(&ours);
    b[..2].copy_from_slice(&theirs);
    a[2..2 + board.len()].copy_from_slice(board);
    b[2..2 + board.len()].copy_from_slice(board);
    let (mut won, mut boards) = (0.0f64, 0u64);
    let mut pick = [0usize; 5];
    walk(&deck, missing, 0, 0, &mut pick, &mut |chosen| {
        for (i, &d) in chosen.iter().enumerate() {
            a[2 + board.len() + i] = deck[d];
            b[2 + board.len() + i] = deck[d];
        }
        let (x, y) = (score(&a), score(&b));
        won += if x > y { 1.0 } else if x == y { 0.5 } else { 0.0 };
        boards += 1;
    });
    won / boards as f64
}

fn walk(deck: &[Card], left: usize, start: usize, depth: usize, pick: &mut [usize; 5], visit: &mut impl FnMut(&[usize])) {
    if left == 0 {
        visit(&pick[..depth]);
        return;
    }
    for i in start..=deck.len() - left {
        pick[depth] = i;
        walk(deck, left - 1, i + 1, depth + 1, pick, visit);
    }
}

/// For each hand, the equity before the flop and after each board card that was dealt: one value
/// for no board, then one per board length 3, 4 and 5 present in `board`.
pub fn by_street(ours: [Card; 2], theirs: [Card; 2], board: &[Card]) -> Vec<f64> {
    let mut out = vec![equity(ours, theirs, &[])];
    for len in [3, 4, 5] {
        if board.len() >= len {
            out.push(equity(ours, theirs, &board[..len]));
        }
    }
    out
}

/// [`by_street`] for many hands on `threads` threads, in the order given.
pub fn by_street_all(hands: &[([Card; 2], [Card; 2], Vec<Card>)], threads: usize) -> Vec<Vec<f64>> {
    let threads = threads.max(1);
    let chunk = hands.len().div_ceil(threads).max(1);
    thread::scope(|scope| {
        let workers: Vec<_> = hands
            .chunks(chunk)
            .map(|part| scope.spawn(move || part.iter().map(|(o, t, b)| by_street(*o, *t, b)).collect::<Vec<_>>()))
            .collect();
        workers.into_iter().flat_map(|w| w.join().unwrap()).collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::holdem::eval::parse;

    fn two(text: &str) -> [Card; 2] {
        let c = parse(text);
        [c[0], c[1]]
    }

    #[test]
    fn aces_against_kings_before_the_flop() {
        // Aces win about 81 to 83% against kings, depending on the suits: least when the kings
        // share no suit with them (both of the kings' flushes are live), most when both suits match.
        let apart = equity(two("As Ah"), two("Kd Kc"), &[]);
        let matched = equity(two("As Ah"), two("Ks Kh"), &[]);
        assert!((0.81..0.815).contains(&apart), "{apart}");
        assert!((0.82..0.83).contains(&matched), "{matched}");
    }

    #[test]
    fn the_river_decides() {
        let board = parse("2c 7d 9h Js 3c");
        assert_eq!(equity(two("As Ah"), two("Kd Kc"), &board), 1.0);
        assert_eq!(equity(two("Kd Kc"), two("As Ah"), &board), 0.0);
        assert_eq!(equity(two("4d 5d"), two("4h 5h"), &board), 0.5);
    }

    #[test]
    fn equity_is_the_average_of_the_next_card() {
        // A martingale: what makes the equity-based luck correction have expectation zero.
        let (o, t) = (two("Ah Kh"), two("Qs Qd"));
        let flop = parse("Qh 7h 2c");
        let at_flop = equity(o, t, &flop);
        let mut used = flop.clone();
        used.extend_from_slice(&o);
        used.extend_from_slice(&t);
        let next: Vec<f64> = (0..52u8)
            .filter(|c| !used.contains(c))
            .map(|c| {
                let mut b = flop.clone();
                b.push(c);
                equity(o, t, &b)
            })
            .collect();
        let mean = next.iter().sum::<f64>() / next.len() as f64;
        assert!((mean - at_flop).abs() < 1e-12, "{mean} {at_flop}");
        assert!((equity(o, t, &[]) + equity(t, o, &[]) - 1.0).abs() < 1e-12);
    }
}
