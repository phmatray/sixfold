//! What one player is allowed to see (hidden information).

use crate::action::Prompt;
use crate::card::{CardId, Color};
use crate::condition::{ActiveEffects, Condition};
use crate::game::Game;
use crate::player::{InPlay, Player};

/// A read-only snapshot for one player: their own hand, and only counts for
/// everything face down (decks, prizes, the opponent's hand).
#[derive(Debug, Clone)]
pub struct View<'a> {
    pub me: usize,
    pub hand: &'a [CardId],
    /// Indexed by player number.
    pub sides: [Side<'a>; 2],
    pub turn: u32,
    pub turn_player: usize,
    /// The turn player already used this turn's energy attachment.
    pub energy_attached: bool,
    /// The turn player already retreated this turn (R-RETREAT-05).
    pub retreated: bool,
    /// The pending decision, only when it is this player's (a deck-search
    /// prompt lists deck cards).
    pub prompt: Option<&'a Prompt>,
    /// Whose decision the game is waiting for.
    pub waiting_on: Option<usize>,
    pub winner: Option<usize>,
    pub sudden_death: bool,
}

#[derive(Debug, Clone)]
pub struct Side<'a> {
    pub hand_count: usize,
    /// This hand, when the viewer may see it (R-EFFECT-09).
    pub revealed_hand: Option<&'a [CardId]>,
    pub deck_count: usize,
    /// One entry per prize position: still face down?
    pub prizes: Vec<bool>,
    pub discard: &'a [CardId],
    pub active: Option<&'a InPlay>,
    pub bench: &'a [InPlay],
    pub condition: Condition,
    pub effects: ActiveEffects,
    pub gear_locked: bool,
    /// The Active's retreat cost now, reducers included (R-RETREAT-02).
    pub retreat_cost: u8,
}

impl<'a> Side<'a> {
    fn of(pl: &'a Player) -> Self {
        Side {
            hand_count: pl.hand.len(),
            revealed_hand: None,
            deck_count: pl.deck.len(),
            prizes: pl.prizes.iter().map(Option::is_some).collect(),
            discard: &pl.discard,
            active: pl.active.as_ref(),
            bench: &pl.bench,
            condition: pl.condition,
            effects: pl.effects,
            gear_locked: pl.gear_locked,
            retreat_cost: 0,
        }
    }

    /// R-ENERGY-09: the weakness `c`, one of this side's creatures, has on top
    /// of its printed or changed one (only the Active's can be changed).
    pub fn extra_weakness(&self, c: &InPlay) -> Option<Color> {
        let changed = self
            .effects
            .weakness
            .filter(|_| self.active.is_some_and(|a| a.uid == c.uid));
        let own = changed.or(c.creature().weakness);
        (own != Some(Color::Fighting) && c.weak_to(own, Color::Fighting)).then_some(Color::Fighting)
    }
}

impl Game {
    pub fn view(&self, me: usize) -> View<'_> {
        View {
            me,
            hand: &self.players[me].hand,
            sides: [0, 1].map(|p| Side {
                retreat_cost: self.retreat_cost(p),
                revealed_hand: (p != me && self.players[p].hand_revealed)
                    .then_some(&self.players[p].hand[..]),
                ..Side::of(&self.players[p])
            }),
            turn: self.turn,
            turn_player: self.turn_player,
            energy_attached: self.energy_attached,
            retreated: self.retreated,
            prompt: self.prompt.as_ref().filter(|pr| pr.player == me),
            waiting_on: self.prompt.as_ref().map(|pr| pr.player),
            winner: self.winner,
            sudden_death: self.sudden_death,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::card::Color;
    use crate::testkit::*;

    /// R-ENERGY-09: a Stone-weak energy adds Stone while it stays attached.
    #[test]
    fn view_shows_the_extra_weakness_while_the_energy_is_held() {
        let mut g = main_phase(0);
        let extra = |g: &crate::game::Game, slot: usize| {
            let side = &g.view(1).sides[0];
            let c = [side.active.unwrap(), &side.bench[0]][slot];
            side.extra_weakness(c)
        };
        g.players[0].bench = vec![creature(crate::fixtures::MOSSBACK, &[])];
        g.players[0].bench[0].uid = 99;
        assert_eq!((extra(&g, 0), extra(&g, 1)), (None, None));
        for c in [
            g.players[0].active.as_mut().unwrap(),
            &mut g.players[0].bench[0],
        ] {
            c.energy.push(crate::fixtures::DEEP_E);
        }
        assert_eq!(
            (extra(&g, 0), extra(&g, 1)),
            (Some(Color::Fighting), Some(Color::Fighting))
        );
        // Changed to Stone already: nothing extra, and only for the Active.
        g.players[0].effects.weakness = Some(Color::Fighting);
        assert_eq!((extra(&g, 0), extra(&g, 1)), (None, Some(Color::Fighting)));
        g.players[0].bench[0].energy.clear();
        assert_eq!(extra(&g, 1), None);
    }

    #[test]
    fn view_hides_opponent_hand_and_prizes() {
        let mut g = main_phase(0);
        set_hand(&mut g, 1, &[crate::fixtures::MOSSBACK; 3]);
        let v = g.view(0);
        assert_eq!(v.hand, g.players[0].hand.as_slice());
        assert_eq!(v.sides[1].hand_count, 3);
        assert_eq!(v.sides[0].prizes, vec![true; 6]);
        assert_eq!(v.sides[1].deck_count, 20);
        assert!(v.prompt.is_some());
        let v = g.view(1);
        assert_eq!(
            (v.prompt, v.waiting_on),
            (None, Some(0)),
            "the other player's prompt is hidden"
        );
    }
}
