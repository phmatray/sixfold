//! One player's zones (R-ZONE-*) and the creatures they have in play.

use crate::card::{card, energy_units, CardId, CardKind, Color, Creature, EnergyCard, Units};
use crate::condition::{ActiveEffects, Condition, Placed};
use crate::effect::Effect;
use crate::rng::Rng;

/// A creature in play: its evolution stack plus everything attached to it.
/// All of this moves with the creature when it switches slots (R-RETREAT-04).
#[derive(Debug, Clone, PartialEq)]
pub struct InPlay {
    /// Stable identity for the UI: unique in the game, kept while the creature
    /// stays in play (switching, retreating, evolving, devolving, the Bench
    /// closing up). A card that leaves play and comes back gets a new one.
    pub uid: u32,
    /// Evolution stack, Basic first; the last card is the current creature.
    pub stack: Vec<CardId>,
    /// Remaining HP (R-DMG-06): knocked out exactly at 0.
    pub hp: u16,
    pub energy: Vec<CardId>,
    /// Attached Gear cards: the +10 / −20 Gear cards (R-GEAR-05).
    pub gears: Vec<CardId>,
    /// In play since the start of its owner's turn, so it may evolve (R-EVO-02/03).
    pub settled: bool,
    /// Once-per-turn Power already used this turn (R-POWER-04).
    pub power_used: bool,
    /// A once-while-in-play attack was used (R-EFFECT-05).
    pub once_used: bool,
    /// Colour set by its own Power (`+D4`), used only while that Power works (R-DMG-03).
    pub color_override: Option<Color>,
}

impl InPlay {
    /// R-ZONE-01: full HP, flags cleared.
    pub(crate) fn new(id: CardId) -> Self {
        let hp = card(id).creature().expect("placed card is a creature").hp;
        InPlay {
            uid: 0,
            stack: vec![id],
            hp,
            energy: vec![],
            gears: vec![],
            settled: false,
            power_used: false,
            once_used: false,
            color_override: None,
        }
    }

    /// R-EVO-08 / R-EVO-12: clear the slot flags and the colour override.
    pub(crate) fn clear_flags(&mut self) {
        self.settled = false;
        self.power_used = false;
        self.once_used = false;
        self.color_override = None;
    }

    /// Attached Gear cards whose effect is `kind` (`AttachPlus10` / `AttachMinus20`).
    pub fn attached(&self, kind: Effect) -> usize {
        self.gears
            .iter()
            .filter(|&&id| match &card(id).kind {
                CardKind::Gear(t) => t.effects.contains(&kind),
                _ => false,
            })
            .count()
    }

    pub fn damage(&self) -> u16 {
        self.creature().hp.saturating_sub(self.hp)
    }

    pub fn top(&self) -> CardId {
        *self.stack.last().expect("stack is never empty")
    }

    pub fn creature(&self) -> &'static Creature {
        card(self.top())
            .creature()
            .expect("in-play card is a creature")
    }

    /// Whether an attack of colour `by` hits for double, `weakness` being this
    /// creature's printed or changed one. R-ENERGY-09 adds Stone on top of it.
    pub fn weak_to(&self, weakness: Option<Color>, by: Color) -> bool {
        weakness == Some(by)
            || (by == Color::Fighting && self.holds(EnergyCard::AnyColourWeakStone))
    }

    /// Whether this special energy is attached.
    pub fn holds(&self, kind: EnergyCard) -> bool {
        self.energy
            .iter()
            .any(|&e| matches!(card(e).kind, CardKind::Energy(k) if k == kind))
    }

    pub fn units(&self) -> Units {
        energy_units(&self.energy)
    }

    pub fn is_gear_basic(&self) -> bool {
        matches!(card(self.top()).kind, CardKind::GearBasic(_))
    }
}

#[derive(Debug, Clone, Default)]
pub(crate) struct Player {
    /// The top of the deck is the last element.
    pub deck: Vec<CardId>,
    pub hand: Vec<CardId>,
    /// Public and ordered; the top is the last element (R-ZONE-05).
    pub discard: Vec<CardId>,
    /// Face-down prize slots; `None` once taken (R-KO-02).
    pub prizes: Vec<Option<CardId>>,
    pub active: Option<InPlay>,
    /// At most 5 (R-ZONE-01), always compacted.
    pub bench: Vec<InPlay>,
    pub condition: Condition,
    pub effects: ActiveEffects,
    /// R-GEAR-04: can't play Gear cards until the end of this player's turn.
    pub gear_locked: bool,
    /// R-EFFECT-09: the opponent sees this hand until the end of the turn.
    pub hand_revealed: bool,
}

impl Player {
    pub fn new(deck: Vec<CardId>) -> Self {
        Player {
            deck,
            ..Player::default()
        }
    }

    pub fn draw(&mut self) -> Option<CardId> {
        let id = self.deck.pop()?;
        self.hand.push(id);
        Some(id)
    }

    /// R-ZONE-03: only the cards still in the deck move.
    pub fn shuffle(&mut self, rng: &mut Rng) {
        rng.shuffle(&mut self.deck);
    }

    /// R-ZONE-04: remove one specific card; the rest keep their order.
    pub fn take_from_deck(&mut self, id: CardId) -> Option<CardId> {
        let i = self.deck.iter().position(|&c| c == id)?;
        Some(self.deck.remove(i))
    }

    #[allow(dead_code)]
    /// R-ZONE-04
    pub fn put_on_top(&mut self, id: CardId) {
        self.deck.push(id);
    }

    /// Slot 0 is the Active, slots 1..=5 the Bench.
    pub fn slot(&self, slot: usize) -> Option<&InPlay> {
        if slot == 0 {
            self.active.as_ref()
        } else {
            self.bench.get(slot - 1)
        }
    }

    pub fn slot_mut(&mut self, slot: usize) -> Option<&mut InPlay> {
        if slot == 0 {
            self.active.as_mut()
        } else {
            self.bench.get_mut(slot - 1)
        }
    }

    pub fn in_play(&self) -> impl Iterator<Item = (usize, &InPlay)> {
        let bench = self.bench.iter().enumerate().map(|(i, c)| (i + 1, c));
        self.active.iter().map(|c| (0, c)).chain(bench)
    }

    pub fn in_play_mut(&mut self) -> impl Iterator<Item = &mut InPlay> {
        self.active.iter_mut().chain(self.bench.iter_mut())
    }

    pub fn has_live_bench(&self) -> bool {
        self.bench.iter().any(|c| c.hp > 0)
    }

    pub fn prizes_left(&self) -> usize {
        self.prizes.iter().flatten().count()
    }

    pub fn has_basic_in_hand(&self) -> bool {
        self.hand.iter().any(|&id| card(id).is_basic())
    }

    /// R-STATUS-05, R-POWER-08: the Active's Power is off.
    pub fn active_silenced(&self) -> bool {
        self.condition.special.is_some() || self.effects.placed == Some(Placed::PowersOff)
    }

    /// R-STATUS-12: wipe the Active's conditions and attack effects.
    pub fn clear_active_state(&mut self) {
        self.condition = Condition::default();
        self.effects = ActiveEffects::default();
    }

    /// R-ZONE-05: a creature leaves play with every card in its slot.
    /// RULES: R-ZONE-05 — the order within one knock-out is not a rule (the
    /// source uses deck-index order); here: stack, then energy, then Gear cards.
    pub fn discard_creature(&mut self, c: InPlay) {
        self.discard.extend(c.stack);
        self.discard.extend(c.energy);
        self.discard.extend(c.gears);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::*;

    /// R-ZONE-03
    #[test]
    fn shuffle_preserves_deck_multiset() {
        let mut p = Player::new(deck());
        p.draw();
        let hand = p.hand.clone();
        let mut before = p.deck.clone();
        p.shuffle(&mut Rng::new(7));
        assert_ne!(p.deck, before, "a 59-card shuffle should move something");
        let mut after = p.deck.clone();
        before.sort();
        after.sort();
        assert_eq!(before, after);
        assert_eq!(p.hand, hand);
    }

    /// R-ZONE-04
    #[test]
    fn search_deck_removes_exact_card() {
        let mut p = Player::new(vec![GRASS_E, MOSSLING, FIRE_E, MOSSLING]);
        assert_eq!(p.take_from_deck(MOSSLING), Some(MOSSLING));
        assert_eq!(p.deck, vec![GRASS_E, FIRE_E, MOSSLING]);
        assert_eq!(p.take_from_deck(TWIN_E), None);
        p.put_on_top(TWIN_E);
        assert_eq!(p.draw(), Some(TWIN_E));
    }
}
