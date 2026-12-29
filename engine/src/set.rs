//! The original card set: lines of creatures in every colour, Gear cards and
//! energy, played through the prebuilt decks in [`crate::decks`].
//!
//! `CardId(n)` is the index into [`CARDS`]; keep the constants below in the
//! same order. All content is original: no names, text or stats from any
//! published card game.

use crate::card::{
    Attack, CardDef, CardId, CardKind,
    Color::*,
    Creature, EnergyCard, Gear, Power, PowerKind, Rarity,
    Rarity::{Common, Rare, Uncommon},
    Stage,
};
use crate::condition::{Placed, Shield, Status};
use crate::effect::{Effect::*, Find};

// Ember Rush creatures
pub const CINDREL: CardId = CardId(0);
pub const FLARROW: CardId = CardId(1);
pub const PYREQUILL: CardId = CardId(2);
pub const KNOLLOP: CardId = CardId(3);
pub const KNOLLGRIM: CardId = CardId(4);
pub const TUSKLET: CardId = CardId(5);
pub const GRITFANG: CardId = CardId(6);
// Tide Mind creatures
pub const PUDDOCK: CardId = CardId(7);
pub const BROOKHORN: CardId = CardId(8);
pub const TIDEMAW: CardId = CardId(9);
pub const SHELLMOTE: CardId = CardId(10);
pub const WISPUN: CardId = CardId(11);
pub const WISPELLE: CardId = CardId(12);
pub const GLIMMOX: CardId = CardId(13);
// Shared
pub const SCAMPIT: CardId = CardId(14);
// Gear
pub const TRAIL_COMPASS: CardId = CardId(15);
pub const LUCKY_SATCHEL: CardId = CardId(16);
pub const MOSS_POULTICE: CardId = CardId(17);
pub const CLEARWATER_VIAL: CardId = CardId(18);
pub const RELAY_BATON: CardId = CardId(19);
pub const SNARE_HOOK: CardId = CardId(20);
pub const DRAIN_BRUSH: CardId = CardId(21);
pub const SPIKE_CHARM: CardId = CardId(22);
pub const BARK_SHIELD: CardId = CardId(23);
pub const RECALL_HORN: CardId = CardId(24);
pub const BLOOM_SEED: CardId = CardId(25);
pub const UNWIND_SPRAY: CardId = CardId(26);
// Energy
pub const GRASS_ENERGY: CardId = CardId(27);
pub const FIRE_ENERGY: CardId = CardId(28);
pub const WATER_ENERGY: CardId = CardId(29);
pub const LIGHTNING_ENERGY: CardId = CardId(30);
pub const FIGHTING_ENERGY: CardId = CardId(31);
pub const PSYCHIC_ENERGY: CardId = CardId(32);
pub const TWOFOLD_ENERGY: CardId = CardId(33);
// ----- 0.4.0 expansion (append only: ids are save positions) -----
pub const SPRIGGET: CardId = CardId(34);
pub const THORNBUCK: CardId = CardId(35);
pub const ELDERHART: CardId = CardId(36);
pub const MIREBUD: CardId = CardId(37);
pub const BOGBLOSSOM: CardId = CardId(38);
pub const BOGCROWN: CardId = CardId(39);
pub const POLLENPUP: CardId = CardId(40);
pub const HONEYMANE: CardId = CardId(41);
pub const BRIARHOG: CardId = CardId(42);
pub const FERNWHISK: CardId = CardId(43);
pub const ASHPAW: CardId = CardId(44);
pub const BLAZELYNX: CardId = CardId(45);
pub const SOLARLYNX: CardId = CardId(46);
pub const KILNBACK: CardId = CardId(47);
pub const FURNACEBACK: CardId = CardId(48);
pub const WAXWICK: CardId = CardId(49);
pub const CINDERHORN: CardId = CardId(50);
pub const RILLET: CardId = CardId(51);
pub const STREAMFIN: CardId = CardId(52);
pub const GULFWYRM: CardId = CardId(53);
pub const KELPUP: CardId = CardId(54);
pub const KELPWARDEN: CardId = CardId(55);
pub const FROSTEEL: CardId = CardId(56);
pub const SPARKIT: CardId = CardId(57);
pub const ARCFANG: CardId = CardId(58);
pub const FULGUREX: CardId = CardId(59);
pub const BUZZLET: CardId = CardId(60);
pub const HIVEVOLT: CardId = CardId(61);
pub const OHMLET: CardId = CardId(62);
pub const OHMRUNNER: CardId = CardId(63);
pub const STORMOX: CardId = CardId(64);
pub const ZIPPET: CardId = CardId(65);
pub const FLASHFIN: CardId = CardId(66);
pub const KNOLLOSSUS: CardId = CardId(67);
pub const BRAWLET: CardId = CardId(68);
pub const IRONBRAWL: CardId = CardId(69);
pub const SHALEPUP: CardId = CardId(70);
pub const SHALEHOUND: CardId = CardId(71);
pub const CRAGMASTIFF: CardId = CardId(72);
pub const BOULDERGUT: CardId = CardId(73);
pub const WRAITHELLE: CardId = CardId(74);
pub const DOZEL: CardId = CardId(75);
pub const SOMNITAR: CardId = CardId(76);
pub const HEXLET: CardId = CardId(77);
pub const HEXMAGE: CardId = CardId(78);
pub const HEXARCH: CardId = CardId(79);
pub const GLOAMOWL: CardId = CardId(80);
pub const BURROWBIT: CardId = CardId(81);
pub const WARRENBUCK: CardId = CardId(82);
pub const WARRENKING: CardId = CardId(83);
pub const PECKLET: CardId = CardId(84);
pub const GALEHERON: CardId = CardId(85);
pub const ECHOPUP: CardId = CardId(86);
pub const HAULOX: CardId = CardId(87);
pub const POCKETMOUSE: CardId = CardId(88);
pub const MENDLARK: CardId = CardId(89);
pub const DOWSING_ROD: CardId = CardId(90);
pub const FIELD_GUIDE: CardId = CardId(91);
pub const ASH_SIFTER: CardId = CardId(92);
pub const SCRAP_LEDGER: CardId = CardId(93);
pub const CLEAN_SLATE: CardId = CardId(94);
pub const GROVE_BALM: CardId = CardId(95);
pub const CHARGE_COIL: CardId = CardId(96);
pub const JOLT_WIRE: CardId = CardId(97);
pub const STATIC_NET: CardId = CardId(98);
pub const SMOKE_PELLET: CardId = CardId(99);
pub const VENOM_DART: CardId = CardId(100);
pub const WIDE_SATCHEL: CardId = CardId(101);
pub const HEARTY_BROTH: CardId = CardId(102);
// ----- 0.9.0 promos: campaign rewards, never in packs (append only) -----
pub const THISTLEWICK: CardId = CardId(103);
pub const BRINEMOTH: CardId = CardId(104);
pub const KILNFOX: CardId = CardId(105);
pub const SQUALLKITE: CardId = CardId(106);
pub const SLATEBROW: CardId = CardId(107);
pub const MOONMOTH: CardId = CardId(108);
pub const HEXCREST: CardId = CardId(109);
// The 1.15 quick wins (docs/SET_DESIGN.md §4).
pub const OHMARCH: CardId = CardId(110);
pub const VORTEGRET: CardId = CardId(111);
pub const CANDLECREST: CardId = CardId(112);
pub const RIMEMORAY: CardId = CardId(113);
pub const GLOAMWARDEN: CardId = CardId(114);
pub const PADDED_GLOVES: CardId = CardId(115);
pub const NURSING_BASKET: CardId = CardId(116);
pub const CHALK_ALMANAC: CardId = CardId(117);
// ----- Crossroads: the Neutral Hexons -----
pub const BLANKIN: CardId = CardId(118);
pub const BUNDLET: CardId = CardId(119);
pub const PACKRAM: CardId = CardId(120);
pub const CARAVOX: CardId = CardId(121);
pub const HAILPUP: CardId = CardId(122);
pub const HORNHOUND: CardId = CardId(123);
pub const POSTKID: CardId = CardId(124);
pub const WAYMARKER: CardId = CardId(125);
pub const QUILTLET: CardId = CardId(126);
pub const QUILTUSK: CardId = CardId(127);
pub const KETTLET: CardId = CardId(128);
pub const KETTLEBUCK: CardId = CardId(129);
pub const SPOOLIT: CardId = CardId(130);
pub const TETHERFOX: CardId = CardId(131);
pub const CHIMELET: CardId = CardId(132);
pub const BROLLET: CardId = CardId(133);
// ----- Crossroads: the coloured Hexons -----
pub const MOSSMUZZLE: CardId = CardId(134);
pub const EMBERFELT: CardId = CardId(135);
pub const BRIMFELT: CardId = CardId(136);
pub const ZAPFELT: CardId = CardId(137);
pub const CAIRNFELT: CardId = CardId(138);
pub const DREAMFELT: CardId = CardId(139);
pub const SEEDPEDLAR: CardId = CardId(140);
pub const LAMPWALKER: CardId = CardId(141);
pub const FERRYCRANE: CardId = CardId(142);
pub const STORMCOURIER: CardId = CardId(143);
pub const CAIRNPILGRIM: CardId = CardId(144);
pub const NIGHTMINSTREL: CardId = CardId(145);
pub const CHERTKIT: CardId = CardId(146);
pub const CHERTMANE: CardId = CardId(147);
pub const TINDERTOAD: CardId = CardId(148);
pub const BONFROG: CardId = CardId(149);
pub const FORDLING: CardId = CardId(150);
pub const FORDSTRIDER: CardId = CardId(151);
pub const DRIPSNAIL: CardId = CardId(152);
pub const SPATESNAIL: CardId = CardId(153);
pub const GRAVELKID: CardId = CardId(154);
pub const SCARPRAM: CardId = CardId(155);
pub const MILESTUB: CardId = CardId(156);
pub const MILESTRODE: CardId = CardId(157);
pub const HEDGELING: CardId = CardId(158);
pub const HEDGESTAG: CardId = CardId(159);
pub const WIREWREN: CardId = CardId(160);
pub const PYLONHAWK: CardId = CardId(161);
pub const YAWNLING: CardId = CardId(162);
pub const NODDERVANE: CardId = CardId(163);
pub const MEADOWMANE: CardId = CardId(164);
pub const BRAMBLEBORE: CardId = CardId(165);
pub const SWARMSPIRE: CardId = CardId(166);
pub const THUNDERYOKE: CardId = CardId(167);
pub const REVERIARCH: CardId = CardId(168);
pub const PRISMOX: CardId = CardId(169);
pub const CARAVAN_WHISTLE: CardId = CardId(170);
pub const BARTER_BLANKET: CardId = CardId(171);
pub const HOMEWARD_LANTERN: CardId = CardId(172);
pub const SECOND_WIND_FLASK: CardId = CardId(173);
pub const ROADSIDE_SALVE: CardId = CardId(174);
pub const PILGRIMS_ATLAS: CardId = CardId(175);
pub const FOLDED_ROAD_MAP: CardId = CardId(176);
pub const CAMP_STEW: CardId = CardId(177);
pub const WAYSTONE_ENERGY: CardId = CardId(178);
pub const BOOMERANG_ENERGY: CardId = CardId(179);
pub const CAMPFIRE_ENERGY: CardId = CardId(180);
pub const ROOTED_ENERGY: CardId = CardId(181);
// Deep Seals: the seal shards and the ancient lines they awaken into.
pub const RIDGED_SHARD: CardId = CardId(182);
pub const GLOWING_SHARD: CardId = CardId(183);
pub const LODECRAWL: CardId = CardId(184);
pub const LODECOLOSSUS: CardId = CardId(185);
pub const LANTERNEWT: CardId = CardId(186);
pub const LANTERNWYRM: CardId = CardId(187);
pub const WEIRSHELL: CardId = CardId(188);
// Deep Seals: the six Sleepers.
pub const BASTIONAP: CardId = CardId(189);
pub const WELLDROWSE: CardId = CardId(190);
pub const BELLSLUMBER: CardId = CardId(191);
pub const KILNDOZE: CardId = CardId(192);
pub const RINGSLEEP: CardId = CardId(193);
pub const RODROOST: CardId = CardId(194);
// Deep Seals: the other Hexons, the trainers and the special energies.
pub const SEAMKIN: CardId = CardId(195);
pub const SEAMBURROW: CardId = CardId(196);
pub const STRATAKING: CardId = CardId(197);
pub const ADITLING: CardId = CardId(198);
pub const ADITGUARD: CardId = CardId(199);
pub const DRILLET: CardId = CardId(200);
pub const DRILLMAW: CardId = CardId(201);
pub const ANVILBRAWL: CardId = CardId(202);
pub const GEODEGUT: CardId = CardId(203);
pub const LUMLET: CardId = CardId(204);
pub const LUMSHADE: CardId = CardId(205);
pub const LUMARBITER: CardId = CardId(206);
pub const DUSTFLY: CardId = CardId(207);
pub const DUSTSEER: CardId = CardId(208);
pub const MURMURKIN: CardId = CardId(209);
pub const MURMURMAW: CardId = CardId(210);
pub const GLOAMREGENT: CardId = CardId(211);
pub const SILTFRY: CardId = CardId(212);
pub const SILTGILL: CardId = CardId(213);
pub const SILTLORD: CardId = CardId(214);
pub const CLAMLET: CardId = CardId(215);
pub const CLAMVAULT: CardId = CardId(216);
pub const WEIRLET: CardId = CardId(217);
pub const WEIREEL: CardId = CardId(218);
pub const COALPIP: CardId = CardId(219);
pub const COALBRUTE: CardId = CardId(220);
pub const FLUELING: CardId = CardId(221);
pub const FLUESTACK: CardId = CardId(222);
pub const SPORELING: CardId = CardId(223);
pub const SPORECAP: CardId = CardId(224);
pub const SPORETHRONE: CardId = CardId(225);
pub const FERNSTALKER: CardId = CardId(226);
pub const GALVIT: CardId = CardId(227);
pub const GALVANOX: CardId = CardId(228);
pub const COILET: CardId = CardId(229);
pub const COILSERPENT: CardId = CardId(230);
pub const MUFFLING_MOSS: CardId = CardId(231);
pub const SURVEYORS_LENS: CardId = CardId(232);
pub const BACKFILL_CART: CardId = CardId(233);
pub const SIFTING_TRAY: CardId = CardId(234);
pub const SIPHON_CORD: CardId = CardId(235);
pub const SALVAGE_WINCH: CardId = CardId(236);
pub const PIT_PROP: CardId = CardId(237);
pub const SEALSTONE_SLAB: CardId = CardId(238);
pub const ACHE_THREAD: CardId = CardId(239);
pub const DIGGERS_HAVERSACK: CardId = CardId(240);
pub const FAULTLINE_ENERGY: CardId = CardId(241);
pub const STILLWATER_ENERGY: CardId = CardId(242);
pub const LODESTAR_ENERGY: CardId = CardId(243);

/// The promo cards, in campaign order: one for the first win against each
/// rival, the last for the champion. They never come from packs.
pub const PROMOS: [CardId; 7] = [
    THISTLEWICK,
    BRINEMOTH,
    KILNFOX,
    SQUALLKITE,
    SLATEBROW,
    MOONMOTH,
    HEXCREST,
];

/// A promo card: earned in the campaign, never found in a pack.
pub fn is_promo(id: CardId) -> bool {
    PROMOS.contains(&id)
}

/// A Holo Rare: a Rare Hexon, of any stage (the 14 Awaken 2s today; Rare
/// Basics from Crossroads on), found in a pack's upgraded Rare slot (see
/// `sixfold_meta::booster`). Promos are not.
pub fn is_holo(id: CardId) -> bool {
    let c = crate::card::card(id);
    c.rarity == Rare && matches!(c.kind, CardKind::Creature(_)) && !is_promo(id)
}

/// Every card id in the set, in registry order (for card lists in the UI).
pub fn ids() -> impl Iterator<Item = CardId> {
    (0..CARDS.len() as u16).map(CardId)
}

/// A set of cards. Card ids are append-only save positions, so a set is a
/// contiguous run of ids starting at its entry in [`SET_STARTS`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetId {
    Base,
    Crossroads,
    DeepSeals,
}

/// The id of the first Crossroads card: the end of the base set, the 1.15
/// quick wins included. Append-only, like every card id.
const CROSSROADS_START: u16 = 118;

/// The id of the first Deep Seals card: after Crossroads' 64
/// (`docs/SET_DESIGN.md` §5), so both ranges are reserved before their cards land.
const DEEP_SEALS_START: u16 = CROSSROADS_START + 64;

const SET_STARTS: &[(SetId, u16)] = &[
    (SetId::Base, 0),
    (SetId::Crossroads, CROSSROADS_START),
    (SetId::DeepSeals, DEEP_SEALS_START),
];

/// The set a card belongs to. Ids past the registry (the testkit's fixtures)
/// belong to the first.
pub fn set_of(id: CardId) -> SetId {
    if usize::from(id.0) >= CARDS.len() {
        return SetId::Base;
    }
    SET_STARTS
        .iter()
        .take_while(|(_, start)| *start <= id.0)
        .last()
        .map_or(SET_STARTS[0].0, |(set, _)| *set)
}

/// Whether a player can come across this card. Every set's pack has shipped,
/// so every card is; a set added as data only is held back here until its own
/// ships. Where a released card is sold, and from when, is `sixfold-meta`'s
/// to say.
pub fn is_released(_id: CardId) -> bool {
    true
}

/// Every card id in one set, in registry order.
pub fn ids_in(set: SetId) -> impl Iterator<Item = CardId> {
    ids().filter(move |&id| set_of(id) == set)
}

/// The basic energy card of a colour (`None` for Colorless).
pub fn basic_energy(color: crate::Color) -> Option<CardId> {
    ids().find(|&id| matches!(CARDS[id.0 as usize].kind, CardKind::Energy(EnergyCard::Basic(c)) if c == color))
}

const fn creature(name: &'static str, rarity: Rarity, c: Creature) -> CardDef {
    CardDef {
        limit_one: false,
        name,
        rarity,
        kind: CardKind::Creature(c),
    }
}

/// A Sleeper: a legendary Rare Basic, one per deck (R-DECK-04).
const fn sleeper(name: &'static str, c: Creature) -> CardDef {
    CardDef {
        limit_one: true,
        ..creature(name, Rare, c)
    }
}

/// A seal shard: a Gear card played as a Basic (`CardKind::GearBasic`).
const fn seal_shard(name: &'static str, c: Creature) -> CardDef {
    CardDef {
        limit_one: false,
        name,
        rarity: Uncommon,
        kind: CardKind::GearBasic(c),
    }
}

const fn gear(
    name: &'static str,
    rarity: Rarity,
    text: &'static str,
    effects: &'static [crate::Effect],
) -> CardDef {
    CardDef {
        limit_one: false,
        name,
        rarity,
        kind: CardKind::Gear(Gear { text, effects }),
    }
}

const fn atk(
    name: &'static str,
    text: &'static str,
    cost: &'static [crate::Color],
    damage: u16,
    effects: &'static [crate::Effect],
) -> Attack {
    Attack {
        name,
        text,
        cost,
        damage,
        effects,
    }
}

const fn energy(name: &'static str, rarity: Rarity, e: EnergyCard) -> CardDef {
    CardDef {
        limit_one: false,
        name,
        rarity,
        kind: CardKind::Energy(e),
    }
}

#[rustfmt::skip]
pub static CARDS: &[CardDef] = &[
    // ----- Ember Rush: Fire line (Basic -> Stage 1 -> Stage 2) -----
    creature("Cindrel", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 50, color: Fire,
        weakness: Some(Water), resistance: None, retreat_cost: 1,
        attacks: &[
            Attack { name: "Ember Flick", text: "Flip a coin. If heads, this attack does 10 more damage.",
                     cost: &[Fire], damage: 10, effects: &[AddPerHeads { coins: 1, per: 10 }] },
            Attack { name: "Cinder Dash", text: "", cost: &[Fire, Colorless], damage: 20, effects: &[] },
        ],
        power: None,
    }),
    creature("Flarrow", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Cindrel"), hp: 70, color: Fire,
        weakness: Some(Water), resistance: None, retreat_cost: 1,
        attacks: &[
            Attack { name: "Heat Haze",
                     text: "During your opponent's next turn, the defending Hexon must flip heads to attack.",
                     cost: &[Fire], damage: 10,
                     effects: &[Place { placed: Placed::Accuracy, coin: false }] },
            Attack { name: "Flare Dive", text: "This Hexon does 10 damage to itself.",
                     cost: &[Fire, Colorless], damage: 40, effects: &[Recoil(10)] },
        ],
        power: None,
    }),
    creature("Pyrequill", Rare, Creature {
        stage: Stage::Stage2, evolves_from: Some("Flarrow"), hp: 100, color: Fire,
        weakness: Some(Water), resistance: None, retreat_cost: 2,
        attacks: &[
            Attack { name: "Spark Rain", text: "Does 10 damage to each of your opponent's Benched Hexons.",
                     cost: &[Fire, Fire], damage: 30,
                     effects: &[BenchDamage { amount: 10, own: false, opponent: true }] },
            Attack { name: "Inferno Plume", text: "Discard 2 Ember energy cards attached to this Hexon.",
                     cost: &[Fire, Fire, Fire, Colorless], damage: 90,
                     effects: &[DiscardEnergy { color: Fire, count: 2 }] },
        ],
        power: Some(Power {
            name: "Kindling Heart",
            text: "Once during your turn, an Ember energy you attach to one of your Ember Hexons doesn't use up your energy attachment for the turn.",
            kind: PowerKind::FreeAttach(Fire),
        }),
    }),
    // ----- Ember Rush: Fighting -----
    creature("Knollop", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 60, color: Fighting,
        weakness: Some(Grass), resistance: None, retreat_cost: 2,
        attacks: &[
            Attack { name: "Clod Toss", text: "", cost: &[Fighting], damage: 20, effects: &[] },
            Attack { name: "Rumble", text: "Does 10 damage to each Benched Hexon, yours and your opponent's.",
                     cost: &[Fighting, Fighting], damage: 30,
                     effects: &[BenchDamage { amount: 10, own: true, opponent: true }] },
        ],
        power: None,
    }),
    creature("Knollgrim", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Knollop"), hp: 90, color: Fighting,
        weakness: Some(Grass), resistance: None, retreat_cost: 3,
        attacks: &[
            Attack { name: "Granite Guard",
                     text: "During your opponent's next turn, this Hexon takes 20 less damage from attacks.",
                     cost: &[Fighting, Colorless], damage: 20,
                     effects: &[Protect { shield: Shield::Reduce(20), coin: false }] },
            Attack { name: "Berserk Slam", text: "This Hexon is now Confused.",
                     cost: &[Fighting, Fighting, Colorless], damage: 60,
                     effects: &[InflictSelf(Status::Confused)] },
        ],
        power: Some(Power {
            name: "Jagged Crust",
            text: "Whenever your opponent's attack or Gear card damages this Hexon, their Active Hexon takes 10 damage.",
            kind: PowerKind::Retaliate,
        }),
    }),
    creature("Tusklet", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 50, color: Fighting,
        weakness: Some(Grass), resistance: None, retreat_cost: 1,
        attacks: &[
            Attack { name: "Gore", text: "Flip 2 coins. This attack does 20 damage for each heads.",
                     cost: &[Fighting], damage: 0, effects: &[AddPerHeads { coins: 2, per: 20 }] },
            Attack { name: "Wild Charge", text: "This Hexon does 10 damage to itself.",
                     cost: &[Fighting, Colorless], damage: 30, effects: &[Recoil(10)] },
        ],
        power: None,
    }),
    creature("Gritfang", Uncommon, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 70, color: Fighting,
        weakness: Some(Grass), resistance: None, retreat_cost: 2,
        attacks: &[
            Attack { name: "Psych Up", text: "During your next turn, this Hexon's attack does double damage.",
                     cost: &[Colorless], damage: 10, effects: &[DoubleNextAttack] },
            Attack { name: "Crushing Jaw",
                     text: "The defending Hexon can't retreat during your opponent's next turn.",
                     cost: &[Fighting, Colorless], damage: 30,
                     effects: &[Place { placed: Placed::CantRetreat, coin: false }] },
        ],
        power: None,
    }),
    // ----- Tide Mind: Water line (Basic -> Stage 1 -> Stage 2) -----
    creature("Puddock", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 50, color: Water,
        weakness: Some(Lightning), resistance: None, retreat_cost: 1,
        attacks: &[
            Attack { name: "Bubble Spit", text: "Flip a coin. If heads, the defending Hexon is now Paralyzed.",
                     cost: &[Water], damage: 10,
                     effects: &[Inflict { status: Status::Paralyzed, coin: true }] },
            Attack { name: "Silt Cloud", text: "Your opponent can't play Gear cards during their next turn.",
                     cost: &[Water, Colorless], damage: 10, effects: &[GearLock] },
        ],
        power: None,
    }),
    creature("Brookhorn", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Puddock"), hp: 70, color: Water,
        weakness: Some(Lightning), resistance: None, retreat_cost: 1,
        attacks: &[
            Attack { name: "Whirl",
                     text: "Your opponent switches the defending Hexon with 1 of their Benched Hexons.",
                     cost: &[Water, Colorless], damage: 20,
                     effects: &[SwitchDefender { chooser_is_attacker: false }] },
            Attack { name: "Wave Lash", text: "", cost: &[Water, Water, Colorless], damage: 50, effects: &[] },
        ],
        power: None,
    }),
    creature("Tidemaw", Rare, Creature {
        stage: Stage::Stage2, evolves_from: Some("Brookhorn"), hp: 100, color: Water,
        weakness: Some(Lightning), resistance: Some(Fire), retreat_cost: 3,
        attacks: &[
            Attack { name: "Drench", text: "Discard 1 energy card attached to the defending Hexon.",
                     cost: &[Water, Water, Colorless], damage: 20, effects: &[DiscardDefenderEnergy] },
            Attack { name: "Great Surge",
                     text: "This attack can be used only once while this Hexon stays in play.",
                     cost: &[Water, Water, Water, Colorless], damage: 100, effects: &[OnceWhileInPlay] },
        ],
        power: Some(Power {
            name: "Mending Rain",
            text: "Once during your turn, you may remove 10 damage from your Active Hexon.",
            kind: PowerKind::Activated { effects: &[Heal(10)], once_per_turn: true, settled_only: false },
        }),
    }),
    creature("Shellmote", Uncommon, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 60, color: Water,
        weakness: Some(Lightning), resistance: None, retreat_cost: 2,
        attacks: &[
            Attack { name: "Shell Up",
                     text: "Flip a coin. If heads, prevent all damage done to this Hexon by attacks during your opponent's next turn.",
                     cost: &[Water], damage: 0,
                     effects: &[Protect { shield: Shield::PreventDamage, coin: true }] },
            Attack { name: "Soak Through", text: "The defending Hexon's weakness is now Tide.",
                     cost: &[Water, Water], damage: 20, effects: &[DefenderWeakness(Water)] },
        ],
        power: Some(Power {
            name: "Float Shell",
            text: "While this Hexon is on your Bench, your Active Hexon's retreat cost is 1 less.",
            kind: PowerKind::RetreatReducer,
        }),
    }),
    // ----- Tide Mind: Psychic -----
    creature("Wispun", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 40, color: Psychic,
        weakness: Some(Fighting), resistance: None, retreat_cost: 1,
        attacks: &[
            Attack { name: "Lull", text: "The defending Hexon is now Asleep.",
                     cost: &[Psychic], damage: 0,
                     effects: &[Inflict { status: Status::Asleep, coin: false }] },
            Attack { name: "Hush Chant",
                     text: "Choose 1 of the defending Hexon's attacks. It can't use that attack during your opponent's next turn.",
                     cost: &[Psychic, Colorless], damage: 10, effects: &[DisableAttack] },
        ],
        power: None,
    }),
    creature("Wispelle", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Wispun"), hp: 70, color: Psychic,
        weakness: Some(Fighting), resistance: None, retreat_cost: 1,
        attacks: &[
            Attack { name: "Haunt Fog", text: "The defending Hexon is now Poisoned.",
                     cost: &[Psychic], damage: 10,
                     effects: &[Inflict { status: Status::Poisoned, coin: false }] },
            Attack { name: "Mind Shatter", text: "Flip a coin. If heads, the defending Hexon is now Double-poisoned.",
                     cost: &[Psychic, Psychic, Colorless], damage: 30,
                     effects: &[Inflict { status: Status::DoublePoisoned, coin: true }] },
        ],
        power: None,
    }),
    creature("Glimmox", Uncommon, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 50, color: Psychic,
        weakness: Some(Fighting), resistance: None, retreat_cost: 1,
        attacks: &[
            Attack { name: "Daze Beam", text: "Flip a coin. If heads, the defending Hexon is now Confused.",
                     cost: &[Psychic, Psychic], damage: 20,
                     effects: &[Inflict { status: Status::Confused, coin: true }] },
            Attack { name: "Mirror Gaze", text: "Choose 1 of the defending Hexon's attacks and use it as this attack.",
                     cost: &[Psychic, Colorless, Colorless], damage: 0, effects: &[CopyAttack] },
        ],
        power: Some(Power {
            name: "Mind Needle",
            text: "Once during your turn, if this Hexon was in play when your turn began, you may do 10 damage to 1 of your opponent's Hexons.",
            kind: PowerKind::Activated { effects: &[Snipe(10)], once_per_turn: true, settled_only: true },
        }),
    }),
    // ----- Shared -----
    creature("Scampit", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 40, color: Colorless,
        weakness: None, resistance: Some(Psychic), retreat_cost: 0,
        attacks: &[Attack { name: "Nibble", text: "", cost: &[Colorless], damage: 10, effects: &[] }],
        power: Some(Power {
            name: "Forage",
            text: "Once during your turn, if this Hexon was in play when your turn began, you may draw a card.",
            kind: PowerKind::Activated { effects: &[Draw(1)], once_per_turn: true, settled_only: true },
        }),
    }),
    // ----- Gear -----
    gear("Trail Compass", Uncommon,
            "Search your deck for a Basic Hexon card, put it into your hand, then shuffle your deck.",
            &[Search(Find::Basic)]),
    gear("Lucky Satchel", Uncommon, "Draw 2 cards.", &[Draw(2)]),
    gear("Moss Poultice", Common, "Remove 30 damage from your Active Hexon.", &[Heal(30)]),
    gear("Clearwater Vial", Common, "Your Active Hexon recovers from all conditions.", &[Cure { both: false }]),
    gear("Relay Baton", Common, "Switch your Active Hexon with 1 of your Benched Hexons.", &[SwitchSelf]),
    gear("Snare Hook", Rare,
            "Choose 1 of your opponent's Benched Hexons and switch it with their Active Hexon.",
            &[SwitchDefender { chooser_is_attacker: true }]),
    gear("Drain Brush", Rare, "Discard 1 energy card attached to your opponent's Active Hexon.",
            &[DiscardDefenderEnergy]),
    gear("Spike Charm", Uncommon, "Attach to your Active Hexon. Its attacks do 10 more damage this turn.",
            &[AttachPlus10]),
    gear("Bark Shield", Uncommon,
            "Attach to 1 of your Hexons. It takes 20 less damage from attacks until the end of your opponent's next turn.",
            &[AttachMinus20]),
    gear("Recall Horn", Uncommon, "Put a Hexon card from your discard pile into your hand.",
            &[Recover(Find::Creature)]),
    gear("Bloom Seed", Rare,
            "Put an Awaken 2 Hexon card from your hand onto the matching Basic Hexon in play. The Basic must have been in play since the start of your turn.",
            &[StageSkip]),
    gear("Unwind Spray", Rare,
            "Your opponent's awakened Active Hexon returns to its previous stage. Put the top card into your opponent's hand.",
            &[Devolve]),
    // ----- Energy -----
    energy("Grass Energy", Rarity::Energy, EnergyCard::Basic(Grass)),
    energy("Fire Energy", Rarity::Energy, EnergyCard::Basic(Fire)),
    energy("Water Energy", Rarity::Energy, EnergyCard::Basic(Water)),
    energy("Lightning Energy", Rarity::Energy, EnergyCard::Basic(Lightning)),
    energy("Fighting Energy", Rarity::Energy, EnergyCard::Basic(Fighting)),
    energy("Psychic Energy", Rarity::Energy, EnergyCard::Basic(Psychic)),
    energy("Twofold Energy", Rare, EnergyCard::DoubleColorless),
    // ===== 0.4.0 expansion: appended only, ids are save positions =====
    // ----- Grass: healing, poison, energy from the deck -----
    creature("Sprigget", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 50, color: Grass,
        weakness: Some(Fire), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Leaf Nick", "", &[Grass], 10, &[]),
            atk("Root Call", "Search your deck for a Grove energy card and attach it to this Hexon, then shuffle your deck.",
                &[Grass], 0, &[AttachFromDeck(Grass)]),
        ],
        power: None,
    }),
    creature("Thornbuck", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Sprigget"), hp: 80, color: Grass,
        weakness: Some(Fire), resistance: None, retreat_cost: 2,
        attacks: &[
            atk("Barb Volley", "Flip a coin. If heads, the defending Hexon is now Poisoned.",
                &[Grass, Colorless], 20, &[Inflict { status: Status::Poisoned, coin: true }]),
            atk("Antler Rake", "", &[Grass, Grass, Colorless], 50, &[]),
        ],
        power: None,
    }),
    creature("Elderhart", Rare, Creature {
        stage: Stage::Stage2, evolves_from: Some("Thornbuck"), hp: 100, color: Grass,
        weakness: Some(Fire), resistance: None, retreat_cost: 3,
        attacks: &[
            atk("Grove Crush", "Remove 20 damage from this Hexon.",
                &[Grass, Grass, Grass, Colorless], 60, &[Heal(20)]),
        ],
        power: Some(Power {
            name: "Verdant Pulse",
            text: "Once during your turn, you may remove 10 damage from each of your Hexons.",
            kind: PowerKind::Activated { effects: &[HealAll(10)], once_per_turn: true, settled_only: false },
        }),
    }),
    creature("Mirebud", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 40, color: Grass,
        weakness: Some(Fire), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Mire Spore", "The defending Hexon is now Poisoned.",
                &[Grass], 0, &[Inflict { status: Status::Poisoned, coin: false }]),
            atk("Sap Spit", "", &[Grass, Colorless], 20, &[]),
        ],
        power: None,
    }),
    creature("Bogblossom", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Mirebud"), hp: 70, color: Grass,
        weakness: Some(Fire), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Numbing Pollen", "Flip a coin. If heads, the defending Hexon is now Paralyzed.",
                &[Grass, Colorless], 10, &[Inflict { status: Status::Paralyzed, coin: true }]),
            atk("Rot Cloud", "The defending Hexon is now Poisoned.",
                &[Grass, Grass], 20, &[Inflict { status: Status::Poisoned, coin: false }]),
        ],
        power: None,
    }),
    creature("Bogcrown", Rare, Creature {
        stage: Stage::Stage2, evolves_from: Some("Bogblossom"), hp: 100, color: Grass,
        weakness: Some(Fire), resistance: None, retreat_cost: 2,
        attacks: &[
            atk("Choking Bloom", "The defending Hexon is now Double-poisoned.",
                &[Grass, Grass], 20, &[Inflict { status: Status::DoublePoisoned, coin: false }]),
            atk("Drain Root", "Remove 30 damage from this Hexon.",
                &[Grass, Grass, Colorless], 40, &[Heal(30)]),
        ],
        power: None,
    }),
    creature("Pollenpup", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 50, color: Grass,
        weakness: Some(Fire), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Snuffle", "", &[Colorless], 10, &[]),
            atk("Petal Toss", "", &[Grass, Colorless], 20, &[]),
        ],
        power: None,
    }),
    creature("Honeymane", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Pollenpup"), hp: 80, color: Grass,
        weakness: Some(Fire), resistance: None, retreat_cost: 2,
        attacks: &[
            atk("Nectar Share", "Remove 20 damage from each of your Hexons.",
                &[Grass], 0, &[HealAll(20)]),
            atk("Mane Lash", "", &[Grass, Grass, Colorless], 50, &[]),
        ],
        power: None,
    }),
    creature("Briarhog", Uncommon, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 70, color: Grass,
        weakness: Some(Fire), resistance: None, retreat_cost: 2,
        attacks: &[
            atk("Curl Roll", "", &[Grass], 10, &[]),
            atk("Thorn Barrage", "", &[Grass, Grass, Colorless], 40, &[]),
        ],
        power: Some(Power {
            name: "Prickly Hide",
            text: "Whenever your opponent's attack or Gear card damages this Hexon, their Active Hexon takes 10 damage.",
            kind: PowerKind::Retaliate,
        }),
    }),
    creature("Fernwhisk", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 40, color: Grass,
        weakness: Some(Fire), resistance: None, retreat_cost: 0,
        attacks: &[
            atk("Fan Breeze", "Switch this Hexon with 1 of your Benched Hexons.",
                &[Grass], 10, &[SwitchSelf]),
            atk("Seed Shot", "", &[Grass, Colorless], 20, &[]),
        ],
        power: None,
    }),
    // ----- Fire: burst damage, energy discard -----
    creature("Ashpaw", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 50, color: Fire,
        weakness: Some(Water), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Hot Swipe", "", &[Fire], 10, &[]),
            atk("Flame Pounce", "Discard 1 Ember energy card attached to this Hexon.",
                &[Fire, Colorless], 30, &[DiscardEnergy { color: Fire, count: 1 }]),
        ],
        power: None,
    }),
    creature("Blazelynx", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Ashpaw"), hp: 80, color: Fire,
        weakness: Some(Water), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Ember Claw", "", &[Fire, Colorless], 30, &[]),
            atk("Blaze Rush", "Discard 1 Ember energy card attached to this Hexon.",
                &[Fire, Fire, Colorless], 60, &[DiscardEnergy { color: Fire, count: 1 }]),
        ],
        power: None,
    }),
    creature("Solarlynx", Rare, Creature {
        stage: Stage::Stage2, evolves_from: Some("Blazelynx"), hp: 110, color: Fire,
        weakness: Some(Water), resistance: None, retreat_cost: 2,
        attacks: &[
            atk("Searing Mane", "", &[Fire, Fire], 40, &[]),
            atk("Supernova Leap", "Discard all energy attached to this Hexon.",
                &[Fire, Fire, Fire, Colorless], 120, &[DiscardAllEnergy]),
        ],
        power: None,
    }),
    creature("Kilnback", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 60, color: Fire,
        weakness: Some(Water), resistance: None, retreat_cost: 2,
        attacks: &[
            atk("Coal Toss", "", &[Fire], 10, &[]),
            atk("Kiln Slam", "", &[Fire, Fire, Colorless], 40, &[]),
        ],
        power: None,
    }),
    creature("Furnaceback", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Kilnback"), hp: 90, color: Fire,
        weakness: Some(Water), resistance: None, retreat_cost: 3,
        attacks: &[
            atk("Stoke", "Search your deck for an Ember energy card and attach it to this Hexon, then shuffle your deck.",
                &[Fire], 10, &[AttachFromDeck(Fire)]),
            atk("Magma Wave", "Discard 2 Ember energy cards attached to this Hexon.",
                &[Fire, Fire, Fire, Colorless], 80, &[DiscardEnergy { color: Fire, count: 2 }]),
        ],
        power: None,
    }),
    creature("Waxwick", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 40, color: Fire,
        weakness: Some(Water), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Wick Flare", "Flip a coin. If heads, this attack does 20 more damage.",
                &[Fire], 10, &[AddPerHeads { coins: 1, per: 20 }]),
        ],
        power: None,
    }),
    creature("Cinderhorn", Uncommon, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 70, color: Fire,
        weakness: Some(Water), resistance: None, retreat_cost: 2,
        attacks: &[
            atk("Horn Heat", "", &[Fire, Colorless], 30, &[]),
            atk("Burning Charge", "This Hexon does 20 damage to itself.",
                &[Fire, Fire, Colorless], 60, &[Recoil(20)]),
        ],
        power: None,
    }),
    // ----- Water: control, energy removal, switching -----
    creature("Rillet", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 50, color: Water,
        weakness: Some(Lightning), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Spray Flick", "", &[Water], 10, &[]),
            atk("Silt Swipe", "Discard 1 energy card attached to the defending Hexon.",
                &[Water, Water], 10, &[DiscardDefenderEnergy]),
        ],
        power: None,
    }),
    creature("Streamfin", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Rillet"), hp: 80, color: Water,
        weakness: Some(Lightning), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Fin Slice", "", &[Water, Colorless], 30, &[]),
            atk("Tidal Pull", "Switch the defending Hexon with 1 of your opponent's Benched Hexons, chosen by you.",
                &[Water, Water, Colorless], 40, &[SwitchDefender { chooser_is_attacker: true }]),
        ],
        power: None,
    }),
    creature("Gulfwyrm", Rare, Creature {
        stage: Stage::Stage2, evolves_from: Some("Streamfin"), hp: 120, color: Water,
        weakness: Some(Lightning), resistance: Some(Fire), retreat_cost: 3,
        attacks: &[
            atk("Frost Lock", "Flip a coin. If heads, the defending Hexon can't attack during your opponent's next turn.",
                &[Water, Water], 30, &[Place { placed: Placed::CantAttack, coin: true }]),
            atk("Gulf Crash", "Discard 1 energy card attached to the defending Hexon.",
                &[Water, Water, Water, Colorless], 70, &[DiscardDefenderEnergy]),
        ],
        power: None,
    }),
    creature("Kelpup", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 60, color: Water,
        weakness: Some(Lightning), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Brine Bite", "", &[Water], 10, &[]),
            atk("Seaweed Wrap", "The defending Hexon can't retreat during your opponent's next turn.",
                &[Water, Colorless], 20, &[Place { placed: Placed::CantRetreat, coin: false }]),
        ],
        power: None,
    }),
    creature("Kelpwarden", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Kelpup"), hp: 90, color: Water,
        weakness: Some(Lightning), resistance: None, retreat_cost: 2,
        attacks: &[
            atk("Tide Gift", "Search your deck for a Tide energy card and attach it to this Hexon, then shuffle your deck.",
                &[Water], 10, &[AttachFromDeck(Water)]),
            atk("Crushing Current", "", &[Water, Water, Colorless], 50, &[]),
        ],
        power: None,
    }),
    creature("Frosteel", Uncommon, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 60, color: Water,
        weakness: Some(Lightning), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Rime Shard", "Flip a coin. If heads, the defending Hexon is now Paralyzed.",
                &[Water, Colorless], 20, &[Inflict { status: Status::Paralyzed, coin: true }]),
            atk("Cold Bite", "", &[Water, Water, Colorless], 40, &[]),
        ],
        power: None,
    }),
    // ----- Lightning: coin bursts, paralysis, bench snipes -----
    creature("Sparkit", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 50, color: Lightning,
        weakness: Some(Fighting), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Static Nip", "Flip a coin. If heads, the defending Hexon is now Paralyzed.",
                &[Lightning], 10, &[Inflict { status: Status::Paralyzed, coin: true }]),
            atk("Jolt Dash", "This Hexon does 10 damage to itself.",
                &[Lightning, Colorless], 30, &[Recoil(10)]),
        ],
        power: None,
    }),
    creature("Arcfang", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Sparkit"), hp: 80, color: Lightning,
        weakness: None, resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Arc Bite", "Flip a coin. If heads, the defending Hexon is now Paralyzed.",
                &[Lightning, Colorless], 20, &[Inflict { status: Status::Paralyzed, coin: true }]),
            atk("Chain Spark", "Does 10 damage to each of your opponent's Benched Hexons.",
                &[Lightning, Lightning, Colorless], 40, &[BenchDamage { amount: 10, own: false, opponent: true }]),
        ],
        power: None,
    }),
    creature("Fulgurex", Rare, Creature {
        stage: Stage::Stage2, evolves_from: Some("Arcfang"), hp: 100, color: Lightning,
        weakness: Some(Fighting), resistance: None, retreat_cost: 2,
        attacks: &[
            atk("Forked Bolt", "Does 20 damage to 1 of your opponent's Hexons.",
                &[Lightning, Lightning], 40, &[Snipe(20)]),
            atk("Storm Barrage", "Flip 4 coins. This attack does 30 damage for each heads.",
                &[Lightning, Lightning, Lightning, Colorless], 0, &[AddPerHeads { coins: 4, per: 30 }]),
        ],
        power: None,
    }),
    creature("Buzzlet", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 50, color: Lightning,
        weakness: Some(Fighting), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Buzz", "", &[Colorless], 10, &[]),
            atk("Shock Wing", "", &[Lightning, Colorless], 20, &[]),
        ],
        power: None,
    }),
    creature("Hivevolt", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Buzzlet"), hp: 80, color: Lightning,
        weakness: Some(Fighting), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Swarm Shock", "Flip 3 coins. This attack does 10 more damage for each heads.",
                &[Lightning, Colorless], 10, &[AddPerHeads { coins: 3, per: 10 }]),
            atk("Static Field", "Flip a coin. If heads, the defending Hexon is now Paralyzed.",
                &[Lightning, Lightning, Colorless], 40, &[Inflict { status: Status::Paralyzed, coin: true }]),
        ],
        power: None,
    }),
    creature("Ohmlet", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 60, color: Lightning,
        weakness: Some(Water), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Tiny Arc", "Does 10 damage to 1 of your opponent's Hexons.",
                &[Lightning], 0, &[Snipe(10)]),
            atk("Hum Pulse", "", &[Lightning, Colorless], 20, &[]),
        ],
        power: None,
    }),
    creature("Ohmrunner", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Ohmlet"), hp: 80, color: Lightning,
        weakness: Some(Water), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Live Current", "Search your deck for a Storm energy card and attach it to this Hexon, then shuffle your deck.",
                &[Lightning], 10, &[AttachFromDeck(Lightning)]),
            atk("Rail Shot", "Does 20 damage to 1 of your opponent's Hexons.",
                &[Lightning, Lightning, Colorless], 40, &[Snipe(20)]),
        ],
        power: None,
    }),
    creature("Stormox", Uncommon, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 70, color: Lightning,
        weakness: Some(Fighting), resistance: None, retreat_cost: 2,
        attacks: &[
            atk("Charged Horn", "", &[Lightning, Colorless], 30, &[]),
            atk("Overload", "This Hexon does 20 damage to itself.",
                &[Lightning, Lightning, Colorless], 60, &[Recoil(20)]),
        ],
        power: None,
    }),
    creature("Zippet", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 40, color: Lightning,
        weakness: Some(Fighting), resistance: None, retreat_cost: 0,
        attacks: &[
            atk("Flicker", "", &[Lightning], 10, &[]),
            atk("Static Hop", "Switch this Hexon with 1 of your Benched Hexons.",
                &[Lightning, Colorless], 20, &[SwitchSelf]),
        ],
        power: None,
    }),
    creature("Flashfin", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 60, color: Lightning,
        weakness: Some(Fighting), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Shock Bite", "", &[Lightning], 10, &[]),
            atk("Flash Burst", "Flip a coin. If heads, this attack does 20 more damage.",
                &[Lightning, Lightning, Colorless], 40, &[AddPerHeads { coins: 1, per: 20 }]),
        ],
        power: None,
    }),
    // ----- Fighting: heavy hits that grow with damage, resistance -----
    creature("Knollossus", Rare, Creature {
        stage: Stage::Stage2, evolves_from: Some("Knollgrim"), hp: 120, color: Fighting,
        weakness: Some(Grass), resistance: Some(Lightning), retreat_cost: 4,
        attacks: &[
            atk("Quake Stomp", "Does 10 damage to each Benched Hexon, yours and your opponent's.",
                &[Fighting, Fighting], 40, &[BenchDamage { amount: 10, own: true, opponent: true }]),
            atk("Mountain Fall", "This attack does 10 more damage for each 10 damage on this Hexon.",
                &[Fighting, Fighting, Fighting, Colorless], 80, &[AddPerDamage { per: 10, own: true }]),
        ],
        power: None,
    }),
    creature("Brawlet", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 60, color: Fighting,
        weakness: Some(Grass), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Knuckle Tap", "", &[Fighting], 10, &[]),
            atk("Grudge Punch", "This attack does 10 more damage for each 10 damage on this Hexon.",
                &[Fighting, Colorless], 20, &[AddPerDamage { per: 10, own: true }]),
        ],
        power: None,
    }),
    creature("Ironbrawl", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Brawlet"), hp: 80, color: Fighting,
        weakness: Some(Grass), resistance: None, retreat_cost: 2,
        attacks: &[
            atk("Counterblow", "This attack does 10 more damage for each 10 damage on this Hexon.",
                &[Fighting, Colorless], 30, &[AddPerDamage { per: 10, own: true }]),
            atk("Haymaker", "", &[Fighting, Fighting, Colorless], 50, &[]),
        ],
        power: None,
    }),
    creature("Shalepup", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 50, color: Fighting,
        weakness: Some(Grass), resistance: Some(Lightning), retreat_cost: 1,
        attacks: &[
            atk("Gravel Kick", "Flip a coin. If heads, this attack does 10 more damage.",
                &[Fighting], 10, &[AddPerHeads { coins: 1, per: 10 }]),
            atk("Rock Hurl", "", &[Fighting, Fighting], 30, &[]),
        ],
        power: None,
    }),
    creature("Shalehound", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Shalepup"), hp: 80, color: Fighting,
        weakness: Some(Grass), resistance: None, retreat_cost: 2,
        attacks: &[
            atk("Stone Fang", "", &[Fighting, Colorless], 30, &[]),
            atk("Crag Rush", "The defending Hexon can't retreat during your opponent's next turn.",
                &[Fighting, Fighting, Colorless], 50, &[Place { placed: Placed::CantRetreat, coin: false }]),
        ],
        power: None,
    }),
    creature("Cragmastiff", Rare, Creature {
        stage: Stage::Stage2, evolves_from: Some("Shalehound"), hp: 110, color: Fighting,
        weakness: Some(Grass), resistance: None, retreat_cost: 3,
        attacks: &[
            atk("Tremor Bite", "During your opponent's next turn, the defending Hexon's attacks do 20 less damage.",
                &[Fighting, Colorless], 30, &[Place { placed: Placed::Weaken(20), coin: false }]),
            atk("Earthsplitter", "Discard 1 Stone energy card attached to this Hexon.",
                &[Fighting, Fighting, Fighting, Colorless], 80, &[DiscardEnergy { color: Fighting, count: 1 }]),
        ],
        power: None,
    }),
    creature("Bouldergut", Uncommon, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 80, color: Fighting,
        weakness: Some(Grass), resistance: None, retreat_cost: 3,
        attacks: &[
            atk("Heavy Lean", "", &[Fighting, Colorless], 20, &[]),
            atk("Boulder Drop", "", &[Fighting, Fighting, Colorless, Colorless], 50, &[]),
        ],
        power: None,
    }),
    // ----- Psychic: sleep, confusion, finishing the weakened -----
    creature("Wraithelle", Rare, Creature {
        stage: Stage::Stage2, evolves_from: Some("Wispelle"), hp: 100, color: Psychic,
        weakness: Some(Fighting), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Nightmare Veil", "The defending Hexon is now Asleep and Poisoned.",
                &[Psychic, Psychic], 20, &[Inflict { status: Status::Asleep, coin: false }, Inflict { status: Status::Poisoned, coin: false }]),
            atk("Soul Siphon", "Remove 20 damage from this Hexon.",
                &[Psychic, Psychic, Colorless], 50, &[Heal(20)]),
        ],
        power: None,
    }),
    creature("Dozel", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 60, color: Psychic,
        weakness: Some(Psychic), resistance: Some(Fighting), retreat_cost: 2,
        attacks: &[
            atk("Drowse Gaze", "Flip a coin. If heads, the defending Hexon is now Asleep.",
                &[Psychic], 10, &[Inflict { status: Status::Asleep, coin: true }]),
            atk("Dream Ram", "", &[Psychic, Colorless], 20, &[]),
        ],
        power: None,
    }),
    creature("Somnitar", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Dozel"), hp: 90, color: Psychic,
        weakness: Some(Psychic), resistance: None, retreat_cost: 2,
        attacks: &[
            atk("Lullaby Wave", "The defending Hexon is now Asleep.",
                &[Psychic, Colorless], 20, &[Inflict { status: Status::Asleep, coin: false }]),
            atk("Mind Press", "", &[Psychic, Psychic, Colorless], 50, &[]),
        ],
        power: None,
    }),
    creature("Hexlet", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 50, color: Psychic,
        weakness: None, resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Small Hex", "Flip a coin. If heads, the defending Hexon is now Confused.",
                &[Psychic], 10, &[Inflict { status: Status::Confused, coin: true }]),
            atk("Jinx", "During your opponent's next turn, the defending Hexon must flip heads to attack.",
                &[Psychic, Colorless], 10, &[Place { placed: Placed::Accuracy, coin: false }]),
        ],
        power: None,
    }),
    creature("Hexmage", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Hexlet"), hp: 80, color: Psychic,
        weakness: Some(Psychic), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Mind Twist", "The defending Hexon is now Confused.",
                &[Psychic, Colorless], 20, &[Inflict { status: Status::Confused, coin: false }]),
            atk("Spite Bolt", "This attack does 10 more damage for each 10 damage on the defending Hexon.",
                &[Psychic, Psychic, Colorless], 40, &[AddPerDamage { per: 10, own: false }]),
        ],
        power: None,
    }),
    creature("Hexarch", Rare, Creature {
        stage: Stage::Stage2, evolves_from: Some("Hexmage"), hp: 100, color: Psychic,
        weakness: Some(Psychic), resistance: None, retreat_cost: 2,
        attacks: &[
            atk("Grand Hex", "This attack does 10 more damage for each 10 damage on the defending Hexon.",
                &[Psychic, Psychic, Psychic, Colorless], 60, &[AddPerDamage { per: 10, own: false }]),
        ],
        power: Some(Power {
            name: "Bewilder",
            text: "Once during your turn, if this Hexon was in play when your turn began, you may flip a coin. If heads, your opponent's Active Hexon is now Confused.",
            kind: PowerKind::Activated { effects: &[Inflict { status: Status::Confused, coin: true }], once_per_turn: true, settled_only: true },
        }),
    }),
    creature("Gloamowl", Uncommon, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 50, color: Psychic,
        weakness: Some(Psychic), resistance: Some(Fighting), retreat_cost: 0,
        attacks: &[
            atk("Dusk Stare", "Flip a coin. If heads, the defending Hexon is now Asleep.",
                &[Psychic], 10, &[Inflict { status: Status::Asleep, coin: true }]),
            atk("Shadow Swoop", "", &[Psychic, Colorless, Colorless], 30, &[]),
        ],
        power: None,
    }),
    // ----- Colorless: utility, draw, switching -----
    creature("Burrowbit", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 50, color: Colorless,
        weakness: Some(Fighting), resistance: Some(Grass), retreat_cost: 1,
        attacks: &[
            atk("Rummage", "Draw a card.", &[Colorless], 10, &[Draw(1)]),
            atk("Bowl Over", "", &[Colorless, Colorless], 20, &[]),
        ],
        power: None,
    }),
    creature("Warrenbuck", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Burrowbit"), hp: 70, color: Colorless,
        weakness: Some(Fighting), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Thump", "", &[Colorless, Colorless], 30, &[]),
            atk("Burrow Dash", "Switch this Hexon with 1 of your Benched Hexons.",
                &[Colorless, Colorless, Colorless], 40, &[SwitchSelf]),
        ],
        power: None,
    }),
    creature("Warrenking", Rare, Creature {
        stage: Stage::Stage2, evolves_from: Some("Warrenbuck"), hp: 100, color: Colorless,
        weakness: Some(Fighting), resistance: None, retreat_cost: 2,
        attacks: &[
            atk("Stampede", "", &[Colorless, Colorless, Colorless], 50, &[]),
            atk("Warren Quake", "", &[Colorless, Colorless, Colorless, Colorless], 80, &[]),
        ],
        power: Some(Power {
            name: "Warren Welcome",
            text: "When you play this Hexon from your hand to awaken a Hexon, draw 2 cards. This doesn't happen if a Gear card puts it into play.",
            kind: PowerKind::OnPlay(&[Draw(2)]),
        }),
    }),
    creature("Pecklet", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 40, color: Colorless,
        weakness: Some(Lightning), resistance: Some(Fighting), retreat_cost: 0,
        attacks: &[
            atk("Beak Jab", "", &[Colorless], 10, &[]),
            atk("Gust Flap", "Your opponent switches the defending Hexon with 1 of their Benched Hexons.",
                &[Colorless, Colorless], 10, &[SwitchDefender { chooser_is_attacker: false }]),
        ],
        power: None,
    }),
    creature("Galeheron", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Pecklet"), hp: 70, color: Colorless,
        weakness: Some(Lightning), resistance: Some(Fighting), retreat_cost: 1,
        attacks: &[
            atk("Wing Cutter", "Flip a coin. If heads, this attack does 20 more damage.",
                &[Colorless, Colorless], 20, &[AddPerHeads { coins: 1, per: 20 }]),
            atk("Spiral Gale", "Switch the defending Hexon with 1 of your opponent's Benched Hexons, chosen by you.",
                &[Colorless, Colorless, Colorless], 30, &[SwitchDefender { chooser_is_attacker: true }]),
        ],
        power: None,
    }),
    creature("Echopup", Uncommon, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 50, color: Colorless,
        weakness: Some(Fighting), resistance: Some(Psychic), retreat_cost: 1,
        attacks: &[
            atk("Yip", "", &[Colorless], 10, &[]),
            atk("Echo Back", "Choose 1 of the defending Hexon's attacks and use it as this attack.",
                &[Colorless, Colorless, Colorless], 0, &[CopyAttack]),
        ],
        power: None,
    }),
    creature("Haulox", Uncommon, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 80, color: Colorless,
        weakness: Some(Fighting), resistance: None, retreat_cost: 3,
        attacks: &[
            atk("Shoulder Shove", "During your opponent's next turn, this Hexon takes 20 less damage from attacks.",
                &[Colorless, Colorless], 20, &[Protect { shield: Shield::Reduce(20), coin: false }]),
            atk("Heavy Trample", "", &[Colorless, Colorless, Colorless, Colorless], 50, &[]),
        ],
        power: None,
    }),
    creature("Pocketmouse", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 40, color: Colorless,
        weakness: Some(Fighting), resistance: Some(Psychic), retreat_cost: 0,
        attacks: &[atk("Crumb Nip", "", &[Colorless], 10, &[])],
        power: Some(Power {
            name: "Scurry",
            text: "While this Hexon is on your Bench, your Active Hexon's retreat cost is 1 less.",
            kind: PowerKind::RetreatReducer,
        }),
    }),
    creature("Mendlark", Uncommon, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 50, color: Colorless,
        weakness: Some(Lightning), resistance: Some(Fighting), retreat_cost: 1,
        attacks: &[
            atk("Mending Chirp", "Remove 20 damage from this Hexon.", &[Colorless], 10, &[Heal(20)]),
            atk("Restful Tune", "Remove all conditions from both Active Hexons.",
                &[Colorless, Colorless], 20, &[Cure { both: true }]),
        ],
        power: None,
    }),
    // ----- Gear -----
    gear("Dowsing Rod", Common,
            "Search your deck for a basic energy card, put it into your hand, then shuffle your deck.",
            &[Search(Find::BasicEnergy)]),
    gear("Field Guide", Uncommon,
            "Search your deck for a Hexon card, put it into your hand, then shuffle your deck.",
            &[Search(Find::Creature)]),
    gear("Ash Sifter", Common, "Put a basic energy card from your discard pile into your hand.",
            &[Recover(Find::BasicEnergy)]),
    gear("Scrap Ledger", Uncommon, "Put a Gear card from your discard pile into your hand.",
            &[Recover(Find::Gear)]),
    gear("Clean Slate", Rare, "Discard your hand, then draw 7 cards.", &[DiscardHand, Draw(7)]),
    gear("Grove Balm", Uncommon, "Remove 20 damage from each of your Hexons.", &[HealAll(20)]),
    gear("Charge Coil", Rare,
            "Search your deck for a basic energy card and attach it to your Active Hexon, then shuffle your deck.",
            &[AttachFromDeck(Colorless)]),
    gear("Jolt Wire", Rare, "Do 20 damage to 1 of your opponent's Hexons.", &[Snipe(20)]),
    gear("Static Net", Common, "Your opponent's Active Hexon can't retreat during their next turn.",
            &[Place { placed: Placed::CantRetreat, coin: false }]),
    gear("Smoke Pellet", Uncommon,
            "During your opponent's next turn, their Active Hexon must flip heads to attack.",
            &[Place { placed: Placed::Accuracy, coin: false }]),
    gear("Venom Dart", Uncommon, "Flip a coin. If heads, your opponent's Active Hexon is now Poisoned.",
            &[Inflict { status: Status::Poisoned, coin: true }]),
    gear("Wide Satchel", Rare, "Draw 3 cards.", &[Draw(3)]),
    gear("Hearty Broth", Uncommon, "Remove 50 damage from your Active Hexon.", &[Heal(50)]),
    // ----- Promos (campaign rewards; see PROMOS) -----
    creature("Thistlewick", Rare, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 70, color: Grass,
        weakness: Some(Fire), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Prickle", "Flip a coin. If heads, the defending Hexon is now Poisoned.",
                &[Grass], 10, &[Inflict { status: Status::Poisoned, coin: true }]),
            atk("Bramble Lash", "", &[Grass, Colorless, Colorless], 40, &[]),
        ],
        power: None,
    }),
    creature("Brinemoth", Rare, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 60, color: Water,
        weakness: Some(Lightning), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Undertow", "Switch the defending Hexon with 1 of your opponent's Benched Hexons, chosen by you.",
                &[Water, Colorless], 20, &[SwitchDefender { chooser_is_attacker: true }]),
            atk("Brine Burst", "", &[Water, Water, Colorless], 50, &[]),
        ],
        power: None,
    }),
    creature("Kilnfox", Rare, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 60, color: Fire,
        weakness: Some(Water), resistance: Some(Fire), retreat_cost: 1,
        attacks: &[
            atk("Stoke", "Search your deck for an Ember energy card and attach it to this Hexon, then shuffle your deck.",
                &[Fire], 10, &[AttachFromDeck(Fire)]),
            atk("Flash Fire", "Discard 1 Ember energy card attached to this Hexon.",
                &[Fire, Fire, Colorless], 60, &[DiscardEnergy { color: Fire, count: 1 }]),
        ],
        power: None,
    }),
    creature("Squallkite", Rare, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 60, color: Lightning,
        weakness: Some(Fighting), resistance: None, retreat_cost: 0,
        attacks: &[
            atk("Static Gust", "Flip a coin. If heads, the defending Hexon is now Paralyzed.",
                &[Lightning], 10, &[Inflict { status: Status::Paralyzed, coin: true }]),
            atk("Thunder Dive", "This Hexon does 10 damage to itself.",
                &[Lightning, Lightning, Colorless], 60, &[Recoil(10)]),
        ],
        power: None,
    }),
    creature("Slatebrow", Rare, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 80, color: Fighting,
        weakness: Some(Grass), resistance: None, retreat_cost: 2,
        attacks: &[
            atk("Rock Brace", "During your opponent's next turn, this Hexon takes 20 less damage from attacks.",
                &[Fighting, Colorless], 20, &[Protect { shield: Shield::Reduce(20), coin: false }]),
            atk("Landslide", "", &[Fighting, Fighting, Colorless], 40, &[]),
        ],
        power: None,
    }),
    creature("Moonmoth", Rare, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 60, color: Psychic,
        weakness: Some(Psychic), resistance: Some(Fighting), retreat_cost: 1,
        attacks: &[
            atk("Hush Wings", "The defending Hexon is now Asleep.",
                &[Psychic, Colorless], 10, &[Inflict { status: Status::Asleep, coin: false }]),
            atk("Moonbeam", "Flip 2 coins. This attack does 20 more damage for each heads.",
                &[Psychic, Psychic, Colorless], 30, &[AddPerHeads { coins: 2, per: 20 }]),
        ],
        power: None,
    }),
    creature("Hexcrest", Rare, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 80, color: Colorless,
        weakness: Some(Fighting), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Sixfold Guard", "During your opponent's next turn, this Hexon takes 20 less damage from attacks.",
                &[Colorless, Colorless], 20, &[Protect { shield: Shield::Reduce(20), coin: false }]),
            atk("Crown Strike", "", &[Colorless, Colorless, Colorless], 50, &[]),
        ],
        power: Some(Power {
            name: "Champion's Calm",
            text: "This Hexon can't be affected by conditions.",
            kind: PowerKind::StatusImmune,
        }),
    }),
    // ----- 1.15: the base set's quick wins -----
    creature("Ohmarch", Rare, Creature {
        stage: Stage::Stage2, evolves_from: Some("Ohmrunner"), hp: 100, color: Lightning,
        weakness: Some(Water), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Rail Volley", "Does 10 damage to 1 of your opponent's Hexons.",
                &[Lightning, Lightning], 30, &[Snipe(10)]),
            atk("Grid Surge", "Discard 1 Storm energy card attached to this Hexon.",
                &[Lightning, Lightning, Lightning, Colorless], 90, &[DiscardEnergy { color: Lightning, count: 1 }]),
        ],
        power: None,
    }),
    creature("Vortegret", Rare, Creature {
        stage: Stage::Stage2, evolves_from: Some("Galeheron"), hp: 100, color: Colorless,
        weakness: Some(Lightning), resistance: Some(Fighting), retreat_cost: 1,
        attacks: &[
            atk("Slipstream", "Switch this Hexon with 1 of your Benched Hexons.",
                &[Colorless, Colorless], 30, &[SwitchSelf]),
            atk("Cyclone Clap", "Switch the defending Hexon with 1 of your opponent's Benched Hexons, chosen by you.",
                &[Colorless, Colorless, Colorless, Colorless], 60, &[SwitchDefender { chooser_is_attacker: true }]),
        ],
        power: None,
    }),
    creature("Candlecrest", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Waxwick"), hp: 70, color: Fire,
        weakness: Some(Water), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Drip Peck", "", &[Fire], 20, &[]),
            atk("Tallow Blaze", "Discard 1 Ember energy card attached to this Hexon.",
                &[Fire, Fire, Colorless], 60, &[DiscardEnergy { color: Fire, count: 1 }]),
        ],
        power: None,
    }),
    creature("Rimemoray", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Frosteel"), hp: 90, color: Water,
        weakness: Some(Lightning), resistance: None, retreat_cost: 2,
        attacks: &[
            atk("Frost Coil", "The defending Hexon can't retreat during your opponent's next turn.",
                &[Water, Colorless], 20, &[Place { placed: Placed::CantRetreat, coin: false }]),
            atk("Glacier Jaw", "Flip a coin. If heads, the defending Hexon is now Paralyzed.",
                &[Water, Water, Colorless], 40, &[Inflict { status: Status::Paralyzed, coin: true }]),
        ],
        power: None,
    }),
    creature("Gloamwarden", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Gloamowl"), hp: 80, color: Psychic,
        weakness: Some(Psychic), resistance: Some(Fighting), retreat_cost: 1,
        attacks: &[
            atk("Lantern Stare", "Flip a coin. If heads, the defending Hexon is now Asleep.",
                &[Psychic], 10, &[Inflict { status: Status::Asleep, coin: true }]),
            atk("Night Watch", "", &[Psychic, Colorless, Colorless], 50, &[]),
        ],
        power: None,
    }),
    gear("Padded Gloves", Uncommon,
            "During your opponent's next turn, their Active Hexon's attacks do 20 less damage.",
            &[Place { placed: Placed::Weaken(20), coin: false }]),
    gear("Nursing Basket", Uncommon,
            "Put a Basic Hexon card from your discard pile onto your Bench with damage on it equal to half its HP, rounded down to the nearest 10.",
            &[BenchFromDiscard]),
    gear("Chalk Almanac", Common,
            "Look at the top 4 cards of your deck and put them back in any order.",
            &[Arrange(4)]),
    // ----- Crossroads: the Neutral Hexons -----
    creature("Blankin", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 50, color: Colorless,
        weakness: Some(Fighting), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Tag Along", "Does 10 more damage for each of your Benched Hexons.", &[Colorless], 10, &[AddPerBench { per: 10, neutral_only: false }]),
        ],
        power: None,
    }),
    creature("Bundlet", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 50, color: Colorless,
        weakness: Some(Fighting), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Shoulder Nudge", "", &[Colorless], 10, &[]),
            atk("Strap Swing", "", &[Colorless, Colorless], 20, &[]),
        ],
        power: None,
    }),
    creature("Packram", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Bundlet"), hp: 80, color: Colorless,
        weakness: Some(Fighting), resistance: None, retreat_cost: 2,
        attacks: &[
            atk("Head First", "", &[Colorless, Colorless], 20, &[]),
            atk("Caravan Tread", "Does 10 more damage for each of your Benched Neutral Hexons.", &[Colorless, Colorless, Colorless], 30, &[AddPerBench { per: 10, neutral_only: true }]),
        ],
        power: None,
    }),
    creature("Caravox", Rare, Creature {
        stage: Stage::Stage2, evolves_from: Some("Packram"), hp: 100, color: Colorless,
        weakness: Some(Fighting), resistance: Some(Psychic), retreat_cost: 2,
        attacks: &[
            atk("Way Bell", "", &[Colorless, Colorless], 30, &[]),
            atk("Long Caravan", "Does 10 more damage for each of your Benched Hexons.", &[Colorless, Colorless, Colorless, Colorless], 50, &[AddPerBench { per: 10, neutral_only: false }]),
        ],
        power: Some(Power {
            name: "Broad Yoke",
            text: "As long as this Hexon is on your Bench, your Active Hexon's retreat cost is 1 less.",
            kind: PowerKind::RetreatReducer,
        }),
    }),
    creature("Hailpup", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 40, color: Colorless,
        weakness: Some(Fighting), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Road Call", "Search your deck for a Basic Hexon card and put it onto your Bench, then shuffle your deck.", &[Colorless], 0, &[BenchFromDeck(Find::Basic)]),
            atk("Nip", "", &[Colorless, Colorless], 20, &[]),
        ],
        power: None,
    }),
    creature("Hornhound", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Hailpup"), hp: 80, color: Colorless,
        weakness: Some(Fighting), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Muster", "Search your deck for a Basic Hexon card and put it onto your Bench, then shuffle your deck.", &[Colorless], 0, &[BenchFromDeck(Find::Basic)]),
            atk("Rally Charge", "", &[Colorless, Colorless, Colorless], 40, &[]),
        ],
        power: None,
    }),
    creature("Postkid", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 50, color: Colorless,
        weakness: Some(Fighting), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Point and Skip", "Switch this Hexon with 1 of your Benched Hexons.", &[Colorless], 10, &[SwitchSelf]),
        ],
        power: None,
    }),
    creature("Waymarker", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Postkid"), hp: 70, color: Colorless,
        weakness: Some(Fighting), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Arm Swing", "", &[Colorless, Colorless], 30, &[]),
        ],
        power: Some(Power {
            name: "Turn the Signs",
            text: "Once during your turn, you may move 1 energy from 1 of your Hexons to another of your Hexons.",
            kind: PowerKind::Activated { effects: &[MoveEnergy], once_per_turn: true, settled_only: false },
        }),
    }),
    creature("Quiltlet", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 60, color: Colorless,
        weakness: Some(Fighting), resistance: None, retreat_cost: 2,
        attacks: &[
            atk("Snuggle Down", "During your opponent's next turn, this Hexon takes 20 less damage from attacks.", &[Colorless, Colorless], 10, &[Protect { shield: Shield::Reduce(20), coin: false }]),
        ],
        power: None,
    }),
    creature("Quiltusk", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Quiltlet"), hp: 100, color: Colorless,
        weakness: Some(Fighting), resistance: Some(Psychic), retreat_cost: 3,
        attacks: &[
            atk("Heavy Fold", "During your opponent's next turn, this Hexon takes 20 less damage from attacks.", &[Colorless, Colorless], 20, &[Protect { shield: Shield::Reduce(20), coin: false }]),
            atk("Blanket Flop", "", &[Colorless, Colorless, Colorless], 40, &[]),
        ],
        power: None,
    }),
    creature("Kettlet", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 50, color: Colorless,
        weakness: Some(Fighting), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Warm Sip", "Remove 20 damage from this Hexon.", &[Colorless], 0, &[Heal(20)]),
            atk("Spout Tap", "", &[Colorless, Colorless], 20, &[]),
        ],
        power: None,
    }),
    creature("Kettlebuck", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Kettlet"), hp: 80, color: Colorless,
        weakness: Some(Fighting), resistance: None, retreat_cost: 2,
        attacks: &[
            atk("Shared Brew", "Remove 10 damage from each of your Hexons.", &[Colorless, Colorless], 20, &[HealAll(10)]),
            atk("Boil Over", "This Hexon does 10 damage to itself.", &[Colorless, Colorless, Colorless], 60, &[Recoil(10)]),
        ],
        power: None,
    }),
    creature("Spoolit", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 50, color: Colorless,
        weakness: Some(Fighting), resistance: None, retreat_cost: 0,
        attacks: &[
            atk("Loose End", "", &[Colorless], 10, &[]),
            atk("Tangle", "The defending Hexon can't retreat during your opponent's next turn.", &[Colorless, Colorless], 10, &[Place { placed: Placed::CantRetreat, coin: false }]),
        ],
        power: None,
    }),
    creature("Tetherfox", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Spoolit"), hp: 70, color: Colorless,
        weakness: Some(Fighting), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Yank Over", "Switch the defending Hexon with 1 of your opponent's Benched Hexons, chosen by you.", &[Colorless, Colorless], 20, &[SwitchDefender { chooser_is_attacker: true }]),
            atk("Lash Line", "", &[Colorless, Colorless, Colorless], 50, &[]),
        ],
        power: None,
    }),
    creature("Chimelet", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 40, color: Colorless,
        weakness: Some(Fighting), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Ting", "", &[Colorless], 10, &[]),
        ],
        power: Some(Power {
            name: "Welcome Chime",
            text: "When you play this Hexon from your hand onto your Bench during your turn, draw a card.",
            kind: PowerKind::OnPlay(&[Draw(1)]),
        }),
    }),
    creature("Brollet", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 60, color: Colorless,
        weakness: Some(Fighting), resistance: Some(Water), retreat_cost: 1,
        attacks: &[
            atk("Under Cover", "Flip a coin. If heads, prevent all damage done to this Hexon by attacks during your opponent's next turn.", &[Colorless], 10, &[Protect { shield: Shield::PreventDamage, coin: true }]),
            atk("Ferrule Jab", "", &[Colorless, Colorless], 20, &[]),
        ],
        power: None,
    }),
    // ----- Crossroads: the faces Blankin takes -----
    creature("Mossmuzzle", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Blankin"), hp: 80, color: Grass,
        weakness: Some(Fire), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Leaf Lap", "", &[Grass], 20, &[]),
            atk("Shared Shade", "Remove 10 damage from each of your Hexons.", &[Grass, Colorless], 20, &[HealAll(10)]),
        ],
        power: None,
    }),
    creature("Emberfelt", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Blankin"), hp: 70, color: Fire,
        weakness: Some(Water), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Warm Nose", "", &[Colorless], 10, &[]),
            atk("Hearth Leap", "This Hexon does 10 damage to itself.", &[Fire, Fire], 50, &[Recoil(10)]),
        ],
        power: None,
    }),
    creature("Brimfelt", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Blankin"), hp: 80, color: Water,
        weakness: Some(Lightning), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Splash Shake", "", &[Colorless], 10, &[]),
            atk("Undertow Tug", "Your opponent switches the defending Hexon with 1 of their Benched Hexons.", &[Water, Colorless], 30, &[SwitchDefender { chooser_is_attacker: false }]),
        ],
        power: None,
    }),
    creature("Zapfelt", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Blankin"), hp: 70, color: Lightning,
        weakness: Some(Fighting), resistance: None, retreat_cost: 0,
        attacks: &[
            atk("Static Rub", "", &[Lightning], 20, &[]),
            atk("Dash Home", "Switch this Hexon with 1 of your Benched Hexons.", &[Lightning, Colorless], 30, &[SwitchSelf]),
        ],
        power: None,
    }),
    creature("Cairnfelt", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Blankin"), hp: 90, color: Fighting,
        weakness: Some(Grass), resistance: Some(Lightning), retreat_cost: 2,
        attacks: &[
            atk("Stone Paw", "", &[Fighting], 20, &[]),
            atk("Dig In", "During your opponent's next turn, this Hexon takes 20 less damage from attacks.", &[Fighting, Colorless], 20, &[Protect { shield: Shield::Reduce(20), coin: false }]),
        ],
        power: None,
    }),
    creature("Dreamfelt", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Blankin"), hp: 70, color: Psychic,
        weakness: Some(Psychic), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Nap Mark", "The defending Hexon is now Asleep.", &[Psychic], 10, &[Inflict { status: Status::Asleep, coin: false }]),
            atk("Moon Gaze", "", &[Psychic, Colorless], 30, &[]),
        ],
        power: None,
    }),
    // ----- Crossroads: the Wayfarers -----
    creature("Seedpedlar", Rare, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 60, color: Grass,
        weakness: Some(Fire), resistance: None, retreat_cost: 2,
        attacks: &[
            atk("Sow Along", "Search your deck for a Basic Hexon card and put it onto your Bench, then shuffle your deck.", &[Colorless], 0, &[BenchFromDeck(Find::Basic)]),
            atk("Heavy Sack", "This Hexon does 20 damage to itself.", &[Grass, Grass, Colorless], 70, &[Recoil(20)]),
        ],
        power: None,
    }),
    creature("Lampwalker", Rare, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 60, color: Fire,
        weakness: Some(Water), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Long Wick", "Discard 1 Ember energy card attached to this Hexon.", &[Fire], 30, &[DiscardEnergy { color: Fire, count: 1 }]),
            atk("Guiding Glare", "The defending Hexon can't retreat during your opponent's next turn.", &[Fire, Colorless], 30, &[Place { placed: Placed::CantRetreat, coin: false }]),
        ],
        power: None,
    }),
    creature("Ferrycrane", Rare, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 60, color: Water,
        weakness: Some(Lightning), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Ferry Across", "Switch this Hexon with 1 of your Benched Hexons.", &[Colorless], 10, &[SwitchSelf]),
            atk("Beak Plunge", "Discard 1 Tide energy card attached to this Hexon.", &[Water, Water], 50, &[DiscardEnergy { color: Water, count: 1 }]),
        ],
        power: None,
    }),
    creature("Stormcourier", Rare, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 60, color: Lightning,
        weakness: Some(Fighting), resistance: None, retreat_cost: 0,
        attacks: &[
            atk("Express Jolt", "This Hexon does 10 damage to itself.", &[Lightning], 30, &[Recoil(10)]),
            atk("Parcel Shock", "This attack can be used only once while this Hexon stays in play.", &[Lightning, Lightning, Colorless], 80, &[OnceWhileInPlay]),
        ],
        power: None,
    }),
    creature("Cairnpilgrim", Rare, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 70, color: Fighting,
        weakness: Some(Grass), resistance: None, retreat_cost: 3,
        attacks: &[
            atk("Stack a Stone", "", &[Fighting], 10, &[]),
            atk("Pilgrim's Weight", "This Hexon does 10 damage to itself.", &[Fighting, Fighting, Colorless], 60, &[Recoil(10)]),
        ],
        power: None,
    }),
    creature("Nightminstrel", Rare, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 60, color: Psychic,
        weakness: Some(Psychic), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Lullaby Verse", "The defending Hexon is now Asleep.", &[Psychic], 0, &[Inflict { status: Status::Asleep, coin: false }]),
            atk("Off-Key Finale", "This Hexon does 10 damage to itself.", &[Psychic, Colorless], 30, &[Recoil(10)]),
        ],
        power: Some(Power {
            name: "Road Song",
            text: "This Hexon can't be affected by conditions.",
            kind: PowerKind::StatusImmune,
        }),
    }),
    // ----- Crossroads: Ember two-stage lines -----
    creature("Chertkit", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 50, color: Fire,
        weakness: Some(Water), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Spark Scratch", "", &[Colorless], 10, &[]),
            atk("Chert Strike", "", &[Fire, Colorless], 20, &[]),
        ],
        power: None,
    }),
    creature("Chertmane", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Chertkit"), hp: 80, color: Fire,
        weakness: Some(Water), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Quick Strike", "", &[Fire], 20, &[]),
            atk("Shard Shower", "Does 10 damage to each of your opponent's Benched Hexons.", &[Fire, Fire, Colorless], 50, &[BenchDamage { amount: 10, own: false, opponent: true }]),
        ],
        power: None,
    }),
    creature("Tindertoad", Uncommon, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 60, color: Fire,
        weakness: Some(Water), resistance: None, retreat_cost: 2,
        attacks: &[
            atk("Smoulder", "Search your deck for an Ember energy card and attach it to this Hexon, then shuffle your deck.", &[Fire], 0, &[AttachFromDeck(Fire)]),
            atk("Hot Tongue", "", &[Fire, Fire], 30, &[]),
        ],
        power: None,
    }),
    creature("Bonfrog", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Tindertoad"), hp: 90, color: Fire,
        weakness: Some(Water), resistance: None, retreat_cost: 2,
        attacks: &[
            atk("Feed the Blaze", "Search your deck for an Ember energy card and attach it to this Hexon, then shuffle your deck.", &[Colorless], 0, &[AttachFromDeck(Fire)]),
            atk("Bonfire Belly", "Discard 1 Ember energy card attached to this Hexon.", &[Fire, Fire, Colorless], 60, &[DiscardEnergy { color: Fire, count: 1 }]),
        ],
        power: None,
    }),
    // ----- Crossroads: Tide two-stage lines -----
    creature("Fordling", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 50, color: Water,
        weakness: Some(Lightning), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Wade In", "Search your deck for a Basic Hexon card and put it onto your Bench, then shuffle your deck.", &[Colorless], 0, &[BenchFromDeck(Find::Basic)]),
            atk("Ford Splash", "", &[Water, Colorless], 20, &[]),
        ],
        power: None,
    }),
    creature("Fordstrider", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Fordling"), hp: 80, color: Water,
        weakness: Some(Lightning), resistance: Some(Fire), retreat_cost: 1,
        attacks: &[
            atk("Crossing Call", "Switch this Hexon with 1 of your Benched Hexons.", &[Water], 10, &[SwitchSelf]),
            atk("Convoy Wave", "Does 10 more damage for each of your Benched Hexons.", &[Water, Colorless, Colorless], 30, &[AddPerBench { per: 10, neutral_only: false }]),
        ],
        power: None,
    }),
    creature("Dripsnail", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 60, color: Water,
        weakness: Some(Lightning), resistance: None, retreat_cost: 2,
        attacks: &[
            atk("Slime Slide", "The defending Hexon can't retreat during your opponent's next turn.", &[Water], 10, &[Place { placed: Placed::CantRetreat, coin: false }]),
            atk("Shell Bump", "", &[Water, Colorless, Colorless], 30, &[]),
        ],
        power: None,
    }),
    creature("Spatesnail", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Dripsnail"), hp: 100, color: Water,
        weakness: Some(Lightning), resistance: Some(Fire), retreat_cost: 3,
        attacks: &[
            atk("Cloudburst", "During your opponent's next turn, this Hexon takes 20 less damage from attacks.", &[Water, Water], 30, &[Protect { shield: Shield::Reduce(20), coin: false }]),
            atk("Flood Crawl", "", &[Water, Water, Colorless], 50, &[]),
        ],
        power: None,
    }),
    // ----- Crossroads: Stone two-stage lines -----
    creature("Gravelkid", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 60, color: Fighting,
        weakness: Some(Grass), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Kick Grit", "", &[Colorless], 10, &[]),
            atk("Little Butt", "", &[Colorless, Colorless], 20, &[]),
        ],
        power: None,
    }),
    creature("Scarpram", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Gravelkid"), hp: 90, color: Fighting,
        weakness: Some(Grass), resistance: Some(Lightning), retreat_cost: 1,
        attacks: &[
            atk("Scree Charge", "This Hexon does 10 damage to itself.", &[Fighting, Colorless], 40, &[Recoil(10)]),
            atk("Summit Crash", "", &[Fighting, Fighting, Colorless], 60, &[]),
        ],
        power: None,
    }),
    creature("Milestub", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 50, color: Fighting,
        weakness: Some(Grass), resistance: None, retreat_cost: 2,
        attacks: &[
            atk("Stand Fast", "During your opponent's next turn, this Hexon takes 20 less damage from attacks.", &[Colorless], 0, &[Protect { shield: Shield::Reduce(20), coin: false }]),
            atk("Post Thump", "", &[Fighting, Colorless], 20, &[]),
        ],
        power: None,
    }),
    creature("Milestrode", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Milestub"), hp: 90, color: Fighting,
        weakness: Some(Grass), resistance: None, retreat_cost: 2,
        attacks: &[
            atk("Road Tremor", "Does 10 damage to each Benched Hexon, yours and your opponent's.", &[Fighting, Fighting], 30, &[BenchDamage { amount: 10, own: true, opponent: true }]),
            atk("Long Stride", "", &[Fighting, Colorless, Colorless], 40, &[]),
        ],
        power: Some(Power {
            name: "Gritty Hide",
            text: "Whenever your opponent's attack or Gear card damages this Hexon, their Active Hexon takes 10 damage.",
            kind: PowerKind::Retaliate,
        }),
    }),
    // ----- Crossroads: Grove, Storm and Dream two-stage lines -----
    creature("Hedgeling", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 50, color: Grass,
        weakness: Some(Fire), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Thorn Tickle", "", &[Colorless], 10, &[]),
            atk("Thicket Rush", "", &[Grass, Colorless], 20, &[]),
        ],
        power: None,
    }),
    creature("Hedgestag", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Hedgeling"), hp: 90, color: Grass,
        weakness: Some(Fire), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Antler Sweep", "", &[Grass, Colorless], 30, &[]),
            atk("Hedge Charge", "", &[Grass, Grass, Colorless], 50, &[]),
        ],
        power: Some(Power {
            name: "Green Shelter",
            text: "Once during your turn, you may remove 10 damage from your Active Hexon.",
            kind: PowerKind::Activated { effects: &[Heal(10)], once_per_turn: true, settled_only: false },
        }),
    }),
    creature("Wirewren", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 40, color: Lightning,
        weakness: Some(Fighting), resistance: None, retreat_cost: 0,
        attacks: &[
            atk("Wire Peck", "", &[Colorless], 10, &[]),
            atk("Low Hum", "", &[Colorless, Colorless], 20, &[]),
        ],
        power: None,
    }),
    creature("Pylonhawk", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Wirewren"), hp: 80, color: Lightning,
        weakness: Some(Fighting), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Live Wire", "Flip a coin. If heads, the defending Hexon is now Paralyzed.", &[Lightning], 10, &[Inflict { status: Status::Paralyzed, coin: true }]),
            atk("High Tension", "Discard 1 Storm energy card attached to this Hexon.", &[Lightning, Lightning, Colorless], 70, &[DiscardEnergy { color: Lightning, count: 1 }]),
        ],
        power: None,
    }),
    creature("Yawnling", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 50, color: Psychic,
        weakness: Some(Psychic), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Big Yawn", "The defending Hexon is now Asleep.", &[Psychic], 0, &[Inflict { status: Status::Asleep, coin: false }]),
            atk("Head Nod", "", &[Psychic, Colorless], 20, &[]),
        ],
        power: None,
    }),
    creature("Noddervane", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Yawnling"), hp: 80, color: Psychic,
        weakness: Some(Psychic), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Drowsy Turn", "The defending Hexon is now Asleep.", &[Psychic], 10, &[Inflict { status: Status::Asleep, coin: false }]),
            atk("Gathered Dreams", "Does 10 more damage for each of your Benched Hexons.", &[Psychic, Colorless, Colorless], 40, &[AddPerBench { per: 10, neutral_only: false }]),
        ],
        power: Some(Power {
            name: "Sleep Watch",
            text: "Once during your turn, you may look at your opponent's hand until the end of your turn.",
            kind: PowerKind::Activated { effects: &[RevealHand], once_per_turn: true, settled_only: false },
        }),
    }),
    // ----- Crossroads: continuations of base-set lines -----
    creature("Meadowmane", Rare, Creature {
        stage: Stage::Stage2, evolves_from: Some("Honeymane"), hp: 110, color: Grass,
        weakness: Some(Fire), resistance: None, retreat_cost: 2,
        attacks: &[
            atk("Clover Pounce", "", &[Grass, Colorless], 30, &[]),
            atk("Meadow Mane", "Remove 10 damage from each of your Hexons.", &[Grass, Grass, Colorless, Colorless], 70, &[HealAll(10)]),
        ],
        power: None,
    }),
    creature("Bramblebore", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Briarhog"), hp: 100, color: Grass,
        weakness: Some(Fire), resistance: None, retreat_cost: 2,
        attacks: &[
            atk("Snout Shove", "", &[Grass, Colorless], 30, &[]),
            atk("Bramble Stampede", "This Hexon does 10 damage to itself.", &[Grass, Grass, Colorless], 60, &[Recoil(10)]),
        ],
        power: None,
    }),
    creature("Swarmspire", Rare, Creature {
        stage: Stage::Stage2, evolves_from: Some("Hivevolt"), hp: 100, color: Lightning,
        weakness: Some(Fighting), resistance: None, retreat_cost: 2,
        attacks: &[
            atk("Scatter Sting", "Does 10 damage to each of your opponent's Benched Hexons.", &[Lightning, Lightning], 30, &[BenchDamage { amount: 10, own: false, opponent: true }]),
            atk("Spire Strike", "Discard 2 Storm energy cards attached to this Hexon.", &[Lightning, Lightning, Lightning, Colorless], 100, &[DiscardEnergy { color: Lightning, count: 2 }]),
        ],
        power: None,
    }),
    creature("Thunderyoke", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Stormox"), hp: 100, color: Lightning,
        weakness: Some(Fighting), resistance: None, retreat_cost: 3,
        attacks: &[
            atk("Yoke Jolt", "", &[Lightning], 20, &[]),
            atk("Herd Thunder", "Does 10 more damage for each of your Benched Hexons.", &[Lightning, Colorless, Colorless], 40, &[AddPerBench { per: 10, neutral_only: false }]),
        ],
        power: None,
    }),
    creature("Reveriarch", Rare, Creature {
        stage: Stage::Stage2, evolves_from: Some("Somnitar"), hp: 100, color: Psychic,
        weakness: Some(Psychic), resistance: Some(Fighting), retreat_cost: 2,
        attacks: &[
            atk("Heavy Lids", "Flip a coin. If heads, the defending Hexon is now Asleep.", &[Psychic, Colorless], 30, &[Inflict { status: Status::Asleep, coin: true }]),
            atk("Night Tide", "", &[Psychic, Psychic, Colorless, Colorless], 70, &[]),
        ],
        power: Some(Power {
            name: "Traded Dreams",
            text: "Once during your turn, you may move 10 damage from 1 of your opponent's Hexons to another of their Hexons. This can't knock it out.",
            kind: PowerKind::Activated { effects: &[MoveDamage { amount: 10 }], once_per_turn: true, settled_only: false },
        }),
    }),
    creature("Prismox", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Glimmox"), hp: 80, color: Psychic,
        weakness: Some(Psychic), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Shimmer", "Flip a coin. If heads, the defending Hexon is now Confused.", &[Psychic], 10, &[Inflict { status: Status::Confused, coin: true }]),
            atk("Split Light", "Does 10 damage to 1 of your opponent's Hexons.", &[Psychic, Psychic, Colorless], 50, &[Snipe(10)]),
        ],
        power: None,
    }),
    // ----- Crossroads: Gear -----
    gear("Caravan Whistle", Uncommon,
            "Search your deck for a Basic Hexon card and put it onto your Bench, then shuffle your deck.",
            &[BenchFromDeck(Find::Basic)]),
    gear("Barter Blanket", Uncommon,
            "Trade a Hexon card from your hand for a Hexon card from your deck, then shuffle your deck.",
            &[Trade]),
    gear("Homeward Lantern", Uncommon,
            "Return the Basic card of 1 of your Benched Hexons to your hand. Discard all its other cards.",
            &[PickUp]),
    gear("Second Wind Flask", Rare,
            "Draw 2 cards, plus 1 card for each prize card your opponent has taken.",
            &[DrawPerPrizeTaken { base: 2 }]),
    gear("Roadside Salve", Uncommon,
            "Your Active Hexon recovers from all conditions. Remove 40 damage from it. It needs both damage and a condition.",
            &[Cure { both: false }, Heal(40)]),
    gear("Pilgrim's Atlas", Rare,
            "Search your deck for an Awaken 1 or Awaken 2 Hexon card, put it into your hand, then shuffle your deck.",
            &[Search(Find::Awakened)]),
    gear("Folded Road Map", Uncommon,
            "Look at the top 3 cards of your deck, put them back in any order, then draw a card.",
            &[Arrange(3), Draw(1)]),
    gear("Camp Stew", Common,
            "Remove 10 damage from each of your Hexons.",
            &[HealAll(10)]),
    // ----- Crossroads: special energy -----
    energy("Waystone Energy", Rare, EnergyCard::AnyColour),
    energy("Boomerang Energy", Uncommon, EnergyCard::Homing),
    energy("Campfire Energy", Uncommon, EnergyCard::Mending),
    energy("Rooted Energy", Rare, EnergyCard::Anchored),
    // ----- Deep Seals: seal shards -----
    seal_shard("Ridged Shard", Creature {
        stage: Stage::Basic, evolves_from: None, hp: 40, color: Colorless,
        weakness: None, resistance: None, retreat_cost: 1,
        attacks: &[atk("Chipped Rim", "", &[Colorless], 10, &[])],
        power: None,
    }),
    seal_shard("Glowing Shard", Creature {
        stage: Stage::Basic, evolves_from: None, hp: 40, color: Colorless,
        weakness: None, resistance: None, retreat_cost: 1,
        attacks: &[atk("Faint Shine", "", &[Colorless], 10, &[])],
        power: None,
    }),
    // ----- Deep Seals: ancient lines -----
    creature("Lodecrawl", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Ridged Shard"), hp: 80, color: Colorless,
        weakness: Some(Fighting), resistance: None, retreat_cost: 2,
        attacks: &[
            atk("Grit Nip", "", &[Colorless], 10, &[]),
            atk("Seam Grind", "", &[Colorless, Colorless, Colorless], 50, &[]),
        ],
        power: None,
    }),
    creature("Lodecolossus", Rare, Creature {
        stage: Stage::Stage2, evolves_from: Some("Lodecrawl"), hp: 120, color: Colorless,
        weakness: Some(Fighting), resistance: None, retreat_cost: 3,
        attacks: &[
            atk("Buried Weight", "", &[Colorless, Colorless], 30, &[]),
            atk("Gallery Quake", "Does 10 damage to each of your opponent's Benched Hexons.", &[Colorless, Colorless, Colorless, Colorless], 80, &[BenchDamage { amount: 10, own: false, opponent: true }]),
        ],
        power: None,
    }),
    creature("Lanternewt", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Glowing Shard"), hp: 70, color: Colorless,
        weakness: Some(Fighting), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Soft Glow", "", &[Colorless], 10, &[]),
            atk("Frill Slap", "", &[Colorless, Colorless], 20, &[]),
        ],
        power: None,
    }),
    creature("Lanternwyrm", Rare, Creature {
        stage: Stage::Stage2, evolves_from: Some("Lanternewt"), hp: 90, color: Colorless,
        weakness: Some(Fighting), resistance: Some(Psychic), retreat_cost: 1,
        attacks: &[
            atk("Cold Light", "", &[Colorless, Colorless], 30, &[]),
            atk("Lantern Coil", "", &[Colorless, Colorless, Colorless], 60, &[]),
        ],
        power: Some(Power {
            name: "Lake Gaze",
            text: "Once during your turn, you may look at your opponent's hand until the end of your turn.",
            kind: PowerKind::Activated { effects: &[RevealHand], once_per_turn: true, settled_only: false },
        }),
    }),
    creature("Weirshell", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Ridged Shard"), hp: 90, color: Colorless,
        weakness: Some(Lightning), resistance: None, retreat_cost: 2,
        attacks: &[
            atk("Sluice Slap", "", &[Colorless], 10, &[]),
            atk("Weir Brace", "During your opponent's next turn, this Hexon takes 20 less damage from attacks.", &[Colorless, Colorless, Colorless], 30, &[Protect { shield: Shield::Reduce(20), coin: false }]),
        ],
        power: None,
    }),
    // ----- Deep Seals: the Sleepers, one under each region's seal -----
    sleeper("Bastionap", Creature {
        stage: Stage::Basic, evolves_from: None, hp: 50, color: Fighting,
        weakness: Some(Grass), resistance: None, retreat_cost: 1,
        attacks: &[atk("Heavy Turn", "", &[Fighting, Colorless], 20, &[])],
        power: Some(Power {
            name: "Bedrock Rest",
            text: "Damage of 40 or more done to this Hexon is prevented, unless it comes from a Power.",
            kind: PowerKind::PreventAtLeast(40),
        }),
    }),
    sleeper("Welldrowse", Creature {
        stage: Stage::Basic, evolves_from: None, hp: 50, color: Psychic,
        weakness: Some(Psychic), resistance: None, retreat_cost: 1,
        attacks: &[atk("Ripple Sigh", "", &[Psychic, Colorless], 20, &[])],
        power: Some(Power {
            name: "Deep Hush",
            text: "While this Hexon is in play, all other Powers stop working.",
            kind: PowerKind::Blocker,
        }),
    }),
    sleeper("Bellslumber", Creature {
        stage: Stage::Basic, evolves_from: None, hp: 50, color: Water,
        weakness: Some(Lightning), resistance: None, retreat_cost: 1,
        attacks: &[atk("Ebb Nudge", "", &[Water, Colorless], 20, &[])],
        power: Some(Power {
            name: "Tolling Shell",
            text: "Damage done to this Hexon is halved, rounded down to the nearest 10, unless it comes from a Power.",
            kind: PowerKind::HalveDamage,
        }),
    }),
    sleeper("Kilndoze", Creature {
        stage: Stage::Basic, evolves_from: None, hp: 50, color: Fire,
        weakness: Some(Water), resistance: None, retreat_cost: 1,
        attacks: &[atk("Banked Coal", "", &[Fire, Colorless], 20, &[])],
        power: Some(Power {
            name: "Old Glaze",
            text: "Your opponent's awakened Hexons can't damage this Hexon with attacks. While this Hexon is Active, their damaging attacks have no other effect on it either. While your opponent's Active Hexon is awakened, their Gear cards can't damage it either.",
            kind: PowerKind::ShieldFromEvolved,
        }),
    }),
    sleeper("Ringsleep", Creature {
        stage: Stage::Basic, evolves_from: None, hp: 50, color: Grass,
        weakness: Some(Fire), resistance: None, retreat_cost: 1,
        attacks: &[atk("Root Stir", "", &[Grass, Colorless], 20, &[])],
        power: Some(Power {
            name: "Unripe Hour",
            text: "While this Hexon is in play, no player can awaken a Hexon.",
            kind: PowerKind::EvolutionLock,
        }),
    }),
    sleeper("Rodroost", Creature {
        stage: Stage::Basic, evolves_from: None, hp: 50, color: Lightning,
        weakness: Some(Fighting), resistance: None, retreat_cost: 1,
        attacks: &[atk("Drowsy Arc", "", &[Lightning, Colorless], 20, &[])],
        power: Some(Power {
            name: "Static Veil",
            text: "When an attack that does damage hits this Hexon, or an attack or Gear card would damage it, flip a coin. If heads, prevent that damage and the attack's other effects on it.",
            kind: PowerKind::CoinPrevention,
        }),
    }),
    // ----- Deep Seals: Stone lines -----
    creature("Seamkin", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 50, color: Fighting,
        weakness: Some(Grass), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Chip", "", &[Fighting], 10, &[]),
            atk("Shoulder In", "Flip a coin. If heads, this attack does 20 more damage.", &[Fighting, Colorless], 10, &[AddPerHeads { coins: 1, per: 20 }]),
        ],
        power: None,
    }),
    creature("Seamburrow", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Seamkin"), hp: 80, color: Fighting,
        weakness: Some(Grass), resistance: None, retreat_cost: 2,
        attacks: &[
            atk("Dig Claw", "", &[Fighting], 20, &[]),
            atk("Rubble Toss", "Does 10 damage to 1 of your opponent's Hexons.", &[Fighting, Colorless, Colorless], 30, &[Snipe(10)]),
        ],
        power: None,
    }),
    creature("Strataking", Rare, Creature {
        stage: Stage::Stage2, evolves_from: Some("Seamburrow"), hp: 110, color: Fighting,
        weakness: Some(Grass), resistance: Some(Lightning), retreat_cost: 3,
        attacks: &[
            atk("Pillar Slam", "", &[Fighting, Colorless], 40, &[]),
            atk("Deep Collapse", "Does 10 damage to each of your opponent's Benched Hexons.", &[Fighting, Fighting, Colorless, Colorless], 80, &[BenchDamage { amount: 10, own: false, opponent: true }]),
        ],
        power: None,
    }),
    creature("Aditling", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 60, color: Fighting,
        weakness: Some(Grass), resistance: None, retreat_cost: 2,
        attacks: &[
            atk("Prop Up", "", &[Colorless], 10, &[]),
            atk("Rock Knock", "", &[Fighting, Colorless], 20, &[]),
        ],
        power: None,
    }),
    creature("Aditguard", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Aditling"), hp: 100, color: Fighting,
        weakness: Some(Grass), resistance: None, retreat_cost: 3,
        attacks: &[
            atk("Shore Up", "During your opponent's next turn, this Hexon takes 20 less damage from attacks.", &[Fighting, Colorless], 20, &[Protect { shield: Shield::Reduce(20), coin: false }]),
            atk("Tunnel Charge", "", &[Fighting, Fighting, Colorless], 50, &[]),
        ],
        power: Some(Power {
            name: "Braced Footing",
            text: "This Hexon can't be affected by conditions.",
            kind: PowerKind::StatusImmune,
        }),
    }),
    creature("Drillet", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 50, color: Fighting,
        weakness: Some(Grass), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Bore", "", &[Fighting], 10, &[]),
            atk("Grit Spray", "Does 10 damage to 1 of your opponent's Hexons.", &[Colorless, Colorless], 10, &[Snipe(10)]),
        ],
        power: None,
    }),
    creature("Drillmaw", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Drillet"), hp: 80, color: Fighting,
        weakness: Some(Grass), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Loose Scree", "Flip 2 coins. For each heads, this attack does 20 more damage.", &[Fighting, Colorless], 20, &[AddPerHeads { coins: 2, per: 20 }]),
            atk("Fault Shot", "Does 20 damage to 1 of your opponent's Hexons.", &[Fighting, Fighting, Colorless], 30, &[Snipe(20)]),
        ],
        power: None,
    }),
    // ----- Deep Seals: Stone continuations -----
    creature("Anvilbrawl", Rare, Creature {
        stage: Stage::Stage2, evolves_from: Some("Ironbrawl"), hp: 120, color: Fighting,
        weakness: Some(Grass), resistance: None, retreat_cost: 2,
        attacks: &[
            atk("Hammer Fist", "", &[Fighting, Fighting], 40, &[]),
            atk("Anvil Drop", "Discard 1 Stone energy card attached to this Hexon.", &[Fighting, Fighting, Fighting, Colorless], 100, &[DiscardEnergy { color: Fighting, count: 1 }]),
        ],
        power: None,
    }),
    creature("Geodegut", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Bouldergut"), hp: 100, color: Fighting,
        weakness: Some(Grass), resistance: None, retreat_cost: 3,
        attacks: &[
            atk("Rock Gulp", "Remove 30 damage from this Hexon.", &[Fighting], 0, &[Heal(30)]),
            atk("Gut Roll", "Does 10 damage to each of your opponent's Benched Hexons.", &[Fighting, Fighting, Colorless, Colorless], 50, &[BenchDamage { amount: 10, own: false, opponent: true }]),
        ],
        power: None,
    }),
    // ----- Deep Seals: Dream lines -----
    creature("Lumlet", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 40, color: Psychic,
        weakness: Some(Psychic), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Dim Blink", "", &[Psychic], 10, &[]),
            atk("Hush Touch", "Flip a coin. If heads, the defending Hexon is now Asleep.", &[Psychic, Colorless], 10, &[Inflict { status: Status::Asleep, coin: true }]),
        ],
        power: None,
    }),
    creature("Lumshade", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Lumlet"), hp: 70, color: Psychic,
        weakness: Some(Psychic), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Shade Prick", "Does 10 damage to 1 of your opponent's Hexons.", &[Psychic], 10, &[Snipe(10)]),
            atk("Murk Pulse", "", &[Psychic, Colorless], 30, &[]),
        ],
        power: None,
    }),
    creature("Lumarbiter", Rare, Creature {
        stage: Stage::Stage2, evolves_from: Some("Lumshade"), hp: 90, color: Psychic,
        weakness: Some(Psychic), resistance: Some(Fighting), retreat_cost: 1,
        attacks: &[
            atk("Weighing Beam", "Does 10 damage to 1 of your opponent's Hexons.", &[Psychic, Colorless], 20, &[Snipe(10)]),
            atk("Lantern Verdict", "", &[Psychic, Colorless, Colorless, Colorless], 60, &[]),
        ],
        power: Some(Power {
            name: "Dream Scales",
            text: "Once during your turn, you may move 10 damage from 1 of your opponent's Hexons to another of their Hexons. This can't knock it out.",
            kind: PowerKind::Activated { effects: &[MoveDamage { amount: 10 }], once_per_turn: true, settled_only: false },
        }),
    }),
    creature("Dustfly", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 50, color: Psychic,
        weakness: Some(Psychic), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Dust Puff", "Flip a coin. If heads, the defending Hexon is now Confused.", &[Psychic], 0, &[Inflict { status: Status::Confused, coin: true }]),
            atk("Wing Tap", "", &[Psychic, Colorless], 20, &[]),
        ],
        power: None,
    }),
    creature("Dustseer", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Dustfly"), hp: 70, color: Psychic,
        weakness: Some(Psychic), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Pale Gust", "", &[Psychic, Colorless], 30, &[]),
        ],
        power: Some(Power {
            name: "Dust Reading",
            text: "Once during your turn, you may look at your opponent's hand until the end of your turn.",
            kind: PowerKind::Activated { effects: &[RevealHand], once_per_turn: true, settled_only: false },
        }),
    }),
    creature("Murmurkin", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 50, color: Psychic,
        weakness: Some(Psychic), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Murmur", "", &[Psychic], 10, &[]),
            atk("Echo Pinch", "Does 10 damage to 1 of your opponent's Hexons.", &[Psychic, Colorless], 10, &[Snipe(10)]),
        ],
        power: None,
    }),
    creature("Murmurmaw", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Murmurkin"), hp: 80, color: Psychic,
        weakness: Some(Psychic), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Low Murmur", "During your opponent's next turn, the defending Hexon must flip heads to attack.", &[Psychic, Colorless], 20, &[Place { placed: Placed::Accuracy, coin: false }]),
            atk("Dream Spill", "Does 10 damage to each of your opponent's Benched Hexons.", &[Psychic, Psychic, Colorless], 40, &[BenchDamage { amount: 10, own: false, opponent: true }]),
        ],
        power: None,
    }),
    // ----- Deep Seals: Dream continuation -----
    creature("Gloamregent", Rare, Creature {
        stage: Stage::Stage2, evolves_from: Some("Gloamwarden"), hp: 100, color: Psychic,
        weakness: Some(Psychic), resistance: Some(Fighting), retreat_cost: 2,
        attacks: &[
            atk("Dusk Talon", "Does 10 damage to 1 of your opponent's Hexons.", &[Psychic, Colorless], 30, &[Snipe(10)]),
            atk("Black Lantern", "Flip a coin. If heads, the defending Hexon is now Asleep.", &[Psychic, Psychic, Colorless, Colorless], 70, &[Inflict { status: Status::Asleep, coin: true }]),
        ],
        power: None,
    }),
    // ----- Deep Seals: Tide lines -----
    creature("Siltfry", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 40, color: Water,
        weakness: Some(Lightning), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Silt Flick", "", &[Water], 10, &[]),
            atk("Bubble Snap", "", &[Colorless, Colorless], 20, &[]),
        ],
        power: None,
    }),
    creature("Siltgill", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Siltfry"), hp: 80, color: Water,
        weakness: Some(Lightning), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Silt Rush", "", &[Water], 20, &[]),
            atk("Churn", "Flip a coin. If heads, this attack does 20 more damage.", &[Water, Water, Colorless], 40, &[AddPerHeads { coins: 1, per: 20 }]),
        ],
        power: None,
    }),
    creature("Siltlord", Rare, Creature {
        stage: Stage::Stage2, evolves_from: Some("Siltgill"), hp: 90, color: Water,
        weakness: Some(Lightning), resistance: Some(Fire), retreat_cost: 1,
        attacks: &[
            atk("Backwash", "Does 10 damage to 1 of your opponent's Hexons.", &[Water, Colorless], 20, &[Snipe(10)]),
            atk("Drowned Surge", "Does 10 damage to each of your opponent's Benched Hexons.", &[Water, Water, Colorless, Colorless], 70, &[BenchDamage { amount: 10, own: false, opponent: true }]),
        ],
        power: Some(Power {
            name: "Causeway Current",
            text: "Once during your turn, you may switch your Active Hexon with 1 of your Benched Hexons.",
            kind: PowerKind::Activated { effects: &[SwitchSelf], once_per_turn: true, settled_only: false },
        }),
    }),
    creature("Clamlet", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 60, color: Water,
        weakness: Some(Lightning), resistance: None, retreat_cost: 2,
        attacks: &[
            atk("Clamp", "", &[Water], 10, &[]),
            atk("Shell Shut", "Flip a coin. If heads, prevent all damage done to this Hexon by attacks during your opponent's next turn.", &[Colorless, Colorless], 0, &[Protect { shield: Shield::PreventDamage, coin: true }]),
        ],
        power: None,
    }),
    creature("Clamvault", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Clamlet"), hp: 100, color: Water,
        weakness: Some(Lightning), resistance: Some(Fire), retreat_cost: 3,
        attacks: &[
            atk("Vault Shut", "During your opponent's next turn, this Hexon takes 20 less damage from attacks.", &[Water, Colorless], 20, &[Protect { shield: Shield::Reduce(20), coin: false }]),
            atk("Pressure Jet", "", &[Water, Water, Colorless], 50, &[]),
        ],
        power: None,
    }),
    creature("Weirlet", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 40, color: Water,
        weakness: Some(Lightning), resistance: None, retreat_cost: 0,
        attacks: &[
            atk("Zip Splash", "", &[Water], 10, &[]),
            atk("Tail Lash", "", &[Water, Colorless], 20, &[]),
        ],
        power: None,
    }),
    creature("Weireel", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Weirlet"), hp: 70, color: Water,
        weakness: Some(Lightning), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Slip Away", "Switch this Hexon with 1 of your Benched Hexons.", &[Water], 0, &[SwitchSelf]),
            atk("Twin Ripple", "Flip 2 coins. This attack does 30 damage for each heads.", &[Water, Colorless], 0, &[AddPerHeads { coins: 2, per: 30 }]),
        ],
        power: None,
    }),
    // ----- Deep Seals: Ember lines -----
    creature("Coalpip", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 50, color: Fire,
        weakness: Some(Water), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Coal Toss", "", &[Fire], 10, &[]),
            atk("Hot Shove", "Flip a coin. If heads, this attack does 20 more damage.", &[Fire, Colorless], 10, &[AddPerHeads { coins: 1, per: 20 }]),
        ],
        power: None,
    }),
    creature("Coalbrute", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Coalpip"), hp: 80, color: Fire,
        weakness: Some(Water), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Cinder Cough", "Flip a coin. If heads, the defending Hexon is now Confused.", &[Fire], 10, &[Inflict { status: Status::Confused, coin: true }]),
            atk("Furnace Charge", "This Hexon does 20 damage to itself.", &[Fire, Fire, Colorless], 70, &[Recoil(20)]),
        ],
        power: None,
    }),
    creature("Flueling", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 40, color: Fire,
        weakness: Some(Water), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Sooty Puff", "During your opponent's next turn, the defending Hexon must flip heads to attack.", &[Fire], 0, &[Place { placed: Placed::Accuracy, coin: false }]),
            atk("Soot Flick", "", &[Colorless, Colorless], 20, &[]),
        ],
        power: None,
    }),
    creature("Fluestack", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Flueling"), hp: 70, color: Fire,
        weakness: Some(Water), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Stoke", "Search your deck for an Ember energy card and attach it to this Hexon, then shuffle your deck.", &[Fire], 0, &[AttachFromDeck(Fire)]),
            atk("Chimney Blast", "Does 10 damage to each of your opponent's Benched Hexons.", &[Fire, Fire, Colorless], 30, &[BenchDamage { amount: 10, own: false, opponent: true }]),
        ],
        power: None,
    }),
    // ----- Deep Seals: Grove line -----
    creature("Sporeling", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 40, color: Grass,
        weakness: Some(Fire), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Spore Tap", "", &[Grass], 10, &[]),
            atk("Dank Puff", "Flip a coin. If heads, the defending Hexon is now Poisoned.", &[Grass, Colorless], 10, &[Inflict { status: Status::Poisoned, coin: true }]),
        ],
        power: None,
    }),
    creature("Sporecap", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Sporeling"), hp: 70, color: Grass,
        weakness: Some(Fire), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Spore Cloud", "The defending Hexon is now Poisoned.", &[Grass], 0, &[Inflict { status: Status::Poisoned, coin: false }]),
            atk("Cap Bash", "", &[Grass, Colorless], 30, &[]),
        ],
        power: None,
    }),
    creature("Sporethrone", Rare, Creature {
        stage: Stage::Stage2, evolves_from: Some("Sporecap"), hp: 90, color: Grass,
        weakness: Some(Fire), resistance: None, retreat_cost: 2,
        attacks: &[
            atk("Canopy Press", "Does 10 damage to each of your opponent's Benched Hexons.", &[Grass, Colorless, Colorless], 40, &[BenchDamage { amount: 10, own: false, opponent: true }]),
            atk("Overgrow", "Remove 10 damage from each of your Hexons.", &[Grass, Grass, Colorless, Colorless], 70, &[HealAll(10)]),
        ],
        power: Some(Power {
            name: "Root Channel",
            text: "Once during your turn, you may move 1 energy from 1 of your Hexons to another of your Hexons.",
            kind: PowerKind::Activated { effects: &[MoveEnergy], once_per_turn: true, settled_only: false },
        }),
    }),
    // ----- Deep Seals: Grove continuation -----
    creature("Fernstalker", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Fernwhisk"), hp: 70, color: Grass,
        weakness: Some(Fire), resistance: None, retreat_cost: 0,
        attacks: &[
            atk("Frond Flick", "", &[Grass], 20, &[]),
            atk("Coil Frond", "Flip a coin. If heads, the defending Hexon is now Paralyzed.", &[Grass, Colorless, Colorless], 30, &[Inflict { status: Status::Paralyzed, coin: true }]),
        ],
        power: None,
    }),
    // ----- Deep Seals: Storm lines -----
    creature("Galvit", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 50, color: Lightning,
        weakness: Some(Fighting), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Tick", "", &[Lightning], 10, &[]),
            atk("Spark Hop", "Flip a coin. If heads, this attack does 20 more damage.", &[Colorless, Colorless], 10, &[AddPerHeads { coins: 1, per: 20 }]),
        ],
        power: None,
    }),
    creature("Galvanox", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Galvit"), hp: 80, color: Lightning,
        weakness: Some(Fighting), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Arc Fork", "Does 10 damage to 1 of your opponent's Hexons.", &[Lightning, Colorless], 20, &[Snipe(10)]),
            atk("Discharge", "Discard 1 Storm energy card attached to this Hexon.", &[Lightning, Lightning, Colorless], 60, &[DiscardEnergy { color: Lightning, count: 1 }]),
        ],
        power: None,
    }),
    creature("Coilet", Common, Creature {
        stage: Stage::Basic, evolves_from: None, hp: 40, color: Lightning,
        weakness: Some(Fighting), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Coil Nip", "", &[Lightning], 10, &[]),
            atk("Static Wrap", "Flip a coin. If heads, the defending Hexon is now Paralyzed.", &[Lightning, Colorless], 0, &[Inflict { status: Status::Paralyzed, coin: true }]),
        ],
        power: None,
    }),
    creature("Coilserpent", Uncommon, Creature {
        stage: Stage::Stage1, evolves_from: Some("Coilet"), hp: 70, color: Lightning,
        weakness: Some(Fighting), resistance: None, retreat_cost: 1,
        attacks: &[
            atk("Bolt Lash", "Flip a coin. If heads, this attack does 40 damage.", &[Lightning], 0, &[AddPerHeads { coins: 1, per: 40 }]),
            atk("Thunder Coil", "Does 10 damage to each of your opponent's Benched Hexons.", &[Lightning, Lightning, Colorless], 40, &[BenchDamage { amount: 10, own: false, opponent: true }]),
        ],
        power: None,
    }),
    // ----- Deep Seals: Gear -----
    gear("Muffling Moss", Rare,
            "Your opponent's Active Hexon's Power stops working until the end of their next turn.",
            &[Place { placed: Placed::PowersOff, coin: false }]),
    gear("Surveyor's Lens", Common,
            "Look at your opponent's hand until the end of your turn.",
            &[RevealHand]),
    gear("Backfill Cart", Rare,
            "Shuffle 1 of your Benched Hexons and all cards attached to it into your deck.",
            &[BenchToDeck]),
    gear("Sifting Tray", Common,
            "Look at the top 3 cards of your deck, put them back in any order, then draw a card.",
            &[Arrange(3), Draw(1)]),
    gear("Siphon Cord", Uncommon,
            "Move 1 energy from 1 of your Hexons to another of your Hexons.",
            &[MoveEnergy]),
    gear("Salvage Winch", Uncommon,
            "Discard the energy card last attached to your Active Hexon. Put up to 2 basic energy cards from your discard pile into your hand.",
            &[DiscardEnergy { color: Colorless, count: 1 }, Recover(Find::BasicEnergy), Recover(Find::BasicEnergy)]),
    gear("Pit Prop", Uncommon,
            "During your opponent's next turn, your Active Hexon takes 30 less damage from attacks.",
            &[Protect { shield: Shield::Reduce(30), coin: false }]),
    gear("Sealstone Slab", Uncommon,
            "During your opponent's next turn, attacks doing less than 40 damage to your Active Hexon do no damage to it.",
            &[Protect { shield: Shield::PreventBelow(40), coin: false }]),
    gear("Ache Thread", Rare,
            "Move 20 damage from 1 of your opponent's Hexons to another of their Hexons. This can't knock it out.",
            &[MoveDamage { amount: 20 }]),
    gear("Digger's Haversack", Uncommon,
            "Search your deck for a basic energy card, put it into your hand, shuffle your deck, then draw a card.",
            &[Search(Find::BasicEnergy), Draw(1)]),
    // ----- Deep Seals: special energy -----
    energy("Faultline Energy", Rare, EnergyCard::AnyColourWeakStone),
    energy("Stillwater Energy", Uncommon, EnergyCard::StatusWard),
    energy("Lodestar Energy", Uncommon, EnergyCard::Drawing),
];

/// Whether `name` branches: its awakenings are of more than one colour (Blankin
/// takes a face).
pub fn branches(name: &str) -> bool {
    let mut colors = CARDS
        .iter()
        .filter_map(|c| c.creature())
        .filter(|cr| cr.evolves_from == Some(name))
        .map(|cr| cr.color);
    let first = colors.next();
    colors.any(|c| Some(c) != first)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::card_id;

    #[test]
    fn set_is_valid() {
        assert_eq!(crate::card::validate_cards(CARDS), Ok(()));
    }

    /// Evolutions are rarer than Basics (Stage 2 always Rare), and every
    /// booster tier has cards.
    #[test]
    fn rarity_follows_stage() {
        for c in CARDS {
            match c.creature().map(|cr| cr.stage) {
                Some(Stage::Stage1) => assert!(c.rarity >= Uncommon, "{}", c.name),
                Some(Stage::Stage2) => assert_eq!(c.rarity, Rare, "{}", c.name),
                _ => {}
            }
        }
        for r in [Rarity::Energy, Common, Uncommon, Rare] {
            assert!(CARDS.iter().any(|c| c.rarity == r), "no {r:?} card");
        }
    }

    /// Every colour has a full Basic → Stage 1 → Stage 2 line, and every
    /// evolution's chain reaches a Basic of the same colour in the set.
    #[test]
    fn every_colour_has_a_full_line() {
        for color in crate::Color::ALL {
            let full = CARDS.iter().any(|c| {
                let Some(top) = c.creature().filter(|cr| cr.color == color) else {
                    return false;
                };
                let mut stage = top;
                let mut depth = 0;
                while let Some(from) = stage.evolves_from {
                    stage = crate::card::card(card_id(from).unwrap())
                        .creature()
                        .unwrap();
                    depth += 1;
                }
                depth == 2 && stage.stage == Stage::Basic
            });
            assert!(full, "{color:?} has no Stage 2 line");
        }
    }

    /// The 0.4.0 set: about 70 creatures, 25 Gear cards, 6 basic energies and
    /// the special energy; at least 9 creatures per colour.
    #[test]
    fn set_size_by_kind() {
        let creatures = CARDS.iter().filter(|c| c.creature().is_some()).count();
        let gears = CARDS
            .iter()
            .filter(|c| matches!(c.kind, CardKind::Gear(_)))
            .count();
        assert_eq!((creatures, gears, CARDS.len()), (184, 46, 244));
        for color in crate::Color::ALL {
            let n = CARDS
                .iter()
                .filter(|c| c.creature().is_some_and(|cr| cr.color == color))
                .count();
            assert!(n >= 9, "{color:?}: {n} creatures");
        }
    }

    /// The five lines the base set extends: one card awakens from each.
    #[test]
    fn the_extended_lines_have_one_awakening_each() {
        for name in ["Ohmrunner", "Galeheron", "Waxwick", "Frosteel", "Gloamowl"] {
            let n = CARDS
                .iter()
                .filter(|c| c.creature().is_some_and(|cr| cr.evolves_from == Some(name)))
                .count();
            assert_eq!(n, 1, "{name}");
        }
    }

    #[test]
    fn basic_energy_by_colour() {
        assert_eq!(basic_energy(Fire), Some(FIRE_ENERGY));
        assert_eq!(basic_energy(Psychic), Some(PSYCHIC_ENERGY));
        assert_eq!(basic_energy(Colorless), None);
    }

    /// Every constant names the card at its index.
    #[test]
    fn constants_match_names() {
        #[rustfmt::skip]
        let named = [
            (CINDREL, "Cindrel"), (FLARROW, "Flarrow"), (PYREQUILL, "Pyrequill"),
            (KNOLLOP, "Knollop"), (KNOLLGRIM, "Knollgrim"), (TUSKLET, "Tusklet"),
            (GRITFANG, "Gritfang"), (PUDDOCK, "Puddock"), (BROOKHORN, "Brookhorn"),
            (TIDEMAW, "Tidemaw"), (SHELLMOTE, "Shellmote"), (WISPUN, "Wispun"),
            (WISPELLE, "Wispelle"), (GLIMMOX, "Glimmox"), (SCAMPIT, "Scampit"),
            (TRAIL_COMPASS, "Trail Compass"), (LUCKY_SATCHEL, "Lucky Satchel"),
            (MOSS_POULTICE, "Moss Poultice"), (CLEARWATER_VIAL, "Clearwater Vial"),
            (RELAY_BATON, "Relay Baton"), (SNARE_HOOK, "Snare Hook"),
            (DRAIN_BRUSH, "Drain Brush"), (SPIKE_CHARM, "Spike Charm"),
            (BARK_SHIELD, "Bark Shield"), (RECALL_HORN, "Recall Horn"),
            (BLOOM_SEED, "Bloom Seed"), (UNWIND_SPRAY, "Unwind Spray"),
            (GRASS_ENERGY, "Grass Energy"), (FIRE_ENERGY, "Fire Energy"),
            (WATER_ENERGY, "Water Energy"), (LIGHTNING_ENERGY, "Lightning Energy"),
            (FIGHTING_ENERGY, "Fighting Energy"), (PSYCHIC_ENERGY, "Psychic Energy"),
            (TWOFOLD_ENERGY, "Twofold Energy"),
            (SPRIGGET, "Sprigget"),
            (THORNBUCK, "Thornbuck"),
            (ELDERHART, "Elderhart"),
            (MIREBUD, "Mirebud"),
            (BOGBLOSSOM, "Bogblossom"),
            (BOGCROWN, "Bogcrown"),
            (POLLENPUP, "Pollenpup"),
            (HONEYMANE, "Honeymane"),
            (BRIARHOG, "Briarhog"),
            (FERNWHISK, "Fernwhisk"),
            (ASHPAW, "Ashpaw"),
            (BLAZELYNX, "Blazelynx"),
            (SOLARLYNX, "Solarlynx"),
            (KILNBACK, "Kilnback"),
            (FURNACEBACK, "Furnaceback"),
            (WAXWICK, "Waxwick"),
            (CINDERHORN, "Cinderhorn"),
            (RILLET, "Rillet"),
            (STREAMFIN, "Streamfin"),
            (GULFWYRM, "Gulfwyrm"),
            (KELPUP, "Kelpup"),
            (KELPWARDEN, "Kelpwarden"),
            (FROSTEEL, "Frosteel"),
            (SPARKIT, "Sparkit"),
            (ARCFANG, "Arcfang"),
            (FULGUREX, "Fulgurex"),
            (BUZZLET, "Buzzlet"),
            (HIVEVOLT, "Hivevolt"),
            (OHMLET, "Ohmlet"),
            (OHMRUNNER, "Ohmrunner"),
            (STORMOX, "Stormox"),
            (ZIPPET, "Zippet"),
            (FLASHFIN, "Flashfin"),
            (KNOLLOSSUS, "Knollossus"),
            (BRAWLET, "Brawlet"),
            (IRONBRAWL, "Ironbrawl"),
            (SHALEPUP, "Shalepup"),
            (SHALEHOUND, "Shalehound"),
            (CRAGMASTIFF, "Cragmastiff"),
            (BOULDERGUT, "Bouldergut"),
            (WRAITHELLE, "Wraithelle"),
            (DOZEL, "Dozel"),
            (SOMNITAR, "Somnitar"),
            (HEXLET, "Hexlet"),
            (HEXMAGE, "Hexmage"),
            (HEXARCH, "Hexarch"),
            (GLOAMOWL, "Gloamowl"),
            (BURROWBIT, "Burrowbit"),
            (WARRENBUCK, "Warrenbuck"),
            (WARRENKING, "Warrenking"),
            (PECKLET, "Pecklet"),
            (GALEHERON, "Galeheron"),
            (ECHOPUP, "Echopup"),
            (HAULOX, "Haulox"),
            (POCKETMOUSE, "Pocketmouse"),
            (MENDLARK, "Mendlark"),
            (DOWSING_ROD, "Dowsing Rod"),
            (FIELD_GUIDE, "Field Guide"),
            (ASH_SIFTER, "Ash Sifter"),
            (SCRAP_LEDGER, "Scrap Ledger"),
            (CLEAN_SLATE, "Clean Slate"),
            (GROVE_BALM, "Grove Balm"),
            (CHARGE_COIL, "Charge Coil"),
            (JOLT_WIRE, "Jolt Wire"),
            (STATIC_NET, "Static Net"),
            (SMOKE_PELLET, "Smoke Pellet"),
            (VENOM_DART, "Venom Dart"),
            (WIDE_SATCHEL, "Wide Satchel"),
            (HEARTY_BROTH, "Hearty Broth"),
            (THISTLEWICK, "Thistlewick"),
            (BRINEMOTH, "Brinemoth"),
            (KILNFOX, "Kilnfox"),
            (SQUALLKITE, "Squallkite"),
            (SLATEBROW, "Slatebrow"),
            (MOONMOTH, "Moonmoth"),
            (HEXCREST, "Hexcrest"),
            (OHMARCH, "Ohmarch"),
            (VORTEGRET, "Vortegret"),
            (CANDLECREST, "Candlecrest"),
            (RIMEMORAY, "Rimemoray"),
            (GLOAMWARDEN, "Gloamwarden"),
            (PADDED_GLOVES, "Padded Gloves"),
            (NURSING_BASKET, "Nursing Basket"),
            (CHALK_ALMANAC, "Chalk Almanac"),
            (BLANKIN, "Blankin"),
            (BUNDLET, "Bundlet"),
            (PACKRAM, "Packram"),
            (CARAVOX, "Caravox"),
            (HAILPUP, "Hailpup"),
            (HORNHOUND, "Hornhound"),
            (POSTKID, "Postkid"),
            (WAYMARKER, "Waymarker"),
            (QUILTLET, "Quiltlet"),
            (QUILTUSK, "Quiltusk"),
            (KETTLET, "Kettlet"),
            (KETTLEBUCK, "Kettlebuck"),
            (SPOOLIT, "Spoolit"),
            (TETHERFOX, "Tetherfox"),
            (CHIMELET, "Chimelet"),
            (BROLLET, "Brollet"),
            (MOSSMUZZLE, "Mossmuzzle"),
            (EMBERFELT, "Emberfelt"),
            (BRIMFELT, "Brimfelt"),
            (ZAPFELT, "Zapfelt"),
            (CAIRNFELT, "Cairnfelt"),
            (DREAMFELT, "Dreamfelt"),
            (SEEDPEDLAR, "Seedpedlar"),
            (LAMPWALKER, "Lampwalker"),
            (FERRYCRANE, "Ferrycrane"),
            (STORMCOURIER, "Stormcourier"),
            (CAIRNPILGRIM, "Cairnpilgrim"),
            (NIGHTMINSTREL, "Nightminstrel"),
            (CHERTKIT, "Chertkit"),
            (CHERTMANE, "Chertmane"),
            (TINDERTOAD, "Tindertoad"),
            (BONFROG, "Bonfrog"),
            (FORDLING, "Fordling"),
            (FORDSTRIDER, "Fordstrider"),
            (DRIPSNAIL, "Dripsnail"),
            (SPATESNAIL, "Spatesnail"),
            (GRAVELKID, "Gravelkid"),
            (SCARPRAM, "Scarpram"),
            (MILESTUB, "Milestub"),
            (MILESTRODE, "Milestrode"),
            (HEDGELING, "Hedgeling"),
            (HEDGESTAG, "Hedgestag"),
            (WIREWREN, "Wirewren"),
            (PYLONHAWK, "Pylonhawk"),
            (YAWNLING, "Yawnling"),
            (NODDERVANE, "Noddervane"),
            (MEADOWMANE, "Meadowmane"),
            (BRAMBLEBORE, "Bramblebore"),
            (SWARMSPIRE, "Swarmspire"),
            (THUNDERYOKE, "Thunderyoke"),
            (REVERIARCH, "Reveriarch"),
            (PRISMOX, "Prismox"),
            (CARAVAN_WHISTLE, "Caravan Whistle"),
            (BARTER_BLANKET, "Barter Blanket"),
            (HOMEWARD_LANTERN, "Homeward Lantern"),
            (SECOND_WIND_FLASK, "Second Wind Flask"),
            (ROADSIDE_SALVE, "Roadside Salve"),
            (PILGRIMS_ATLAS, "Pilgrim's Atlas"),
            (FOLDED_ROAD_MAP, "Folded Road Map"),
            (CAMP_STEW, "Camp Stew"),
            (WAYSTONE_ENERGY, "Waystone Energy"),
            (BOOMERANG_ENERGY, "Boomerang Energy"),
            (CAMPFIRE_ENERGY, "Campfire Energy"),
            (ROOTED_ENERGY, "Rooted Energy"),
            (RIDGED_SHARD, "Ridged Shard"),
            (GLOWING_SHARD, "Glowing Shard"),
            (LODECRAWL, "Lodecrawl"),
            (LODECOLOSSUS, "Lodecolossus"),
            (LANTERNEWT, "Lanternewt"),
            (LANTERNWYRM, "Lanternwyrm"),
            (WEIRSHELL, "Weirshell"),
            (BASTIONAP, "Bastionap"),
            (WELLDROWSE, "Welldrowse"),
            (BELLSLUMBER, "Bellslumber"),
            (KILNDOZE, "Kilndoze"),
            (RINGSLEEP, "Ringsleep"),
            (RODROOST, "Rodroost"),
            (SEAMKIN, "Seamkin"),
            (SEAMBURROW, "Seamburrow"),
            (STRATAKING, "Strataking"),
            (ADITLING, "Aditling"),
            (ADITGUARD, "Aditguard"),
            (DRILLET, "Drillet"),
            (DRILLMAW, "Drillmaw"),
            (ANVILBRAWL, "Anvilbrawl"),
            (GEODEGUT, "Geodegut"),
            (LUMLET, "Lumlet"),
            (LUMSHADE, "Lumshade"),
            (LUMARBITER, "Lumarbiter"),
            (DUSTFLY, "Dustfly"),
            (DUSTSEER, "Dustseer"),
            (MURMURKIN, "Murmurkin"),
            (MURMURMAW, "Murmurmaw"),
            (GLOAMREGENT, "Gloamregent"),
            (SILTFRY, "Siltfry"),
            (SILTGILL, "Siltgill"),
            (SILTLORD, "Siltlord"),
            (CLAMLET, "Clamlet"),
            (CLAMVAULT, "Clamvault"),
            (WEIRLET, "Weirlet"),
            (WEIREEL, "Weireel"),
            (COALPIP, "Coalpip"),
            (COALBRUTE, "Coalbrute"),
            (FLUELING, "Flueling"),
            (FLUESTACK, "Fluestack"),
            (SPORELING, "Sporeling"),
            (SPORECAP, "Sporecap"),
            (SPORETHRONE, "Sporethrone"),
            (FERNSTALKER, "Fernstalker"),
            (GALVIT, "Galvit"),
            (GALVANOX, "Galvanox"),
            (COILET, "Coilet"),
            (COILSERPENT, "Coilserpent"),
            (MUFFLING_MOSS, "Muffling Moss"),
            (SURVEYORS_LENS, "Surveyor's Lens"),
            (BACKFILL_CART, "Backfill Cart"),
            (SIFTING_TRAY, "Sifting Tray"),
            (SIPHON_CORD, "Siphon Cord"),
            (SALVAGE_WINCH, "Salvage Winch"),
            (PIT_PROP, "Pit Prop"),
            (SEALSTONE_SLAB, "Sealstone Slab"),
            (ACHE_THREAD, "Ache Thread"),
            (DIGGERS_HAVERSACK, "Digger's Haversack"),
            (FAULTLINE_ENERGY, "Faultline Energy"),
            (STILLWATER_ENERGY, "Stillwater Energy"),
            (LODESTAR_ENERGY, "Lodestar Energy"),
        ];
        assert_eq!(named.len(), CARDS.len());
        for (id, name) in named {
            assert_eq!(card_id(name), Some(id), "{name}");
        }
    }

    /// Every attack has a cost and text for any effect; every creature has an
    /// attack; evolutions keep their colour. Creature names never reuse a
    /// fixture name (evolution looks names up in the fixtures first under test).
    #[test]
    fn cards_are_consistent() {
        for c in CARDS {
            let Some(cr) = c.creature() else { continue };
            assert!(
                !crate::fixtures::CARDS.iter().any(|f| f.name == c.name),
                "{} clashes with a fixture card",
                c.name
            );
            assert!(!cr.attacks.is_empty(), "{} has no attack", c.name);
            for a in cr.attacks {
                assert!(!a.cost.is_empty(), "{}: {} has no cost", c.name, a.name);
                assert!(
                    a.effects.is_empty() || !a.text.is_empty(),
                    "{}: {} needs text",
                    c.name,
                    a.name
                );
            }
            if let Some(from) = cr.evolves_from {
                let below = crate::card::card(card_id(from).unwrap())
                    .creature()
                    .unwrap();
                // Blankin, the branching Basic, takes its colour on awakening.
                if from != "Blankin" {
                    assert_eq!(below.color, cr.color, "{} changes colour", c.name);
                }
                assert!(below.hp < cr.hp, "{} loses HP when evolving", c.name);
            }
        }
    }
}

/// The value budget (`docs/BALANCE.md`, "Value budget"): every creature is
/// scored in damage-equivalents (10 = 10 damage = 10 HP) against the curve
/// for its stage, so a new or changed card can't drift off the curve. The
/// deck builder ranks Hexons and Gear cards with it too.
#[cfg_attr(not(test), allow(dead_code))]
pub mod budget {
    use super::*;
    use crate::condition::{Placed, Shield, Status};
    use crate::effect::Effect;

    /// Expected damage of a vanilla attack, by stage (Basic, Stage 1,
    /// Stage 2) and energy cost (1, 2, 3, 4+).
    const CURVE: [[i32; 4]; 3] = [[10, 20, 40, 50], [10, 20, 50, 60], [10, 30, 50, 80]];
    /// Median HP and retreat cost by stage.
    const HP: [i32; 3] = [50, 80, 100];
    const RETREAT: [i32; 3] = [1, 1, 2];
    /// How far above the curve a card may sit, by role (about the classic
    /// sets' 90th percentile on the same scale), and the floor for all.
    const CEILING: i32 = 40;
    const SUPPORT_CEILING: i32 = 30;
    const FLOOR: i32 = -20;
    /// Off-budget on purpose, each with its reason. Keep this list short.
    const ACCEPTED: &[(&str, &str)] =
        &[("Hexcrest", "the champion's promo: one copy, earned last")];
    /// A main attacker this far above the attack curve needs a drawback.
    const DRAWBACK_AT: i32 = 20;

    fn stage(s: Stage) -> usize {
        match s {
            Stage::Basic => 0,
            Stage::Stage1 => 1,
            Stage::Stage2 => 2,
        }
    }

    /// Damage-equivalent of one effect; drawbacks are negative.
    pub fn effect_value(e: &Effect) -> i32 {
        use Effect::*;
        let status = |s: &Status| match s {
            Status::Paralyzed | Status::DoublePoisoned => 20,
            _ => 10,
        };
        let coin = |v: i32, c: bool| if c { v / 2 } else { v };
        match e {
            AddPerHeads { coins, per } => i32::from(*coins) * i32::from(*per) / 2,
            AddPerDamage { .. } | AddPerBench { .. } | DoubleNextAttack | OwnResistance(_) => 10,
            IgnoreWeaknessResistance => 5,
            Recoil(x) => -i32::from(*x) / 2,
            BenchDamage {
                amount,
                own,
                opponent,
            } => {
                let a = i32::from(*amount);
                (if *opponent { a * 3 / 2 } else { 0 }) - (if *own { a / 2 } else { 0 })
            }
            Snipe(x) => i32::from(*x),
            Inflict { status: s, coin: c } => coin(status(s), *c),
            InflictSelf(_) => -10,
            Cure { .. } | SwitchSelf => 5,
            Protect { shield, coin: c } => coin(
                match shield {
                    Shield::PreventDamage | Shield::PreventAll => 30,
                    Shield::Reduce(x) => i32::from(*x) / 2,
                    // Zeroes every hit under the threshold: most attacks, so close to PreventDamage.
                    Shield::PreventBelow(_) => 30,
                    // Budget scale; the AI prices these on its own scale (ai.rs AI_HALVE_PRICE).
                    Shield::Halve => 20,
                    Shield::CounterKo => 15,
                },
                *c,
            ),
            Place { placed, coin: c } => coin(
                match placed {
                    Placed::CantAttack => 20,
                    Placed::Weaken(x) => i32::from(*x) / 2,
                    Placed::CantRetreat => 5,
                    Placed::Accuracy | Placed::DisabledAttack(_) | Placed::PowersOff => 10,
                },
                *c,
            ),
            // A snipe that also heals what it took from, but needs damage to move.
            MoveDamage { amount } => i32::from(*amount),
            MoveEnergy | BenchToDeck => 10,
            // Information only.
            RevealHand => 5,
            DisableAttack | GearLock | DefenderWeakness(_) => 10,
            DiscardEnergy { count, .. } => -10 * i32::from(*count),
            DiscardAllEnergy | OnceWhileInPlay => -30,
            DiscardDefenderEnergy | AttachFromDeck(_) => 20,
            SwitchDefender {
                chooser_is_attacker,
            } => {
                if *chooser_is_attacker {
                    20
                } else {
                    5
                }
            }
            Heal(x) => i32::from(*x) / 2,
            HealAll(x) => i32::from(*x),
            Draw(n) => 10 * i32::from(*n),
            Search(_) | Recover(_) => 15,
            // A recover that also develops the board, with damage already on it.
            BenchFromDiscard => 15,
            // Orders the next draws without adding a card.
            Arrange(_) => 10,
            // A Hexon swapped for the one needed: a narrower search.
            Trade => 10,
            // Saves a Benched Hexon from the board (a heal-like reset) at the cost of a tempo.
            PickUp => 10,
            // Like Draw, with a bonus that grows when behind: priced at its floor plus a margin.
            DrawPerPrizeTaken { base } => 10 * i32::from(*base) + 10,
            // A free Basic on the Bench: a search that also develops the board.
            BenchFromDeck(_) => 20,
            CopyAttack => 30,
            // Recolours the holder: a utility, close to free.
            SetOwnColor(_) => 5,
            // Gear: +10 stays attached to the own Active.
            AttachPlus10 => 10,
            // Gear: −20 on a creature the player picks: a drawback for its target.
            AttachMinus20 => 20,
            // The defender goes back a stage and the top card goes to hand: a tempo tech.
            Devolve => 15,
            // A Stage 2 goes straight onto a settled Basic: a fast-evolve engine.
            StageSkip => 20,
            // Discards the whole hand: a drawback for whoever plays it.
            DiscardHand => -20,
        }
    }

    fn power_value(p: &PowerKind) -> i32 {
        match p {
            // One extra attachment a turn (R-ENERGY-02), from the hand.
            PowerKind::FreeAttach(_) => 30,
            PowerKind::RetreatReducer | PowerKind::StatusImmune => 10,
            PowerKind::Retaliate => 15,
            // Stops every other Power, both sides': a tech, worth less than a lock.
            PowerKind::Blocker => 15,
            // Nobody evolves while it is in play.
            PowerKind::EvolutionLock => 25,
            // Prevents any hit of at least this much: half its threshold.
            PowerKind::PreventAtLeast(n) => i32::from(*n) / 2,
            PowerKind::HalveDamage => 25,
            PowerKind::ShieldFromEvolved => 30,
            // A coin: half of the damage it blocks, on average.
            PowerKind::CoinPrevention => 15,
            PowerKind::OnPlay(effects) => effects.iter().map(effect_value).sum(),
            // Used every turn: worth about two uses, less if it must wait a turn.
            PowerKind::Activated {
                effects,
                settled_only,
                ..
            } => {
                let v = 2 * effects.iter().map(effect_value).sum::<i32>();
                if *settled_only {
                    v * 3 / 4
                } else {
                    v
                }
            }
        }
    }

    #[derive(Debug, PartialEq)]
    pub enum Role {
        Attacker,
        Wall,
        Support,
        Engine,
        Tech,
    }

    pub struct Score {
        pub hp: i32,
        pub attack: i32,
        pub power: i32,
        pub rest: i32,
        pub drawback: bool,
        pub role: Role,
    }

    impl Score {
        pub fn total(&self) -> i32 {
            self.hp + self.attack + self.power + self.rest
        }
    }

    /// The score of one creature: HP, its best attack against the curve,
    /// its Power, retreat, weakness and resistance.
    pub fn score(cr: &Creature) -> Score {
        let s = stage(cr.stage);
        let value = |a: &Attack| {
            i32::from(a.damage) + a.effects.iter().map(effect_value).sum::<i32>()
                - CURVE[s][a.cost.len().clamp(1, 4) - 1]
        };
        // The main attack is the dearest one; a second attack adds half its surplus.
        let best = cr
            .attacks
            .iter()
            .max_by_key(|a| (a.cost.len(), value(a)))
            .unwrap();
        let other = cr
            .attacks
            .iter()
            .filter(|a| !std::ptr::eq(*a, best))
            .map(|a| value(a).max(0) / 2)
            .max()
            .unwrap_or(0);
        let effects_lead = best
            .effects
            .iter()
            .map(effect_value)
            .filter(|&v| v > 0)
            .sum::<i32>()
            > i32::from(best.damage);
        let power = cr.power.as_ref().map_or(0, |p| power_value(&p.kind));
        let hp = i32::from(cr.hp) - HP[s];
        let attack = value(best) + other;
        let role = match cr.power.as_ref().map(|p| p.kind) {
            Some(PowerKind::FreeAttach(_) | PowerKind::OnPlay(_)) => Role::Engine,
            Some(PowerKind::Activated { effects, .. })
                if effects
                    .iter()
                    .any(|e| matches!(e, Effect::Draw(_) | Effect::AttachFromDeck(_))) =>
            {
                Role::Engine
            }
            Some(PowerKind::Retaliate | PowerKind::RetreatReducer | PowerKind::StatusImmune) => {
                Role::Tech
            }
            _ if best.effects.iter().any(|e| matches!(e, Effect::CopyAttack)) => Role::Tech,
            _ if hp >= 20
                && (value(best) <= 0
                    || cr.attacks.iter().flat_map(|a| a.effects).any(|e| {
                        matches!(
                            e,
                            Effect::Protect { .. } | Effect::Heal(_) | Effect::HealAll(_)
                        )
                    })) =>
            {
                Role::Wall
            }
            _ if effects_lead => Role::Support,
            _ => Role::Attacker,
        };
        Score {
            hp,
            attack,
            power,
            rest: 5 * (RETREAT[s] - i32::from(cr.retreat_cost))
                + if cr.weakness.is_none() { 10 } else { 0 }
                + if cr.resistance.is_some() { 10 } else { 0 },
            drawback: cr
                .attacks
                .iter()
                .flat_map(|a| a.effects)
                .any(|e| effect_value(e) < 0 || matches!(e, Effect::BenchDamage { own: true, .. })),
            role,
        }
    }

    /// Prints the table (`-- --nocapture`) and fails on a card off its budget.
    #[cfg(test)]
    /// R-EFFECT-12: the order is asked before anything in the list resolves,
    /// so `Arrange` is a Gear card's first effect and no attack's.
    #[test]
    fn arrange_is_only_ever_a_gear_cards_first_effect() {
        let late = |e: &[Effect]| e.iter().skip(1).any(|e| matches!(e, Effect::Arrange(_)));
        for c in CARDS {
            match &c.kind {
                CardKind::Gear(t) => assert!(!late(t.effects), "{}", c.name),
                CardKind::Creature(x) => assert!(
                    !x.attacks
                        .iter()
                        .any(|a| a.effects.iter().any(|e| matches!(e, Effect::Arrange(_)))),
                    "{}",
                    c.name
                ),
                _ => {}
            }
        }
    }

    #[test]
    fn every_creature_is_within_its_budget() {
        let mut off = vec![];
        for c in CARDS {
            let Some(cr) = c.creature() else { continue };
            let sc = score(cr);
            let t = sc.total();
            println!(
                "{:12} {:?} {:9} hp {:+4} atk {:+4} pow {:+4} rest {:+4} = {:+4}{}",
                c.name,
                cr.stage,
                format!("{:?}", sc.role),
                sc.hp,
                sc.attack,
                sc.power,
                sc.rest,
                t,
                if sc.drawback { "  (drawback)" } else { "" }
            );
            let ceiling = match sc.role {
                Role::Attacker | Role::Wall => CEILING,
                _ => SUPPORT_CEILING,
            };
            if ACCEPTED.iter().any(|(n, _)| *n == c.name) {
                continue;
            }
            if t > ceiling || t < FLOOR {
                off.push(format!(
                    "{} {t:+} (role {:?}, limit {FLOOR}..{ceiling})",
                    c.name, sc.role
                ));
            }
            if sc.role == Role::Attacker && sc.attack > DRAWBACK_AT && !sc.drawback {
                off.push(format!(
                    "{}: attack {:+} with no drawback",
                    c.name, sc.attack
                ));
            }
            if matches!(sc.role, Role::Wall | Role::Support) && sc.attack > 10 {
                off.push(format!(
                    "{}: a {:?} more than 10 above the attack curve",
                    c.name, sc.role
                ));
            }
            if sc.role == Role::Engine && sc.hp > 0 {
                off.push(format!("{}: an engine above its stage's HP", c.name));
            }
        }
        assert!(off.is_empty(), "off budget:\n{}", off.join("\n"));
    }

    /// The budget's score of a plain Basic Hexon carrying `kind` as its Power.
    #[cfg(test)]
    fn with_power(kind: PowerKind) -> Score {
        const JAB: &[Attack] = &[Attack {
            name: "Jab",
            text: "",
            cost: &[crate::card::Color::Fire],
            damage: 10,
            effects: &[],
        }];
        score(&Creature {
            stage: Stage::Basic,
            evolves_from: None,
            hp: 50,
            color: crate::card::Color::Fire,
            weakness: None,
            resistance: None,
            retreat_cost: 1,
            attacks: JAB,
            power: Some(Power {
                name: "Test",
                text: "",
                kind,
            }),
        })
    }

    /// Every dormant hook has its own price, none falls through to the catch-all 20.
    #[cfg(test)]
    #[test]
    fn dormant_hooks_are_priced() {
        assert_eq!(with_power(PowerKind::Blocker).power, 15);
        assert_eq!(with_power(PowerKind::EvolutionLock).power, 25);
        assert_eq!(with_power(PowerKind::PreventAtLeast(40)).power, 20);
        assert_eq!(with_power(PowerKind::PreventAtLeast(60)).power, 30);
        assert_eq!(with_power(PowerKind::HalveDamage).power, 25);
        assert_eq!(with_power(PowerKind::ShieldFromEvolved).power, 30);
        assert_eq!(with_power(PowerKind::CoinPrevention).power, 15);
        let protect = |shield| Effect::Protect {
            shield,
            coin: false,
        };
        assert_eq!(effect_value(&protect(Shield::Halve)), 20);
        assert_eq!(effect_value(&protect(Shield::PreventBelow(40))), 30);
        assert_eq!(effect_value(&protect(Shield::CounterKo)), 15);
        assert_eq!(
            effect_value(&Effect::SetOwnColor(crate::card::Color::Fire)),
            5
        );
        assert_eq!(effect_value(&Effect::IgnoreWeaknessResistance), 5);
        assert_eq!(effect_value(&Effect::BenchFromDiscard), 15);
        assert_eq!(effect_value(&Effect::Arrange(4)), 10);
        assert_eq!(
            effect_value(&Effect::OwnResistance(crate::card::Color::Fire)),
            10
        );
    }
}

#[cfg(test)]
mod resistance_tests {
    use super::*;

    /// Resistances are common enough to matter (15 to 25% of the Hexons), not on every card.
    #[test]
    fn resistance_share_in_band() {
        let creatures: Vec<_> = CARDS.iter().filter_map(|c| c.creature()).collect();
        let with = creatures
            .iter()
            .filter(|cr| cr.resistance.is_some())
            .count();
        let share = with * 100 / creatures.len();
        assert!(
            (15..=25).contains(&share),
            "resistance share {share}% ({with} of {})",
            creatures.len()
        );
    }

    /// The six errata, by name: the share test counts them but cannot tell which card got one.
    #[test]
    fn errata_resistances_are_pinned() {
        use crate::card::Color::*;
        let errata = [
            ("Shalepup", Lightning),
            ("Burrowbit", Grass),
            ("Kilnfox", Fire),
            ("Echopup", Psychic),
            ("Pocketmouse", Psychic),
            ("Dozel", Fighting),
        ];
        for (name, res) in errata {
            let c = CARDS.iter().find(|c| c.name == name).unwrap();
            assert_eq!(c.creature().unwrap().resistance, Some(res), "{name}");
        }
    }

    /// A Hexon never resists its own weakness: that pairing would cancel its one vulnerability.
    #[test]
    fn no_resistance_to_own_weakness() {
        for c in CARDS {
            let Some(cr) = c.creature() else { continue };
            assert!(
                cr.resistance.is_none() || cr.resistance != cr.weakness,
                "{} resists its own weakness",
                c.name
            );
        }
    }
}

#[cfg(test)]
mod set_mark_tests {
    use super::*;
    use crate::card::card_id;
    use crate::effect::Effect;

    #[test]
    fn every_card_is_in_the_base_set() {
        assert!(ids()
            .take(CROSSROADS_START as usize)
            .all(|id| set_of(id) == SetId::Base));
        assert!(CARDS.len() >= CROSSROADS_START as usize, "{}", CARDS.len());
    }

    #[test]
    fn the_first_crossroads_card_is_in_crossroads() {
        assert_eq!(set_of(CardId(CROSSROADS_START - 1)), SetId::Base);
        assert_eq!(set_of(CardId(CROSSROADS_START)), SetId::Crossroads);
        assert_eq!(set_of(CardId(CROSSROADS_START + 63)), SetId::Crossroads);
    }

    #[test]
    fn the_first_deep_seals_card_is_in_deep_seals() {
        assert_eq!(set_of(CardId(DEEP_SEALS_START - 1)), SetId::Crossroads);
        assert_eq!(set_of(CardId(DEEP_SEALS_START)), SetId::DeepSeals);
    }

    #[test]
    fn a_fixture_id_is_in_the_first_set() {
        assert_eq!(set_of(CardId(CARDS.len() as u16)), SetId::Base);
    }

    #[test]
    fn set_starts_are_strictly_increasing() {
        assert!(SET_STARTS.windows(2).all(|w| w[0].1 < w[1].1));
    }

    /// Crossroads opens with its 16 Neutral Hexons, none of them with a Power
    /// that locks the duel.
    #[test]
    fn crossroads_starts_with_its_neutral_hexons() {
        let ids: Vec<CardId> = ids_in(SetId::Crossroads).collect();
        assert!(ids.len() >= 16);
        for &id in &ids {
            let c = crate::card::card(id);
            assert!(is_released(id), "{}", c.name);
            let kind = c
                .creature()
                .and_then(|cr| cr.power.as_ref())
                .map(|p| p.kind);
            assert!(
                !matches!(kind, Some(PowerKind::Blocker | PowerKind::EvolutionLock)),
                "{} locks",
                c.name
            );
        }
        for &id in &ids[..16] {
            let cr = crate::card::card(id).creature().expect("a Hexon");
            assert_eq!(cr.color, crate::Color::Colorless);
        }
    }

    /// The branching line: one Neutral Basic with one direct awakening per face.
    #[test]
    fn the_branching_basic_takes_each_face() {
        let branching: std::collections::BTreeSet<_> = CARDS
            .iter()
            .map(|c| c.name)
            .filter(|name| branches(name))
            .collect();
        assert_eq!(Vec::from_iter(branching), ["Blankin"]);
        let faces: Vec<_> = CARDS
            .iter()
            .filter_map(|c| c.creature())
            .filter(|cr| cr.evolves_from == Some("Blankin"))
            .map(|cr| (cr.stage, cr.color))
            .collect();
        assert_eq!(faces.len(), 6, "{faces:?}");
        for color in crate::Color::ALL {
            let want = usize::from(color != crate::Color::Colorless);
            let n = faces
                .iter()
                .filter(|&&f| f == (Stage::Stage1, color))
                .count();
            assert_eq!(n, want, "{color:?}");
        }
    }

    /// The designed shape of the whole expansion (`docs/SET_DESIGN.md` §5.1).
    #[test]
    fn crossroads_breakdown() {
        use crate::Color;
        let cards: Vec<&CardDef> = ids_in(SetId::Crossroads).map(crate::card::card).collect();
        let hexons: Vec<(&CardDef, &Creature)> = cards
            .iter()
            .filter_map(|&c| Some((c, c.creature()?)))
            .collect();
        let count = |f: &dyn Fn(&CardDef) -> bool| cards.iter().filter(|c| f(c)).count();

        // Kind.
        let gears = count(&|c| matches!(c.kind, CardKind::Gear(_)));
        let special = count(&|c| matches!(c.kind, CardKind::Energy(_)) && !c.is_basic_energy());
        assert_eq!((cards.len(), hexons.len(), gears, special), (64, 52, 8, 4));

        // Colour, and the branching line: one Neutral Basic, one Awaken 1 per face.
        let kids = |name: &str| -> Vec<&Creature> {
            CARDS
                .iter()
                .filter_map(|c| c.creature())
                .filter(|cr| cr.evolves_from == Some(name))
                .collect()
        };
        let branching: Vec<&CardDef> = hexons
            .iter()
            .filter(|(c, _)| kids(c.name).len() > 1)
            .map(|&(c, _)| c)
            .collect();
        let [root] = branching[..] else {
            panic!("one branching Basic, found {}", branching.len());
        };
        let top = root.creature().unwrap();
        assert_eq!((top.color, top.stage), (Color::Colorless, Stage::Basic));
        assert_eq!(kids(root.name).len(), 6);
        for color in Color::ALL {
            let n = hexons.iter().filter(|(_, cr)| cr.color == color).count();
            let faces = kids(root.name)
                .iter()
                .filter(|cr| cr.color == color && cr.stage == Stage::Stage1)
                .count();
            let want = if color == Color::Colorless {
                (16, 0)
            } else {
                (6, 1)
            };
            assert_eq!((n, faces), want, "{color:?}");
        }

        // Stage.
        let stage = |s: Stage| hexons.iter().filter(|(_, cr)| cr.stage == s).count();
        assert_eq!(
            (
                stage(Stage::Basic),
                stage(Stage::Stage1),
                stage(Stage::Stage2)
            ),
            (24, 24, 4)
        );

        // Line shapes. A continuation is a Crossroads Hexon on a base-set line.
        let continuations = hexons
            .iter()
            .filter(|(_, cr)| {
                let mut from = cr.evolves_from;
                let mut root = None;
                while let Some(name) = from {
                    let id = card_id(name).unwrap();
                    root = Some(id);
                    from = crate::card::card(id).creature().unwrap().evolves_from;
                }
                root.is_some_and(|id| set_of(id) == SetId::Base)
            })
            .count();
        let (mut three, mut two, mut single) = (0, 0, 0);
        for (c, _) in hexons.iter().filter(|(_, cr)| cr.stage == Stage::Basic) {
            match kids(c.name)[..] {
                [] => single += 1,
                [next] => {
                    let deeper = CARDS.iter().any(|d| {
                        d.creature().is_some_and(|x| {
                            x.stage == Stage::Stage2
                                && x.evolves_from
                                    .and_then(card_id)
                                    .and_then(|id| crate::card::card(id).creature())
                                    .is_some_and(|below| std::ptr::eq(below, next))
                        })
                    });
                    if deeper {
                        three += 1;
                    } else {
                        two += 1;
                    }
                }
                _ => {}
            }
        }
        assert_eq!((three, two, single, continuations), (1, 14, 8, 6));

        // Rarity; the Holo Hexons are the Awaken 2s and the six Wayfarers.
        let rarity = |r: Rarity| count(&|c| c.rarity == r);
        assert_eq!(
            (rarity(Common), rarity(Uncommon), rarity(Rare)),
            (18, 32, 14)
        );
        let holo: Vec<&Creature> = hexons
            .iter()
            .filter(|(c, _)| c.rarity == Rare)
            .map(|&(_, cr)| cr)
            .collect();
        assert_eq!(holo.len(), 10);
        assert_eq!(
            holo.iter().filter(|cr| cr.stage == Stage::Stage2).count(),
            4
        );
        for color in Color::ALL {
            let wayfarers = holo
                .iter()
                .filter(|cr| cr.stage == Stage::Basic && cr.color == color)
                .count();
            assert_eq!(
                wayfarers,
                usize::from(color != Color::Colorless),
                "{color:?}"
            );
        }

        // Powers and coin flips.
        assert_eq!(
            hexons.iter().filter(|(_, cr)| cr.power.is_some()).count(),
            8
        );
        let attacks: Vec<&Attack> = hexons.iter().flat_map(|(_, cr)| cr.attacks).collect();
        let coins = attacks
            .iter()
            .filter(|a| {
                a.effects.iter().any(|e| {
                    matches!(
                        e,
                        Effect::AddPerHeads { .. }
                            | Effect::Inflict { coin: true, .. }
                            | Effect::Protect { coin: true, .. }
                            | Effect::Place { coin: true, .. }
                    )
                })
            })
            .count();
        assert!(coins * 5 <= attacks.len(), "{coins} of {}", attacks.len());
    }

    /// Every seal shard is a Gear card played as a Basic, and some Hexon of the
    /// set awakens from it.
    #[test]
    fn each_seal_shard_has_an_awakening() {
        let shards: Vec<&CardDef> = ids_in(SetId::DeepSeals)
            .map(crate::card::card)
            .filter(|c| matches!(c.kind, CardKind::GearBasic(_)))
            .collect();
        assert_eq!(shards.len(), 2);
        for shard in shards {
            let awakens = ids_in(SetId::DeepSeals).any(|id| {
                let c = crate::card::card(id);
                c.creature().and_then(|cr| cr.evolves_from) == Some(shard.name)
            });
            assert!(awakens, "{} has no awakening", shard.name);
        }
    }

    /// The six Sleepers: a Rare Basic per colour, one per deck, no bulkier than
    /// the median Basic, each with its own passive lock or wall.
    #[test]
    fn the_six_sleepers() {
        let sleepers: Vec<(&CardDef, &Creature)> = ids_in(SetId::DeepSeals)
            .map(crate::card::card)
            .filter(|c| c.limit_one)
            .map(|c| (c, c.creature().expect("a Hexon")))
            .collect();
        assert_eq!(sleepers.len(), 6);
        for &(c, cr) in &sleepers {
            assert!(matches!(c.kind, CardKind::Creature(_)), "{}", c.name);
            assert_eq!((c.rarity, cr.stage), (Rare, Stage::Basic), "{}", c.name);
            assert!(budget::score(cr).hp <= 0, "{} is too bulky", c.name);
        }
        for color in crate::Color::ALL {
            let n = sleepers.iter().filter(|(_, cr)| cr.color == color).count();
            let want = usize::from(color != crate::Color::Colorless);
            assert_eq!(n, want, "{color:?}");
        }
        // Each region's seal has its own lock or wall.
        use crate::Color::*;
        for (color, kind) in [
            (Fighting, PowerKind::PreventAtLeast(40)),
            (Psychic, PowerKind::Blocker),
            (Water, PowerKind::HalveDamage),
            (Fire, PowerKind::ShieldFromEvolved),
            (Grass, PowerKind::EvolutionLock),
            (Lightning, PowerKind::CoinPrevention),
        ] {
            assert!(
                sleepers.iter().any(|(_, cr)| cr.color == color
                    && cr.power.as_ref().is_some_and(|p| p.kind == kind)),
                "{color:?} Sleeper lacks {kind:?}"
            );
        }
    }

    /// The designed shape of the whole expansion (`docs/SET_DESIGN.md` §5.2).
    /// The seal shards are Gear cards here, not Hexons.
    #[test]
    fn deep_seals_breakdown() {
        use crate::Color::*;
        let cards: Vec<&CardDef> = ids_in(SetId::DeepSeals).map(crate::card::card).collect();
        let hexons: Vec<(&CardDef, &Creature)> = cards
            .iter()
            .filter_map(|&c| match &c.kind {
                CardKind::Creature(cr) => Some((c, cr)),
                _ => None,
            })
            .collect();
        let count = |f: &dyn Fn(&CardDef) -> bool| cards.iter().filter(|c| f(c)).count();

        // Kind.
        let gears = count(&|c| matches!(c.kind, CardKind::Gear(_) | CardKind::GearBasic(_)));
        let special = count(&|c| matches!(c.kind, CardKind::Energy(_)) && !c.is_basic_energy());
        assert_eq!((cards.len(), hexons.len(), gears, special), (62, 47, 12, 3));

        // Colour.
        let colour = |k| hexons.iter().filter(|(_, cr)| cr.color == k).count();
        assert_eq!(
            [Fighting, Psychic, Water, Fire, Grass, Lightning, Colorless].map(colour),
            [10, 9, 8, 5, 5, 5, 5]
        );

        // Stage. A Sleeper is a one-per-deck Rare Basic.
        let stage = |s: Stage| hexons.iter().filter(|(_, cr)| cr.stage == s).count();
        assert_eq!(
            (
                stage(Stage::Basic),
                stage(Stage::Stage1),
                stage(Stage::Stage2)
            ),
            (20, 19, 8)
        );
        let sleepers = hexons
            .iter()
            .filter(|(c, cr)| cr.stage == Stage::Basic && c.limit_one && c.rarity == Rare)
            .count();
        assert_eq!(sleepers, 6);

        // Line shapes. A relic line starts on a shard, a continuation on an
        // earlier set's Hexon; the others start on a Deep Seals Basic.
        let below = |cr: &Creature| cr.evolves_from.map(|n| card_id(n).unwrap());
        let relic = hexons
            .iter()
            .filter(|(_, cr)| {
                below(cr)
                    .is_some_and(|id| matches!(crate::card::card(id).kind, CardKind::GearBasic(_)))
            })
            .count();
        let continuations = hexons
            .iter()
            .filter(|(_, cr)| {
                let mut root = below(cr);
                while let Some(next) = root.and_then(|id| below(crate::card::card(id).creature()?))
                {
                    root = Some(next);
                }
                root.is_some_and(|id| set_of(id) != SetId::DeepSeals)
            })
            .count();
        let awakenings = |name: &str| -> Vec<&CardDef> {
            hexons
                .iter()
                .filter(|(_, cr)| cr.evolves_from == Some(name))
                .map(|&(c, _)| c)
                .collect()
        };
        let (mut three, mut two, mut single) = (0, 0, 0);
        for (c, _) in hexons.iter().filter(|(_, cr)| cr.stage == Stage::Basic) {
            match awakenings(c.name)[..] {
                [] => single += 1,
                [next] if awakenings(next.name).is_empty() => two += 1,
                [_] => three += 1,
                _ => panic!("{} branches", c.name),
            }
        }
        assert_eq!((relic, three, two, single, continuations), (3, 4, 10, 6, 4));

        // Rarity, the Holo Hexons and the Powers.
        let rarity = |r: Rarity| count(&|c| c.rarity == r);
        assert_eq!(
            (rarity(Common), rarity(Uncommon), rarity(Rare)),
            (16, 28, 18)
        );
        assert_eq!(hexons.iter().filter(|(c, _)| c.rarity == Rare).count(), 14);
        assert_eq!(
            hexons.iter().filter(|(_, cr)| cr.power.is_some()).count(),
            12
        );

        // Spread and snipe in about 20% of attacks; coin flips at 15 to 25%.
        let attacks: Vec<&Attack> = hexons.iter().flat_map(|(_, cr)| cr.attacks).collect();
        let share = |f: fn(&Effect) -> bool| {
            let n = attacks.iter().filter(|a| a.effects.iter().any(f)).count();
            n * 100 / attacks.len()
        };
        let spread = share(|e| matches!(e, Effect::BenchDamage { .. } | Effect::Snipe(_)));
        assert!((15..=25).contains(&spread), "spread {spread}%");
        let coins = share(|e| {
            matches!(
                e,
                Effect::AddPerHeads { .. }
                    | Effect::Inflict { coin: true, .. }
                    | Effect::Protect { coin: true, .. }
                    | Effect::Place { coin: true, .. }
            )
        });
        assert!((15..=25).contains(&coins), "coins {coins}%");
    }

    #[test]
    fn base_set_holds_every_card() {
        assert_eq!(
            ids_in(SetId::Base).count()
                + ids_in(SetId::Crossroads).count()
                + ids_in(SetId::DeepSeals).count(),
            CARDS.len()
        );
    }
}
