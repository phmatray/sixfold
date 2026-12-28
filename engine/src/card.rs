//! Card model. Cards are static data looked up by `CardId` (see [`card`]).
//!
//! Everything a card does is data: attacks and Powers carry lists of [`Effect`]
//! primitives that the engine dispatches, so a card set is plain `static` tables.

use crate::effect::Effect;

/// The six colours plus colorless. `Colorless` must stay last: its index is also
/// the colorless energy bucket (R-ENERGY-03).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Color {
    Grass,
    Fire,
    Water,
    Lightning,
    Fighting,
    Psychic,
    Colorless,
}

impl Color {
    pub const ALL: [Color; 7] = [
        Color::Grass,
        Color::Fire,
        Color::Water,
        Color::Lightning,
        Color::Fighting,
        Color::Psychic,
        Color::Colorless,
    ];

    /// The shown name of this colour's basic energy card. The card's English
    /// `name` ("Fire Energy") stays its identity key.
    pub fn energy_name(self) -> &'static str {
        use crate::lang::tr;
        match self {
            Color::Grass => tr("Grove Energy", "Énergie Bosquet"),
            Color::Fire => tr("Ember Energy", "Énergie Braise"),
            Color::Water => tr("Tide Energy", "Énergie Marée"),
            Color::Lightning => tr("Storm Energy", "Énergie Orage"),
            Color::Fighting => tr("Stone Energy", "Énergie Roc"),
            Color::Psychic => tr("Dream Energy", "Énergie Songe"),
            Color::Colorless => tr("Neutral Energy", "Énergie Neutre"),
        }
    }
}

/// Index into the card registry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CardId(pub u16);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Basic,
    Stage1,
    Stage2,
}

/// How often a card turns up in boosters (see `sixfold_meta::booster`). Basic
/// energy has its own tier: it is never rare and a collection owns it without
/// limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Rarity {
    Energy,
    Common,
    Uncommon,
    Rare,
}

#[derive(Debug)]
pub struct CardDef {
    pub name: &'static str,
    pub rarity: Rarity,
    pub kind: CardKind,
    /// R-DECK-04: at most one copy of this name in a deck. Every card whose
    /// Power locks the duel (`Blocker`, `EvolutionLock`) carries it.
    pub limit_one: bool,
}

#[derive(Debug)]
pub enum CardKind {
    Creature(Creature),
    Energy(EnergyCard),
    Gear(Gear),
    /// A Gear card that is put into play as a Basic creature. In hand it is a
    /// Gear: it never counts as a Basic for mulligans or deck rules
    /// (R-SETUP-03, R-DECK-02), can't retreat (R-RETREAT-01) and gives no prize
    /// (R-KO-01). Played with `Action::PlayBasic`.
    GearBasic(Creature),
}

#[derive(Debug)]
pub struct Creature {
    pub stage: Stage,
    /// Name of the creature this card evolves from (R-EVO-01). `None` for Basics.
    pub evolves_from: Option<&'static str>,
    pub hp: u16,
    pub color: Color,
    pub weakness: Option<Color>,
    pub resistance: Option<Color>,
    pub retreat_cost: u8,
    pub attacks: &'static [Attack],
    pub power: Option<Power>,
}

#[derive(Debug)]
pub struct Attack {
    pub name: &'static str,
    /// Rules text shown in the UI (original wording).
    pub text: &'static str,
    /// One entry per energy symbol, e.g. `&[Fire, Colorless]`.
    pub cost: &'static [Color],
    pub damage: u16,
    pub effects: &'static [Effect],
}

#[derive(Debug)]
pub struct Power {
    pub name: &'static str,
    pub text: &'static str,
    pub kind: PowerKind,
}

/// The generic Power hooks the engine knows (R-POWER-07). Every passive hook
/// works only while the Power works: on the Bench always, as the Active only
/// without Confused / Asleep / Paralyzed, and never while a blocker is in play
/// (R-POWER-03, R-STATUS-05).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PowerKind {
    /// Energy of this colour attached to a creature of this colour doesn't use up
    /// the turn's attachment (R-ENERGY-02).
    FreeAttach(Color),
    /// −1 retreat cost for the owner's Active while on the owner's Bench (R-RETREAT-02).
    RetreatReducer,
    /// Nobody can evolve while this is in play (R-EVO-09).
    EvolutionLock,
    /// All other Powers stop working (R-POWER-03).
    Blocker,
    /// The holder can't receive conditions (R-STATUS-03).
    StatusImmune,
    /// Damage of at least this much to the holder is prevented (R-DMG-09 (3), R-DMG-04).
    PreventAtLeast(u16),
    /// Damage to the holder is halved, rounded down to 10 (R-DMG-09 (3), R-DMG-07).
    HalveDamage,
    /// All effects of attacks by evolved creatures, damage included, are
    /// prevented on the holder (R-DMG-12).
    ShieldFromEvolved,
    /// Flip when attack damage is done to the holder: heads prevents it (R-DMG-13).
    CoinPrevention,
    /// When the holder takes damage that isn't from a Power, the other Active
    /// takes a flat 10 (R-DMG-14).
    Retaliate,
    /// Runs when the holder is put on the Bench or evolves (R-POWER-06).
    OnPlay(&'static [Effect]),
    /// Used from the menu (R-POWER-01, R-POWER-04/05).
    Activated {
        effects: &'static [Effect],
        once_per_turn: bool,
        settled_only: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnergyCard {
    /// One unit of a colour (never `Colorless`).
    Basic(Color),
    /// The special energy: two colorless units (R-ENERGY-03).
    DoubleColorless,
    /// One unit that pays any coloured symbol; its Hexon's attacks do 10 less
    /// (R-ENERGY-05).
    AnyColour,
    /// One colorless unit; returns to its owner's hand when its Hexon is
    /// knocked out (R-ENERGY-06).
    Homing,
    /// One colorless unit; heals its Hexon 10 at the end of its owner's turn
    /// (R-ENERGY-07).
    Mending,
    /// One colorless unit that an opponent's discard effect can't pick
    /// (R-ENERGY-08).
    Anchored,
    /// One unit that pays any coloured symbol; its Hexon is also weak to Stone
    /// (R-ENERGY-09).
    AnyColourWeakStone,
    /// One colorless unit that blocks conditions on its Hexon (R-ENERGY-10).
    StatusWard,
    /// One colorless unit that draws its owner a card when attached from the
    /// hand (R-ENERGY-11).
    Drawing,
}

impl EnergyCard {
    /// R-ENERGY-08: an opponent's energy-discard effect can't pick it.
    pub fn is_anchored(self) -> bool {
        self == EnergyCard::Anchored
    }
}

#[derive(Debug)]
pub struct Gear {
    pub text: &'static str,
    pub effects: &'static [Effect],
}

impl CardDef {
    /// Most copies of this name a deck may hold (R-DECK-03, R-DECK-04).
    pub fn max_copies(&self) -> usize {
        if self.limit_one {
            1
        } else {
            crate::deck::MAX_COPIES
        }
    }

    /// The creature data of a creature or a Gear-as-Basic.
    pub fn creature(&self) -> Option<&Creature> {
        match &self.kind {
            CardKind::Creature(c) | CardKind::GearBasic(c) => Some(c),
            _ => None,
        }
    }

    /// A real Basic creature: counts for mulligans and deck rules.
    pub fn is_basic(&self) -> bool {
        matches!(&self.kind, CardKind::Creature(c) if c.stage == Stage::Basic)
    }

    /// A basic energy card: unlimited in decks (R-DECK-03) and collections.
    pub fn is_basic_energy(&self) -> bool {
        matches!(self.kind, CardKind::Energy(EnergyCard::Basic(_)))
    }

    /// May be put into play as a Basic: a Basic or a Gear-as-Basic (R-SETUP-04).
    pub fn plays_as_basic(&self) -> bool {
        self.is_basic() || matches!(self.kind, CardKind::GearBasic(_))
    }
}

impl CardDef {
    /// The name to show, in the current language. [`CardDef::name`] stays
    /// the English identity key (evolutions, the 4-copy rule, saves).
    pub fn label(&self) -> &'static str {
        match (fr_card(self), &self.kind) {
            (Some(r), _) => r.name,
            (None, CardKind::Energy(EnergyCard::Basic(c))) => c.energy_name(),
            _ => self.name,
        }
    }
}

impl Attack {
    /// The attack's name in the current language.
    pub fn label(&self) -> &'static str {
        fr_attack(self).map_or(self.name, |a| a.0)
    }

    /// The attack's rules text in the current language (empty when it has none).
    pub fn rules(&self) -> &'static str {
        fr_attack(self).map_or(self.text, |a| a.1)
    }
}

impl Power {
    pub fn label(&self) -> &'static str {
        fr_power(self).map_or(self.name, |p| p.0)
    }

    pub fn rules(&self) -> &'static str {
        fr_power(self).map_or(self.text, |p| p.1)
    }
}

impl Gear {
    /// The Gear's rules text in the current language.
    pub fn rules(&self) -> &'static str {
        if !crate::lang::fr() {
            return self.text;
        }
        crate::set::CARDS
            .iter()
            .zip(crate::set_fr::FR)
            .find(|(c, _)| matches!(&c.kind, CardKind::Gear(t) if std::ptr::eq(t, self)))
            .map_or(self.text, |(_, r)| r.text)
    }
}

/// The French row of a card of the set (not a test fixture), when French is on.
fn fr_card(def: &CardDef) -> Option<&'static crate::set_fr::CardFr> {
    if !crate::lang::fr() {
        return None;
    }
    let i = crate::set::CARDS
        .iter()
        .position(|c| std::ptr::eq(c, def))?;
    crate::set_fr::FR.get(i)
}

fn fr_attack(a: &Attack) -> Option<(&'static str, &'static str)> {
    if !crate::lang::fr() {
        return None;
    }
    crate::set::CARDS
        .iter()
        .zip(crate::set_fr::FR)
        .find_map(|(c, r)| {
            let i = c
                .creature()?
                .attacks
                .iter()
                .position(|x| std::ptr::eq(x, a))?;
            r.attacks.get(i).copied()
        })
}

fn fr_power(p: &Power) -> Option<(&'static str, &'static str)> {
    if !crate::lang::fr() {
        return None;
    }
    crate::set::CARDS
        .iter()
        .zip(crate::set_fr::FR)
        .find(|(c, _)| {
            c.creature()
                .and_then(|cr| cr.power.as_ref())
                .is_some_and(|x| std::ptr::eq(x, p))
        })
        .and_then(|(_, r)| r.power)
}

/// Look up a card. Panics on an id outside the registry; ids from
/// [`validate_deck`](crate::validate_deck)-checked decks are always valid.
pub fn card(id: CardId) -> &'static CardDef {
    try_card(id).unwrap_or_else(|| panic!("unknown card id {}", id.0))
}

/// A card with this name, for rules that follow "evolves from" names (R-EVO-10).
pub(crate) fn find_named(name: &str) -> Option<&'static CardDef> {
    #[cfg(any(test, feature = "testkit"))]
    if let Some(c) = crate::fixtures::CARDS.iter().find(|c| c.name == name) {
        return Some(c);
    }
    crate::set::CARDS.iter().find(|c| c.name == name)
}

/// The id of the card with this name (for deck lists and tests).
pub fn card_id(name: &str) -> Option<CardId> {
    if let Some(i) = crate::set::CARDS.iter().position(|c| c.name == name) {
        return Some(CardId(i as u16));
    }
    #[cfg(any(test, feature = "testkit"))]
    if let Some(i) = crate::fixtures::CARDS.iter().position(|c| c.name == name) {
        return Some(CardId(crate::fixtures::FIRST + i as u16));
    }
    None
}

/// Integrity check for a card set, meant for a unit test next to the set:
/// unique names; every evolution names a creature of the stage below in the
/// same set; HP and damage in tens; no colorless basic energy, weakness or
/// resistance; the attach and stage-skip effects only on Gear cards; rarity
/// `Energy` on exactly the basic energy cards. Returns
/// the first problem found.
pub fn validate_cards(cards: &[CardDef]) -> Result<(), String> {
    for (i, c) in cards.iter().enumerate() {
        let what = format!("{} (CardId({i}))", c.name);
        if cards[..i].iter().any(|d| d.name == c.name) {
            return Err(format!("{what}: duplicate name"));
        }
        if c.is_basic_energy() != (c.rarity == Rarity::Energy) {
            return Err(format!(
                "{what}: rarity Energy is for basic energy only, and basic energy has it"
            ));
        }
        let effects: Vec<&[Effect]> = match &c.kind {
            CardKind::Energy(EnergyCard::Basic(Color::Colorless)) => {
                return Err(format!("{what}: basic energy can't be Colorless"))
            }
            CardKind::Energy(_) => vec![],
            CardKind::Gear(t) => {
                if t.effects.is_empty() {
                    return Err(format!("{what}: Gear without effects"));
                }
                continue;
            }
            CardKind::GearBasic(cr) | CardKind::Creature(cr) => {
                check_creature(cr, cards).map_err(|e| format!("{what}: {e}"))?;
                if matches!(
                    cr.power.as_ref().map(|p| p.kind),
                    Some(PowerKind::Blocker | PowerKind::EvolutionLock)
                ) && !c.limit_one
                {
                    return Err(format!("{what}: a locking Power needs limit_one"));
                }
                if matches!(c.kind, CardKind::GearBasic(_)) && cr.stage != Stage::Basic {
                    return Err(format!("{what}: a Gear-as-Basic must be Basic"));
                }
                let mut v: Vec<&[Effect]> = cr.attacks.iter().map(|a| a.effects).collect();
                match cr.power.as_ref().map(|p| p.kind) {
                    Some(PowerKind::OnPlay(e)) => v.push(e),
                    Some(PowerKind::Activated { effects, .. }) => v.push(effects),
                    _ => {}
                }
                v
            }
        };
        let gear_only = |e: &&Effect| {
            matches!(
                e,
                Effect::AttachPlus10 | Effect::AttachMinus20 | Effect::StageSkip
            )
        };
        if let Some(e) = effects.iter().flat_map(|l| l.iter()).find(gear_only) {
            return Err(format!("{what}: {e:?} only works on a Gear card"));
        }
    }
    Ok(())
}

fn check_creature(cr: &Creature, cards: &[CardDef]) -> Result<(), String> {
    if cr.hp == 0 || !cr.hp.is_multiple_of(10) {
        return Err(format!("HP {} must be a positive multiple of 10", cr.hp));
    }
    if cr.weakness == Some(Color::Colorless) || cr.resistance == Some(Color::Colorless) {
        return Err("weakness and resistance can't be Colorless".into());
    }
    if let Some(a) = cr.attacks.iter().find(|a| !a.damage.is_multiple_of(10)) {
        return Err(format!("attack {} damage must be a multiple of 10", a.name));
    }
    let below = match cr.stage {
        Stage::Basic => {
            return match cr.evolves_from {
                Some(_) => Err("a Basic doesn't evolve from anything".into()),
                None => Ok(()),
            }
        }
        Stage::Stage1 => Stage::Basic,
        Stage::Stage2 => Stage::Stage1,
    };
    let Some(from) = cr.evolves_from else {
        return Err("an evolution needs evolves_from".into());
    };
    match cards.iter().find(|d| d.name == from).map(|d| &d.kind) {
        Some(CardKind::Creature(f) | CardKind::GearBasic(f)) if f.stage == below => Ok(()),
        _ => Err(format!(
            "evolves from \"{from}\", which isn't a {below:?} creature in the set"
        )),
    }
}

pub fn try_card(id: CardId) -> Option<&'static CardDef> {
    #[cfg(any(test, feature = "testkit"))]
    if id.0 >= crate::fixtures::FIRST {
        return crate::fixtures::CARDS.get((id.0 - crate::fixtures::FIRST) as usize);
    }
    crate::set::CARDS.get(id.0 as usize)
}

/// Attached energy units per colour bucket, indexed by `Color as usize`; the
/// last bucket ([`WILD`]) is the units that pay any coloured symbol.
pub type Units = [u8; 8];

/// The [`Units`] bucket of units that pay any colour (R-ENERGY-05, R-ENERGY-09).
pub const WILD: usize = 7;

/// R-ENERGY-03: a basic energy is 1 unit of its colour; the double special is 2
/// colorless units; the other special energies are 1 unit each.
pub fn energy_units(cards: &[CardId]) -> Units {
    let mut units = [0; 8];
    for &id in cards {
        match card(id).kind {
            CardKind::Energy(EnergyCard::Basic(c)) => units[c as usize] += 1,
            CardKind::Energy(EnergyCard::DoubleColorless) => units[Color::Colorless as usize] += 2,
            CardKind::Energy(EnergyCard::AnyColour | EnergyCard::AnyColourWeakStone) => {
                units[WILD] += 1
            }
            CardKind::Energy(_) => units[Color::Colorless as usize] += 1,
            _ => {}
        }
    }
    units
}

pub fn total_units(units: &Units) -> u32 {
    units.iter().map(|&u| u as u32).sum()
}

/// R-ENERGY-04: every typed requirement is met by its own colour, and what is
/// left over covers the colorless part. Only sufficiency is checked.
pub fn can_pay(units: &Units, cost: &[Color]) -> bool {
    let colorless = Color::Colorless as usize;
    let mut need = [0u8; 7];
    for &c in cost {
        need[c as usize] += 1;
    }
    // R-ENERGY-05: wild units cover whatever typed units are short.
    let short: u32 = (0..colorless)
        .map(|i| need[i].saturating_sub(units[i]) as u32)
        .sum();
    if short > units[WILD] as u32 {
        return false;
    }
    let typed: u32 = need[..colorless].iter().map(|&n| n as u32).sum();
    total_units(units) - typed >= need[colorless] as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::*;
    use Color::*;

    /// The fixture set passes the set check; a broken evolution doesn't.
    #[test]
    fn validate_cards_checks_evolution_chain() {
        assert_eq!(validate_cards(crate::fixtures::CARDS), Ok(()));
        assert_eq!(card_id("Mossling"), Some(MOSSLING));
        static LOCK: [CardDef; 1] = [CardDef {
            limit_one: false,
            name: "Gatekeeper",
            rarity: Rarity::Common,
            kind: CardKind::Creature(Creature {
                stage: Stage::Basic,
                evolves_from: None,
                hp: 50,
                color: Grass,
                weakness: None,
                resistance: None,
                retreat_cost: 1,
                attacks: &[],
                power: Some(Power {
                    name: "Lock",
                    text: "",
                    kind: PowerKind::Blocker,
                }),
            }),
        }];
        // R-DECK-04: a locking Power only on a one-per-deck card.
        assert!(validate_cards(&LOCK).unwrap_err().contains("limit_one"));
        static BROKEN: [CardDef; 1] = [CardDef {
            limit_one: false,
            name: "Lonely",
            rarity: Rarity::Common,
            kind: CardKind::Creature(Creature {
                stage: Stage::Stage1,
                evolves_from: Some("Nobody"),
                hp: 70,
                color: Grass,
                weakness: None,
                resistance: None,
                retreat_cost: 1,
                attacks: &[],
                power: None,
            }),
        }];
        let err = validate_cards(&BROKEN).unwrap_err();
        assert!(err.contains("Nobody"), "{err}");
    }

    /// Basic energy, and only basic energy, has rarity `Energy`.
    #[test]
    fn validate_cards_checks_energy_rarity() {
        static COMMON_FIRE: [CardDef; 1] = [CardDef {
            limit_one: false,
            name: "Fire",
            rarity: Rarity::Common,
            kind: CardKind::Energy(EnergyCard::Basic(Fire)),
        }];
        static ENERGY_GEAR: [CardDef; 1] = [CardDef {
            limit_one: false,
            name: "Tool",
            rarity: Rarity::Energy,
            kind: CardKind::Gear(Gear {
                text: "",
                effects: &[Effect::Draw(1)],
            }),
        }];
        assert!(validate_cards(&COMMON_FIRE).unwrap_err().contains("rarity"));
        assert!(validate_cards(&ENERGY_GEAR).unwrap_err().contains("rarity"));
    }

    /// R-ENERGY-03
    #[test]
    fn special_colorless_energy_counts_two_units() {
        let u = energy_units(&[TWIN_E, GRASS_E]);
        assert_eq!(u[Colorless as usize], 2);
        assert_eq!(u[Grass as usize], 1);
        assert_eq!(total_units(&u), 3);
    }

    /// R-ENERGY-04
    #[test]
    fn attack_cost_colorless_paid_by_surplus() {
        let u = energy_units(&[GRASS_E, GRASS_E, FIRE_E]);
        assert!(can_pay(&u, &[Grass, Colorless, Colorless]));
        assert!(!can_pay(&u, &[Grass, Colorless, Colorless, Colorless]));
        assert!(!can_pay(&u, &[Grass, Grass, Grass]));
    }

    /// R-ENERGY-04
    #[test]
    fn special_energy_cannot_pay_typed_cost() {
        let u = energy_units(&[TWIN_E]);
        assert!(!can_pay(&u, &[Fire]));
        assert!(can_pay(&u, &[Colorless, Colorless]));
        let u = energy_units(&[TWIN_E, FIRE_E]);
        assert!(can_pay(&u, &[Fire, Colorless, Colorless]));
    }

    /// R-ENERGY-03, R-ENERGY-05: each special energy is one unit; the any-colour
    /// one pays any coloured symbol, the others only Neutral.
    #[test]
    fn one_unit_special_energies_count_and_pay() {
        for e in [ANY_E, HOMING_E, MENDING_E, ANCHOR_E] {
            assert_eq!(total_units(&energy_units(&[e])), 1);
        }
        let u = energy_units(&[ANY_E]);
        assert!(can_pay(&u, &[Fire]) && can_pay(&u, &[Water]) && can_pay(&u, &[Colorless]));
        assert!(!can_pay(&u, &[Fire, Water]));
        let u = energy_units(&[ANY_E, FIRE_E]);
        assert!(can_pay(&u, &[Fire, Water]));
        for e in [HOMING_E, MENDING_E, ANCHOR_E] {
            let u = energy_units(&[e]);
            assert!(!can_pay(&u, &[Fire]));
            assert!(can_pay(&u, &[Colorless]));
        }
    }
}
