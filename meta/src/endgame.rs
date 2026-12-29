//! The post-game, once the Hex Warden is beaten: the Gauntlet and the daily
//! duel.
//!
//! - **Gauntlet**: the six rivals again, in campaign order, with harder decks
//!   ([`GAUNTLET`]) and one deck for the whole run. The deck is fixed by its
//!   [`fingerprint`] when the run starts, so changing it ends the run; so does
//!   a loss. Each rung won gives a pack of that rival's booster and
//!   [`RUNG_PURSE`] Facets, and clearing all six gives [`CLEAR_PACKS`] Wild
//!   packs, [`CLEAR_PURSE`] Facets and the `gauntlet_clear` flag. **Gauntlet
//!   II** ([`GAUNTLET_II`]) is the same run on all three sets, with the same
//!   pay.
//! - **Daily duel**: open to everyone. A day number picks a rival deck and a
//!   game seed ([`daily`]); the first win of the day gives one pack and
//!   [`DAILY_PURSE`] Facets. Turning the date into a day number is the UI's
//!   job.
//!
//! Both keep their state in the world's [`Progress`].

use crate::campaign::{champion, rival, Rival, RIVALS};
use crate::overworld::Progress;
use crate::profile::Profile;
use sixfold_engine::ai::Difficulty;
use sixfold_engine::decks::Prebuilt;
use sixfold_engine::set::*;
use sixfold_engine::CardId;
use sixfold_engine::Rng;
use sixfold_engine::T;

/// Wild packs for clearing the whole Gauntlet.
pub const CLEAR_PACKS: u32 = 3;

/// Facets per Gauntlet rung won, and for clearing it.
pub const RUNG_PURSE: u32 = 40;
pub const CLEAR_PURSE: u32 = 300;

/// Facets for the first daily duel win of the day (with its pack).
pub const DAILY_PURSE: u32 = 100;

/// The flag set by the first Gauntlet clear.
pub const CLEAR_FLAG: &str = "gauntlet_clear";

/// One Gauntlet duel: a rival with a stronger deck than in the campaign.
#[derive(Debug)]
pub struct Rung {
    /// The campaign rival's id.
    pub rival: &'static str,
    pub deck: Prebuilt,
    pub prizes: u8,
    pub difficulty: Difficulty,
}

impl Rung {
    pub fn rival(&self) -> &'static Rival {
        rival(self.rival).expect("a Gauntlet rung names a rival")
    }
}

/// An order-independent fingerprint of a deck's 60 cards.
pub fn fingerprint(cards: &[CardId]) -> u32 {
    let mut ids: Vec<u16> = cards.iter().map(|c| c.0).collect();
    ids.sort_unstable();
    ids.iter().fold(0x811c_9dc5, |h: u32, &id| {
        id.to_le_bytes()
            .iter()
            .fold(h, |h, &b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193))
    })
}

/// The Gauntlet opens to the champion.
pub fn gauntlet_open(p: &Progress) -> bool {
    champion(p)
}

/// The rung at `i` of both ladders end to end: the Gauntlet, then Gauntlet II.
/// A run's saved rung count is such an index, so the save needs nothing new.
fn rung(i: usize) -> Option<&'static Rung> {
    GAUNTLET.iter().chain(&GAUNTLET_II).nth(i)
}

/// The rung the run under way faces next, if a run is under way.
pub fn next_rung(p: &Progress) -> Option<&'static Rung> {
    p.gauntlet().and_then(|(beaten, _)| rung(beaten))
}

/// Where the run under way stands: its ladder (0, or 1 for Gauntlet II) and
/// the rungs beaten on it.
pub fn run_at(p: &Progress) -> Option<(usize, usize)> {
    p.gauntlet()
        .map(|(beaten, _)| (beaten / GAUNTLET.len(), beaten % GAUNTLET.len()))
}

/// Start a run of `ladder` (0, or 1 for Gauntlet II) with this deck (any run
/// under way is dropped). False, and nothing changes, before the Warden falls.
pub fn start_run(p: &mut Progress, deck: &[CardId], ladder: usize) -> bool {
    if !gauntlet_open(p) || ladder > 1 {
        return false;
    }
    p.set_gauntlet(Some((ladder * GAUNTLET.len(), fingerprint(deck))));
    true
}

/// Whether this deck is the one the run under way started with.
pub fn run_deck(p: &Progress, deck: &[CardId]) -> bool {
    p.gauntlet()
        .is_some_and(|(_, print)| print == fingerprint(deck))
}

/// Give up the run under way.
pub fn abandon(p: &mut Progress) {
    p.set_gauntlet(None);
}

/// What a Gauntlet duel did to the run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RungResult {
    pub won: bool,
    /// The run's ladder (0, or 1 for Gauntlet II), known after the run is over.
    pub ladder: usize,
    /// (booster, count) granted; count 0 on a loss.
    pub packs: (usize, u32),
    /// Rungs beaten in this run so far (0 after a loss).
    pub beaten: usize,
    /// The sixth rung fell: the run is over and won.
    pub cleared: bool,
    /// Facets earned.
    pub facets: u32,
}

/// Record the result of the duel against [`next_rung`]. A loss ends the run.
/// None when no run is under way.
pub fn record_rung(p: &mut Progress, profile: &mut Profile, won: bool) -> Option<RungResult> {
    let (beaten, print) = p.gauntlet()?;
    let rung = rung(beaten)?;
    let ladder = beaten / GAUNTLET.len();
    if !won {
        p.set_gauntlet(None);
        return Some(RungResult {
            won,
            ladder,
            packs: (rung.rival().booster, 0),
            beaten: 0,
            cleared: false,
            facets: 0,
        });
    }
    let booster = rung.rival().booster;
    profile.wallet.grant(booster, 1);
    let next = beaten + 1;
    let cleared = next % GAUNTLET.len() == 0;
    // Rungs beaten on this ladder: 1 to 6.
    let beaten = beaten % GAUNTLET.len() + 1;
    let facets = RUNG_PURSE + if cleared { CLEAR_PURSE } else { 0 };
    p.earn(facets);
    if cleared {
        p.set_gauntlet(None);
        p.apply(&format!("flag:{CLEAR_FLAG}"))
            .expect("a valid flag name");
        profile.wallet.grant(crate::booster::WILD, CLEAR_PACKS);
    } else {
        p.set_gauntlet(Some((next, print)));
    }
    Some(RungResult {
        won,
        ladder,
        packs: (booster, 1),
        beaten,
        cleared,
        facets,
    })
}

/// A day's duel: the rival whose deck the AI plays, and the game seed.
#[derive(Debug, Clone, Copy)]
pub struct Daily {
    pub rival: &'static Rival,
    pub seed: u64,
}

/// The duel for day `day` (days since 1970-01-01): the same day always gives
/// the same rival and seed.
pub fn daily(day: u32) -> Daily {
    let mut rng = Rng::new(u64::from(day) ^ 0xda11_d0e1);
    let rival = &RIVALS[rng.below(RIVALS.len() as u32) as usize];
    let seed = u64::from(rng.next_u32()) << 32 | u64::from(rng.next_u32());
    Daily { rival, seed }
}

/// Today's reward is still to win.
pub fn daily_unclaimed(p: &Progress, day: u32) -> bool {
    p.daily() != Some(day)
}

/// Record the daily duel of `day`: the first win that day grants one pack
/// of the rival's booster, returned as its index, and [`DAILY_PURSE`].
pub fn record_daily(p: &mut Progress, profile: &mut Profile, day: u32, won: bool) -> Option<usize> {
    if !won || !daily_unclaimed(p, day) {
        return None;
    }
    p.set_daily(day);
    p.earn(DAILY_PURSE);
    let b = daily(day).rival.booster;
    profile.wallet.grant(b, 1);
    Some(b)
}

/// The Gauntlet, in campaign order: each rival's deck sharpened with their
/// promo card and rarer lines, more prizes, and a stronger AI (Normal for the
/// first two, Hard from Cinza on).
pub static GAUNTLET: [Rung; 6] = [
    Rung {
        rival: "bramble",
        deck: Prebuilt {
            name: T::new("Deep Thicket", "Fourré profond"),
            description: T::new("The full Grove line to Awaken 2, poison and plenty of healing.", "Toute la lignée Bosquet jusqu'à l'Éveil 2, du poison et des soins à foison."),
            list: &[
                (SPRIGGET, 4),
                (THORNBUCK, 3),
                (ELDERHART, 2),
                (MIREBUD, 3),
                (BOGBLOSSOM, 2),
                (BOGCROWN, 1),
                (THISTLEWICK, 2),
                (POLLENPUP, 2),
                (LUCKY_SATCHEL, 3),
                (TRAIL_COMPASS, 2),
                (GROVE_BALM, 2),
                (MOSS_POULTICE, 2),
                (HEARTY_BROTH, 1),
                (SEEDPEDLAR, 2),
                (GRASS_ENERGY, 29),
            ],
        },
        prizes: 4,
        difficulty: Difficulty::Normal,
    },
    Rung {
        rival: "marlo",
        deck: Prebuilt {
            name: T::new("Spring Tide", "Grande marée"),
            description: T::new("Tide up to Awaken 2, a Brinemoth to drag your Bench forward, Dream on the side.", "La Marée jusqu'à l'Éveil 2, une Saumite pour tirer votre Banc en avant, du Songe en appoint."),
            list: &[
                (PUDDOCK, 4),
                (BROOKHORN, 3),
                (TIDEMAW, 2),
                (KELPUP, 2),
                (KELPWARDEN, 2),
                (BRINEMOTH, 2),
                (WISPUN, 3),
                (WISPELLE, 2),
                (LUCKY_SATCHEL, 3),
                (TRAIL_COMPASS, 2),
                (MOSS_POULTICE, 2),
                (DRAIN_BRUSH, 2),
                (FERRYCRANE, 2),
                (WATER_ENERGY, 18),
                (PSYCHIC_ENERGY, 11),
            ],
        },
        prizes: 4,
        difficulty: Difficulty::Normal,
    },
    Rung {
        rival: "cinza",
        deck: Prebuilt {
            name: T::new("White Heat", "Chauffé à blanc"),
            description: T::new("Ember Rush with Kilnfox fanning the flames.", "Ruée ardente, avec Fournard pour attiser les flammes."),
            list: &[
                (CINDREL, 4),
                (FLARROW, 3),
                (PYREQUILL, 2),
                (KNOLLOP, 3),
                (KNOLLGRIM, 2),
                (TUSKLET, 4),
                (GRITFANG, 2),
                (SCAMPIT, 2),
                (KILNFOX, 2),
                (LUCKY_SATCHEL, 4),
                (TRAIL_COMPASS, 2),
                (SPIKE_CHARM, 1),
                (SNARE_HOOK, 2),
                (RELAY_BATON, 1),
                (LAMPWALKER, 2),
                (FIRE_ENERGY, 11),
                (FIGHTING_ENERGY, 10),
                (TWOFOLD_ENERGY, 3),
            ],
        },
        prizes: 5,
        difficulty: Difficulty::Hard,
    },
    Rung {
        rival: "quill",
        deck: Prebuilt {
            name: T::new("Eye of the Storm", "Œil du cyclone"),
            description: T::new("Storm Front with Squallkite paralyzing from the first turn.", "Front orageux, avec Milanorage qui paralyse dès le premier tour."),
            list: &[
                (SPARKIT, 4),
                (ARCFANG, 3),
                (FULGUREX, 2),
                (OHMLET, 3),
                (OHMRUNNER, 2),
                (SQUALLKITE, 2),
                (RILLET, 2),
                (STREAMFIN, 1),
                (GULFWYRM, 1),
                (LUCKY_SATCHEL, 3),
                (TRAIL_COMPASS, 2),
                (JOLT_WIRE, 2),
                (CLEARWATER_VIAL, 2),
                (SNARE_HOOK, 1),
                (DRAIN_BRUSH, 1),
                (WIDE_SATCHEL, 1),
                (DOWSING_ROD, 1),
                (STORMCOURIER, 2),
                (LIGHTNING_ENERGY, 15),
                (WATER_ENERGY, 10),
            ],
        },
        prizes: 5,
        difficulty: Difficulty::Hard,
    },
    Rung {
        rival: "orla",
        deck: Prebuilt {
            name: T::new("Bedrock Deep", "Tréfonds"),
            description: T::new("Bedrock with a Slatebrow wall in front.", "Roche-mère, avec un mur d'Ardoisfront en première ligne."),
            list: &[
                (BRAWLET, 4),
                (IRONBRAWL, 3),
                (SHALEPUP, 4),
                (SHALEHOUND, 3),
                (CRAGMASTIFF, 2),
                (KNOLLOP, 3),
                (KNOLLGRIM, 2),
                (SLATEBROW, 2),
                (LUCKY_SATCHEL, 4),
                (TRAIL_COMPASS, 3),
                (SPIKE_CHARM, 2),
                (BARK_SHIELD, 2),
                (FIELD_GUIDE, 1),
                (HEARTY_BROTH, 1),
                (CAIRNPILGRIM, 2),
                (FIGHTING_ENERGY, 19),
                (TWOFOLD_ENERGY, 3),
            ],
        },
        prizes: 6,
        difficulty: Difficulty::Hard,
    },
    Rung {
        rival: "lumen",
        deck: Prebuilt {
            name: T::new("New Moon", "Nouvelle lune"),
            description: T::new("Moonlit Tide with Moonmoth to sing the opponent to sleep.", "Marée de lune, avec Phalune pour bercer l'adversaire jusqu'au sommeil."),
            list: &[
                (WISPUN, 4),
                (WISPELLE, 3),
                (WRAITHELLE, 2),
                (GLIMMOX, 2),
                (MOONMOTH, 2),
                (DOZEL, 3),
                (SOMNITAR, 2),
                (PUDDOCK, 3),
                (BROOKHORN, 2),
                (LUCKY_SATCHEL, 3),
                (TRAIL_COMPASS, 2),
                (MOSS_POULTICE, 2),
                (DRAIN_BRUSH, 2),
                (BARK_SHIELD, 2),
                (REVERIARCH, 2),
                (PSYCHIC_ENERGY, 14),
                (WATER_ENERGY, 10),
            ],
        },
        prizes: 6,
        difficulty: Difficulty::Hard,
    },
];

/// Gauntlet II (#312): the same six on all three sets, their Sleeper beside
/// them where it helps. A champion's rematch in the world takes these lists too
/// ([`Rival::deck_now`]), at the rival's own prizes and level.
pub static GAUNTLET_II: [Rung; 6] = [
    Rung {
        rival: "bramble",
        deck: Prebuilt {
            name: T::new("Old Roots", "Racines anciennes"),
            description: T::new("The Deepgrove's buried lines, spores and stalkers behind the hedge.", "Les lignées enfouies du Bois-Profond, spores et rôdeurs derrière la haie."),
            list: &[
                (SPRIGGET, 4),
                (THORNBUCK, 3),
                (ELDERHART, 2),
                (THISTLEWICK, 2),
                (POLLENPUP, 2),
                (HONEYMANE, 1),
                (LUCKY_SATCHEL, 3),
                (TRAIL_COMPASS, 2),
                (GROVE_BALM, 2),
                (MOSS_POULTICE, 2),
                (VENOM_DART, 1),
                (HEARTY_BROTH, 1),
                (GRASS_ENERGY, 27),
                (SPORELING, 3),
                (SPORECAP, 2),
                (SPORETHRONE, 1),
                (STILLWATER_ENERGY, 2),
            ],
        },
        prizes: 5,
        difficulty: Difficulty::Hard,
    },
    Rung {
        rival: "marlo",
        deck: Prebuilt {
            name: T::new("Drowned Bell", "La cloche engloutie"),
            description: T::new("The Tide Sleeper's shell in front, silt and clam lines rising behind it.", "La coquille du Dormeur de Marée en tête, les lignées de vase et de palourde derrière."),
            list: &[
                (PUDDOCK, 4),
                (BROOKHORN, 3),
                (TIDEMAW, 2),
                (BRINEMOTH, 2),
                (LUCKY_SATCHEL, 3),
                (TRAIL_COMPASS, 2),
                (MOSS_POULTICE, 2),
                (DRAIN_BRUSH, 2),
                (WATER_ENERGY, 18),
                (PSYCHIC_ENERGY, 11),
                (BELLSLUMBER, 1),
                (SILTFRY, 3),
                (SILTGILL, 2),
                (CLAMLET, 3),
                (CLAMVAULT, 2),
            ],
        },
        prizes: 5,
        difficulty: Difficulty::Hard,
    },
    Rung {
        rival: "cinza",
        deck: Prebuilt {
            name: T::new("Banked Furnace", "Fournaise couvée"),
            description: T::new("Ember Rush with the deep kiln's coals and the Ember Sleeper on watch.", "La ruée ardente avec les braises du four profond et le Dormeur de Braise en sentinelle."),
            list: &[
                (CINDREL, 4),
                (FLARROW, 3),
                (PYREQUILL, 2),
                (TUSKLET, 4),
                (GRITFANG, 2),
                (SCAMPIT, 2),
                (KILNFOX, 2),
                (LUCKY_SATCHEL, 4),
                (TRAIL_COMPASS, 2),
                (SPIKE_CHARM, 2),
                (RELAY_BATON, 1),
                (FIRE_ENERGY, 11),
                (FIGHTING_ENERGY, 10),
                (TWOFOLD_ENERGY, 3),
                (KILNDOZE, 1),
                (COALPIP, 4),
                (COALBRUTE, 3),
            ],
        },
        prizes: 6,
        difficulty: Difficulty::Hard,
    },
    Rung {
        rival: "quill",
        deck: Prebuilt {
            name: T::new("Deep Charge", "Charge profonde"),
            description: T::new("Storm coils from under the Rodspire, paralysis first and the Sleeper's veil.", "Des spirales d'orage de sous l'Aiguille-Foudre, la paralysie d'abord et le voile du Dormeur."),
            list: &[
                (SPARKIT, 4),
                (ARCFANG, 3),
                (FULGUREX, 2),
                (OHMLET, 3),
                (OHMRUNNER, 2),
                (SQUALLKITE, 2),
                (RILLET, 2),
                (STREAMFIN, 1),
                (LUCKY_SATCHEL, 3),
                (TRAIL_COMPASS, 2),
                (JOLT_WIRE, 2),
                (CLEARWATER_VIAL, 2),
                (SNARE_HOOK, 1),
                (DRAIN_BRUSH, 1),
                (LIGHTNING_ENERGY, 15),
                (WATER_ENERGY, 10),
                (RODROOST, 1),
                (GALVIT, 2),
                (GALVANOX, 2),
            ],
        },
        prizes: 6,
        difficulty: Difficulty::Hard,
    },
    Rung {
        rival: "orla",
        deck: Prebuilt {
            name: T::new("Undermine Crew", "L'équipe de la mine"),
            description: T::new("The Stone Sleeper walls the front while the seam lines dig up to Awaken 2.", "Le Dormeur de Roc tient le front pendant que les lignées de filon creusent jusqu'à l'Éveil 2."),
            list: &[
                (BRAWLET, 4),
                (IRONBRAWL, 3),
                (KNOLLOP, 3),
                (KNOLLGRIM, 2),
                (SLATEBROW, 2),
                (LUCKY_SATCHEL, 4),
                (TRAIL_COMPASS, 3),
                (SPIKE_CHARM, 2),
                (BARK_SHIELD, 2),
                (FIELD_GUIDE, 1),
                (HEARTY_BROTH, 1),
                (SNARE_HOOK, 1),
                (FIGHTING_ENERGY, 19),
                (TWOFOLD_ENERGY, 3),
                (SEAMKIN, 4),
                (SEAMBURROW, 3),
                (STRATAKING, 2),
                (BASTIONAP, 1),
            ],
        },
        prizes: 6,
        difficulty: Difficulty::Hard,
    },
    Rung {
        rival: "lumen",
        deck: Prebuilt {
            name: T::new("Still Waters", "Eaux dormantes"),
            description: T::new("The Dream Sleeper's hush over moonlit lines, and damage that wanders.", "Le silence du Dormeur de Songe sur les lignées de lune, et des dégâts qui voyagent."),
            list: &[
                (WISPUN, 4),
                (WISPELLE, 3),
                (WRAITHELLE, 2),
                (GLIMMOX, 2),
                (MOONMOTH, 2),
                (DOZEL, 3),
                (SOMNITAR, 2),
                (PUDDOCK, 3),
                (BROOKHORN, 2),
                (LUCKY_SATCHEL, 3),
                (TRAIL_COMPASS, 2),
                (MOSS_POULTICE, 2),
                (DRAIN_BRUSH, 2),
                (PSYCHIC_ENERGY, 14),
                (WATER_ENERGY, 10),
                (WELLDROWSE, 1),
                (ACHE_THREAD, 2),
                (MUFFLING_MOSS, 1),
            ],
        },
        prizes: 6,
        difficulty: Difficulty::Hard,
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::campaign::record;
    use sixfold_engine::decks::{EMBER_RUSH, STORM_FRONT};
    use sixfold_engine::set::{set_of, SetId};
    use sixfold_engine::validate_deck;

    fn champion_progress() -> (Progress, Profile) {
        let (mut p, mut pr) = (Progress::default(), Profile::new_player());
        for r in &RIVALS {
            record(r, true, &mut p, &mut pr);
        }
        p.settle();
        (p, pr)
    }

    #[test]
    fn gauntlet_decks_are_legal_and_follow_the_campaign_order() {
        let ids: Vec<&str> = GAUNTLET.iter().map(|g| g.rival).collect();
        let campaign: Vec<&str> = RIVALS.iter().filter(|r| r.seal).map(|r| r.id).collect();
        assert_eq!(ids, campaign);
        for (i, g) in GAUNTLET.iter().enumerate() {
            assert_eq!(validate_deck(&g.deck.cards()), Ok(()), "{}", g.deck.name);
            assert!(
                g.deck.cards().contains(&PROMOS[i]),
                "{} lacks its promo",
                g.deck.name
            );
            assert!(g.prizes >= g.rival().prizes, "{} is easier", g.deck.name);
            let rank = |d| {
                [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard]
                    .iter()
                    .position(|&x| x == d)
            };
            assert!(
                rank(g.difficulty) >= rank(g.rival().difficulty),
                "{} plays worse",
                g.deck.name
            );
        }
    }

    /// SET_DESIGN §5.4: the first ladder is rebuilt with Crossroads. At
    /// least 2 cards a list, the floor it gives a campaign rival.
    #[test]
    fn gauntlet_lists_hold_crossroads_cards() {
        for g in &GAUNTLET {
            let n = g
                .deck
                .cards()
                .iter()
                .filter(|&&c| set_of(c) == SetId::Crossroads)
                .count();
            assert!(n >= 2, "{}: {n} Crossroads cards", g.deck.name);
        }
    }

    /// #312 AC1: both the rematch lists and Gauntlet II are legal deck lists
    /// with whole lines and Deep Seals cards.
    #[test]
    fn gauntlet_ii_lists_are_legal_and_hold_deep_seals() {
        for (i, g) in GAUNTLET_II.iter().enumerate() {
            let cards = g.deck.cards();
            let list = crate::decklist::DeckList {
                name: g.deck.name.en.into(),
                cards: cards.clone(),
            };
            let mut owned = crate::Collection::default();
            for &c in &list.cards {
                owned.add(c, 1);
            }
            assert_eq!(list.validate(&owned), Ok(()), "{}", g.deck.name);
            assert_eq!(g.rival, GAUNTLET[i].rival);
            assert!(
                cards.contains(&PROMOS[i]),
                "{} lacks its promo",
                g.deck.name
            );
            assert!(cards.iter().any(|&c| set_of(c) == SetId::DeepSeals));
            assert!(g.prizes >= GAUNTLET[i].prizes, "{}", g.deck.name);
            assert_eq!(g.difficulty, Difficulty::Hard);
            for cr in cards
                .iter()
                .filter_map(|&id| sixfold_engine::card(id).creature())
            {
                if let Some(from) = cr.evolves_from {
                    assert!(
                        cards
                            .iter()
                            .any(|&id| sixfold_engine::card(id).name == from),
                        "{}: {from}",
                        g.deck.name
                    );
                }
            }
        }
    }

    #[test]
    fn gauntlet_ii_is_its_own_run_and_clears_after_six() {
        let deck = EMBER_RUSH.cards();
        let (mut p, mut pr) = champion_progress();
        assert!(!start_run(&mut p, &deck, 2));
        assert!(start_run(&mut p, &deck, 1));
        assert_eq!(run_at(&p), Some((1, 0)));
        for (i, g) in GAUNTLET_II.iter().enumerate() {
            assert_eq!(next_rung(&p).map(|r| r.deck.name), Some(g.deck.name));
            let r = record_rung(&mut p, &mut pr, true).unwrap();
            assert_eq!((r.ladder, r.beaten, r.cleared), (1, i + 1, i == 5));
        }
        assert!(p.has_flag(CLEAR_FLAG) && p.gauntlet().is_none());
    }

    #[test]
    fn a_champions_rematch_takes_the_deep_seals_list() {
        let bramble = rival("bramble").unwrap();
        let fresh = Progress::default();
        assert_eq!(bramble.deck_now(&fresh).list, bramble.deck.list);
        let (p, _) = champion_progress();
        assert_eq!(bramble.deck_now(&p).list, GAUNTLET_II[0].deck.list);
        let warden = rival("warden").unwrap();
        assert_eq!(warden.deck_now(&p).list, warden.deck.list);
    }

    #[test]
    fn fingerprint_ignores_order_but_not_cards() {
        let a = EMBER_RUSH.cards();
        let mut b = a.clone();
        b.reverse();
        assert_eq!(fingerprint(&a), fingerprint(&b));
        b[0] = WATER_ENERGY;
        assert_ne!(fingerprint(&a), fingerprint(&b));
    }

    #[test]
    fn the_gauntlet_opens_to_the_champion_and_one_loss_ends_it() {
        let deck = EMBER_RUSH.cards();
        let mut p = Progress::default();
        assert!(!start_run(&mut p, &deck, 0) && next_rung(&p).is_none());
        let (mut p, mut pr) = champion_progress();
        assert!(start_run(&mut p, &deck, 0));
        assert!(run_deck(&p, &deck) && !run_deck(&p, &STORM_FRONT.cards()));
        assert_eq!(next_rung(&p).unwrap().rival, "bramble");
        let packs = pr.wallet.total();
        let coins = p.coins();
        let r = record_rung(&mut p, &mut pr, true).unwrap();
        assert_eq!((r.beaten, r.packs, r.cleared), (1, (3, 1), false));
        assert_eq!(pr.wallet.total(), packs + 1);
        assert_eq!((r.facets, p.coins()), (RUNG_PURSE, coins + RUNG_PURSE));
        assert_eq!(next_rung(&p).unwrap().rival, "marlo");
        let r = record_rung(&mut p, &mut pr, false).unwrap();
        assert_eq!((r.won, r.beaten, r.packs.1, r.facets), (false, 0, 0, 0));
        assert!(next_rung(&p).is_none() && record_rung(&mut p, &mut pr, true).is_none());
    }

    #[test]
    fn clearing_all_six_rungs_pays_and_sets_the_flag() {
        let (mut p, mut pr) = champion_progress();
        start_run(&mut p, &EMBER_RUSH.cards(), 0);
        let wild = pr.wallet.packs(crate::booster::WILD);
        let coins = p.coins();
        for i in 0..GAUNTLET.len() {
            let r = record_rung(&mut p, &mut pr, true).unwrap();
            assert_eq!((r.ladder, r.cleared), (0, i + 1 == GAUNTLET.len()));
        }
        assert!(p.has_flag(CLEAR_FLAG) && p.gauntlet().is_none());
        assert_eq!(pr.wallet.packs(crate::booster::WILD), wild + CLEAR_PACKS);
        assert_eq!(p.coins(), coins + 6 * RUNG_PURSE + CLEAR_PURSE);
        abandon(&mut p);
    }

    #[test]
    fn the_daily_duel_is_fixed_per_day_and_pays_once() {
        let a = daily(20_385);
        assert_eq!(
            (a.rival.id, a.seed),
            (daily(20_385).rival.id, daily(20_385).seed)
        );
        let rivals: std::collections::HashSet<&str> = (0..60).map(|d| daily(d).rival.id).collect();
        assert_eq!(rivals.len(), RIVALS.len(), "every rival turns up");
        let seeds: std::collections::HashSet<u64> = (0..60).map(|d| daily(d).seed).collect();
        assert_eq!(seeds.len(), 60);

        let (mut p, mut pr) = (Progress::default(), Profile::new_player());
        let packs = pr.wallet.total();
        let coins = p.coins();
        assert_eq!(record_daily(&mut p, &mut pr, 7, false), None);
        assert!(daily_unclaimed(&p, 7));
        assert_eq!(
            record_daily(&mut p, &mut pr, 7, true),
            Some(daily(7).rival.booster)
        );
        assert_eq!(record_daily(&mut p, &mut pr, 7, true), None, "once a day");
        assert!(!daily_unclaimed(&p, 7) && daily_unclaimed(&p, 8));
        assert_eq!(
            record_daily(&mut p, &mut pr, 8, true),
            Some(daily(8).rival.booster)
        );
        assert_eq!(pr.wallet.total(), packs + 2);
        assert_eq!(p.coins(), coins + 2 * DAILY_PURSE);
    }
}
