//! AI-vs-AI games around the Deep Seals mechanics: locks, walls, wards,
//! movers and a revealed hand (docs/BALANCE.md, #302).

use crate::ai::{Ai, Difficulty};
use crate::card::CardId;
use crate::fixtures::*;
use crate::game::{Config, Game};

/// Play one game with listed actions only; returns the winner's seat.
fn play(decks: [Vec<CardId>; 2], seed: u64, levels: [Difficulty; 2]) -> usize {
    let mut g = Game::new(decks, seed, Config::default()).unwrap();
    let mut ais = [0, 1].map(|i| Ai::new(seed * 2 + i as u64, levels[i]));
    for _ in 0..50_000 {
        if let Some(w) = g.winner() {
            return w;
        }
        let p = g.prompt().unwrap().player;
        let a = ais[p].choose_action(&g, p);
        assert!(
            g.legal_actions().contains(&a),
            "seed {seed}: unlisted {a:?}"
        );
        g.apply(a).unwrap();
        if let Err(e) = g.check_invariants() {
            panic!("seed {seed}: after {a:?} on turn {}: {e}", g.turn());
        }
    }
    panic!("seed {seed}: the game never ended");
}

/// Blocker, wall, ward and both movers: 50 seeded games end cleanly.
#[test]
fn games_with_locks_walls_and_movers_end_cleanly() {
    use Difficulty::{Hard, Normal};
    for seed in 0..50 {
        let other = [seals_deck(), power_deck()][seed as usize % 2].clone();
        let levels = [if seed % 5 == 0 { Hard } else { Normal }, Normal];
        play([seals_deck(), other], seed, levels);
    }
}

/// The deck that has to get past the wall: a line whose big attack the wall
/// prevents (Root Slam, 30) and whose small one it lets through.
fn attacker_deck() -> Vec<CardId> {
    [
        (MOSSLING, 4),
        (EMBERKIT, 4),
        (MOSSBACK, 4),
        (MOSSGIANT, 2),
        (FIELD_NOTES, 4),
        (GRASS_E, 28),
        (FIRE_E, 14),
    ]
    .iter()
    .flat_map(|&(id, n)| std::iter::repeat_n(id, n))
    .collect()
}

fn wall_deck() -> Vec<CardId> {
    [
        (BULWARK, 4),
        (PEBBLET, 4),
        (FIELD_NOTES, 4),
        (FIGHTING_E, 48),
    ]
    .iter()
    .flat_map(|&(id, n)| std::iter::repeat_n(id, n))
    .collect()
}

/// The measurement behind docs/BALANCE.md: how often Normal beats Normal's
/// threshold wall. `cargo test -p sixfold-engine --release wall_win_rate --
/// --ignored --nocapture`
#[test]
#[ignore = "a measurement, not a check"]
fn wall_win_rate() {
    const GAMES: u64 = 2000;
    let wins = (0..GAMES)
        .filter(|&seed| {
            let seat = seed as usize % 2;
            let mut decks = [wall_deck(), wall_deck()];
            decks[seat] = attacker_deck();
            play(decks, seed, [Difficulty::Normal; 2]) == seat
        })
        .count();
    eprintln!(
        "attacker vs threshold wall: {wins}/{GAMES} = {:.1}%",
        100.0 * wins as f64 / GAMES as f64
    );
}
