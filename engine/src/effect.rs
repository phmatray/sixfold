//! Effect primitives: the data cards use to describe what attacks, Powers and
//! Gear cards do (R-EFFECT-01/04). The engine dispatches them; cards hold no code.
//!
//! Each effect runs at a fixed pipeline phase (see [`Effect::phase`]); effects
//! that need a decision ask for it in the selection step before anything is
//! paid (`PromptKind::Choose`). "Defender" means the opponent's Active and
//! "self" the creature using the attack or Power (the own Active for Gear cards).

use crate::card::{CardId, Color};
use crate::condition::{Placed, Shield, Status};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effect {
    // ----- Damage -----
    /// Flip `coins` coins; the attack does `per` more damage for each heads.
    /// With 0 printed damage this sets the damage (R-EFFECT-04).
    AddPerHeads { coins: u8, per: u16 },
    /// The attack does `per` more damage for each 10 damage on self (`own`)
    /// or on the defender, counted before damage (R-EFFECT-04 "add to the
    /// damage"; an engine extension).
    AddPerDamage { per: u16, own: bool },
    /// The attack does `per` more damage for each of the player's own Benched
    /// Hexons, only the Neutral (colourless) ones with `neutral_only`
    /// (R-EFFECT-04, an engine extension).
    AddPerBench { per: u16, neutral_only: bool },
    /// This attack's damage skips weakness and resistance (R-DMG-10).
    IgnoreWeaknessResistance,
    /// Self's attack on its owner's next turn does double damage (R-DMG-08).
    DoubleNextAttack,
    /// After damage, self takes this much, with its own modifiers (R-DMG-05).
    Recoil(u16),
    /// Effect damage to every Benched creature on the chosen sides, with no
    /// weakness or resistance (R-DMG-04, R-EFFECT-04).
    BenchDamage {
        amount: u16,
        own: bool,
        opponent: bool,
    },
    /// Effect damage to one opposing creature the player picks (R-DMG-04).
    /// From a Power it is Power damage.
    Snipe(u16),

    // ----- Conditions (R-STATUS-02/03) -----
    /// Inflict a condition on the defender, always or on heads. Decided before
    /// damage, applied after it.
    Inflict { status: Status, coin: bool },
    /// Inflict a condition on self; ignores immunity and negation (R-STATUS-14).
    InflictSelf(Status),
    /// Clear the own Active's conditions (both Actives with `both`). As a
    /// Gear or Power it needs a condition to clear (R-STATUS-12).
    Cure { both: bool },

    // ----- Shields and effects on the defender -----
    /// Protect self until the end of the opponent's next turn, always or on
    /// heads (`+E7`, R-DMG-09/12, R-KO-09).
    Protect { shield: Shield, coin: bool },
    /// Place an effect on the defender for its owner's next turn, always or on
    /// heads (`+E8`: can't attack, can't retreat, accuracy coin, weaken).
    Place { placed: Placed, coin: bool },
    /// The player picks one of the defender's attacks; it can't be used on its
    /// owner's next turn (R-TURN-05).
    DisableAttack,
    /// The opponent can't play Gear cards on their next turn; set even when the
    /// attack was negated (R-GEAR-04).
    GearLock,
    /// Change the defender's weakness (R-DMG-03).
    DefenderWeakness(Color),
    /// Change self's resistance (R-DMG-03).
    OwnResistance(Color),

    // ----- Energy -----
    /// Cost: discard `count` basic energy of `color` from self; `Colorless`
    /// means any energy, most recently attached first.
    DiscardEnergy { color: Color, count: u8 },
    /// Cost: discard every energy attached to self.
    DiscardAllEnergy,
    /// The player picks one energy on the defender and discards it.
    DiscardDefenderEnergy,

    /// Move up to N damage from one opposing creature to another, never
    /// knocking it out (R-EFFECT-07).
    MoveDamage { amount: u16 },
    /// Move one energy from one of the player's creatures to another
    /// (R-EFFECT-08).
    MoveEnergy,

    // ----- Moving creatures -----
    /// Switch the defender with a Benched creature: picked by the player, or
    /// by its owner after the announcement. With an empty opposing Bench only
    /// the switch is skipped (R-EFFECT-04).
    SwitchDefender { chooser_is_attacker: bool },
    /// Switch self with one of the player's Benched creatures (R-RETREAT-04).
    SwitchSelf,
    /// Heal self (the own Active), capped at max HP. As a Gear card or Power it
    /// needs damage to heal (R-EFFECT-04).
    Heal(u16),
    /// Heal every one of the player's creatures by up to N, capped at max HP.
    /// As a Gear card or Power it needs damage somewhere (an engine extension).
    HealAll(u16),
    /// Take a basic energy of this colour (`Colorless`: any) from the deck,
    /// picked by the player, attach it to self, then shuffle (R-ZONE-03).
    /// As a Gear card or Power it needs a match in the deck (an engine extension).
    AttachFromDeck(Color),
    /// The defender returns to its previous stage; the top card goes to its
    /// owner's hand (R-EVO-12).
    Devolve,
    /// Gear: put a Stage 2 from hand straight onto a settled Basic (R-EVO-10).
    StageSkip,

    // ----- Cards -----
    /// Draw up to N cards. Clamped to the deck, never a loss; playable on an
    /// empty deck, where it draws nothing (R-TURN-02).
    Draw(u8),
    /// Discard the whole hand.
    DiscardHand,
    /// Put a matching card from the deck into the hand, then shuffle
    /// (R-ZONE-03/04). Refused on an empty deck (R-TURN-02).
    Search(Find),
    /// Put a matching card from the discard pile into the hand (R-ZONE-05).
    Recover(Find),
    /// Put a matching Basic Hexon from the deck straight onto the Bench, then
    /// shuffle (R-ZONE-03, R-EFFECT-04). Refused with a full Bench or an empty
    /// deck. No on-play Power fires (R-POWER-06).
    BenchFromDeck(Find),
    /// Put a Basic Hexon from the discard pile onto the Bench with half its
    /// HP in damage, rounded down to 10 (R-EFFECT-11). Refused with a full
    /// Bench or no Basic in the discard pile. No on-play Power fires.
    BenchFromDiscard,
    /// Look at the top N cards of the deck (at most
    /// [`ARRANGE_MAX`](crate::action::ARRANGE_MAX)) and put them back in any
    /// order (R-EFFECT-12). Can't be cancelled: the cards have been seen.
    Arrange(u8),
    /// Swap a Hexon card from the hand with one from the deck, then shuffle
    /// (R-ZONE-03/04, R-EFFECT-04). Refused without a Hexon in both zones.
    Trade,
    /// Return a Benched Hexon to the hand (its Basic) and discard the rest of
    /// its cards (R-ZONE-05, R-EFFECT-04). Never the Active; refused on an
    /// empty Bench.
    PickUp,
    /// Draw `base` cards plus one per prize the opponent has taken, clamped to
    /// the deck (R-TURN-02, R-EFFECT-04).
    DrawPerPrizeTaken { base: u8 },
    /// Gear: this card stays attached to the own Active as a +10 Gear
    /// (R-DMG-01, R-GEAR-05).
    AttachPlus10,
    /// Gear: this card stays attached to a creature the player picks as a
    /// −20 Gear (R-DMG-01, R-GEAR-05).
    AttachMinus20,

    /// Show the opponent's hand until the end of the turn (R-EFFECT-09).
    RevealHand,
    /// Shuffle a Benched Hexon and everything on it into the deck
    /// (R-EFFECT-10). Never the Active; refused on an empty Bench.
    BenchToDeck,

    // ----- Attack flags -----
    /// This attack can be used only once while self stays in play (R-EFFECT-05).
    OnceWhileInPlay,
    /// Use one of the defender's attacks instead, through the same pipeline
    /// (R-EFFECT-06).
    CopyAttack,
    /// Power: self's colour becomes this one while the Power works (R-DMG-03).
    SetOwnColor(Color),
}

/// Card filter for searching the deck or the discard pile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Find {
    Any,
    Basic,
    Creature,
    BasicEnergy,
    Gear,
    /// A Hexon card of Awaken 1 or Awaken 2.
    Awakened,
}

/// One option of a `PromptKind::Choose`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    /// A creature in play.
    Slot { player: usize, slot: usize },
    /// An energy attached to the defender, by index.
    Energy(usize),
    /// One of the defender's attacks, by index.
    Attack(usize),
    /// Damage from one opposing creature to another.
    MoveDamage { from: usize, to: usize },
    /// An energy (copies on one creature are interchangeable) from one own
    /// creature to another.
    MoveEnergy {
        from: usize,
        energy: CardId,
        to: usize,
    },
    /// A card from the deck or discard pile (copies are interchangeable).
    Card(CardId),
    /// Stage-skip: this hand card onto this slot.
    Evolve { hand: usize, slot: usize },
    /// Trade: this hand card (by index) for this deck card.
    Trade { hand: usize, deck: CardId },
}

/// When an effect runs inside the pipeline (R-EFFECT-01/02).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Phase {
    /// Phase 6
    Cost,
    /// Phase 3: before damage.
    Before,
    /// Phase 4: after damage.
    After,
}

impl Effect {
    pub(crate) fn phase(&self) -> Phase {
        use Effect::*;
        match self {
            DiscardEnergy { .. } | DiscardAllEnergy | OnceWhileInPlay => Phase::Cost,
            AddPerHeads { .. }
            | AddPerDamage { .. }
            | AddPerBench { .. }
            | IgnoreWeaknessResistance
            | DoubleNextAttack
            | Inflict { .. }
            | InflictSelf(_)
            | Protect { .. }
            | DisableAttack
            | GearLock => Phase::Before,
            // R-POWER-08: the hush lands after damage, so an attack can't use it
            // to switch off the prevention Power defending against that attack.
            Place {
                placed: Placed::PowersOff,
                ..
            } => Phase::After,
            Place { .. } => Phase::Before,
            _ => Phase::After,
        }
    }
}
