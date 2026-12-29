//! Prebuilt decks made from [`crate::set`], one or two colours each, and the
//! starter deck a new player owns.

use crate::card::CardId;
use crate::lang::T;
use crate::set::*;

/// A prebuilt deck: a name and blurb for the menu, and its list as
/// `(card, copies)` in display order.
#[derive(Debug)]
pub struct Prebuilt {
    pub name: T,
    pub description: T,
    pub list: &'static [(CardId, usize)],
}

impl Prebuilt {
    /// The 60 cards, ready for `Game::new`.
    pub fn cards(&self) -> Vec<CardId> {
        self.list
            .iter()
            .flat_map(|&(id, n)| std::iter::repeat_n(id, n))
            .collect()
    }
}

pub static EMBER_RUSH: Prebuilt = Prebuilt {
    name: T::new("Ember Rush", "Ruée ardente"),
    description: T::new("Ember and Stone aggro: fast Basics, coin-flip hits and an Awaken 2 \
                  that powers up with free Ember energy. Hit hard before the opponent sets up.", "Braise et Roc, tout en attaque : des Hexons de Base rapides, des coups à pile ou face et un Hexon d'Éveil 2 qui se charge d'énergie Braise gratuite. Frappez fort avant que l'adversaire ne s'installe."),
    list: &[
        (CINDREL, 4),
        (FLARROW, 3),
        (PYREQUILL, 2),
        (KNOLLOP, 3),
        (KNOLLGRIM, 2),
        (TUSKLET, 4),
        (GRITFANG, 2),
        (SCAMPIT, 2),
        (LUCKY_SATCHEL, 4),
        (TRAIL_COMPASS, 2),
        (SPIKE_CHARM, 2),
        (SNARE_HOOK, 2),
        (CLEARWATER_VIAL, 2),
        (RELAY_BATON, 1),
        (BLOOM_SEED, 1),
        (FIRE_ENERGY, 11),
        (FIGHTING_ENERGY, 10),
        (TWOFOLD_ENERGY, 3),
    ],
};

pub static TIDE_MIND: Prebuilt = Prebuilt {
    name: T::new("Tide Mind", "Esprit des marées"),
    description: T::new("Tide and Dream control: sleep, poison and paralysis, energy removal \
                  and healing, then a sturdy Awaken 2 to finish. Outlast the opponent.", "Marée et Songe, tout en contrôle : sommeil, poison et paralysie, retrait d'énergie et soins, puis un solide Hexon d'Éveil 2 pour conclure. Tenez plus longtemps que l'adversaire."),
    list: &[
        (PUDDOCK, 4),
        (BROOKHORN, 3),
        (TIDEMAW, 2),
        (SHELLMOTE, 2),
        (WISPUN, 4),
        (WISPELLE, 3),
        (GLIMMOX, 2),
        (SCAMPIT, 2),
        (LUCKY_SATCHEL, 3),
        (TRAIL_COMPASS, 2),
        (MOSS_POULTICE, 2),
        (DRAIN_BRUSH, 2),
        (BARK_SHIELD, 2),
        (RECALL_HORN, 1),
        (UNWIND_SPRAY, 1),
        (BLOOM_SEED, 1),
        (WATER_ENERGY, 12),
        (PSYCHIC_ENERGY, 12),
    ],
};

pub static GROVE_BLOOM: Prebuilt = Prebuilt {
    name: T::new("Grove Bloom", "Bosquet en fleurs"),
    description: T::new("Grove and Storm: poison and paralysis wear the opponent down while \
                  healing keeps your Hexons standing. Win the long game.", "Bosquet et Orage : le poison et la paralysie usent l'adversaire pendant que les soins gardent vos Hexons debout. Gagnez sur la durée."),
    list: &[
        (SPRIGGET, 4),
        (THORNBUCK, 3),
        (ELDERHART, 2),
        (MIREBUD, 3),
        (BOGBLOSSOM, 2),
        (BOGCROWN, 1),
        (BRIARHOG, 2),
        (BUZZLET, 3),
        (HIVEVOLT, 2),
        (LUCKY_SATCHEL, 3),
        (TRAIL_COMPASS, 2),
        (GROVE_BALM, 2),
        (VENOM_DART, 2),
        (CHARGE_COIL, 1),
        (HEARTY_BROTH, 1),
        (BLOOM_SEED, 1),
        (RELAY_BATON, 1),
        (GRASS_ENERGY, 17),
        (LIGHTNING_ENERGY, 8),
    ],
};

pub static STORM_FRONT: Prebuilt = Prebuilt {
    name: T::new("Storm Front", "Front orageux"),
    description: T::new("Storm and Tide: snipe the Bench, paralyze the Active and strip its \
                  energy, then bring down a coin-flip storm.", "Orage et Marée : visez le Banc, paralysez l'Actif, arrachez-lui son énergie, puis déchaînez une tempête à pile ou face."),
    list: &[
        (SPARKIT, 4),
        (ARCFANG, 3),
        (FULGUREX, 2),
        (OHMLET, 3),
        (OHMRUNNER, 2),
        (STORMOX, 2),
        (RILLET, 3),
        (STREAMFIN, 2),
        (GULFWYRM, 1),
        (LUCKY_SATCHEL, 3),
        (TRAIL_COMPASS, 2),
        (JOLT_WIRE, 2),
        (CLEARWATER_VIAL, 2),
        (SNARE_HOOK, 1),
        (DRAIN_BRUSH, 1),
        (WIDE_SATCHEL, 1),
        (DOWSING_ROD, 1),
        (LIGHTNING_ENERGY, 15),
        (WATER_ENERGY, 10),
    ],
};

pub static STONE_FIST: Prebuilt = Prebuilt {
    name: T::new("Stone Fist", "Poing de pierre"),
    description: T::new("Stone with Neutral support: sturdy Hexons that hit harder the more \
                  they are hurt. Take the blows, then hit back.", "Roc avec un soutien Neutre : des Hexons robustes qui frappent d'autant plus fort qu'ils sont blessés. Encaissez, puis rendez les coups."),
    list: &[
        (BRAWLET, 4),
        (IRONBRAWL, 3),
        (SHALEPUP, 3),
        (SHALEHOUND, 2),
        (CRAGMASTIFF, 2),
        (BOULDERGUT, 2),
        (BURROWBIT, 3),
        (WARRENBUCK, 3),
        (LUCKY_SATCHEL, 3),
        (TRAIL_COMPASS, 2),
        (SPIKE_CHARM, 2),
        (BARK_SHIELD, 2),
        (FIELD_GUIDE, 1),
        (HEARTY_BROTH, 1),
        (STATIC_NET, 1),
        (FIGHTING_ENERGY, 22),
        (TWOFOLD_ENERGY, 4),
    ],
};

pub static DREAM_VEIL: Prebuilt = Prebuilt {
    name: T::new("Dream Veil", "Voile des songes"),
    description: T::new("Dream and Grove: sleep, confusion and jinxes keep the opponent from \
                  attacking, and hexes punish every point of damage.", "Songe et Bosquet : sommeil, confusion et mauvais sorts empêchent l'adversaire d'attaquer, et les maléfices punissent chaque point de dégâts."),
    list: &[
        (DOZEL, 3),
        (SOMNITAR, 2),
        (HEXLET, 4),
        (HEXMAGE, 3),
        (HEXARCH, 2),
        (GLOAMOWL, 2),
        (POLLENPUP, 3),
        (HONEYMANE, 3),
        (LUCKY_SATCHEL, 3),
        (TRAIL_COMPASS, 2),
        (SMOKE_PELLET, 2),
        (MOSS_POULTICE, 1),
        (GROVE_BALM, 1),
        (RECALL_HORN, 1),
        (FIELD_GUIDE, 1),
        (BLOOM_SEED, 1),
        (PSYCHIC_ENERGY, 16),
        (GRASS_ENERGY, 10),
    ],
};

/// The deck a new player owns: Fire and Water Commons and Uncommons, no
/// Rares. Not in [`PREBUILT`]: it is the player's own deck list.
pub static STARTER: Prebuilt = Prebuilt {
    name: T::new("Trailhead", "Premiers pas"),
    description: T::new("Your first deck: Ember and Tide Hexons with simple attacks, \
                  plus Gear cards to draw, heal and switch.", "Votre premier deck : des Hexons Braise et Marée aux attaques simples, plus des cartes Objet pour piocher, soigner et échanger."),
    list: &[
        (CINDREL, 3),
        (FLARROW, 2),
        (ASHPAW, 3),
        (BLAZELYNX, 2),
        (CINDERHORN, 1),
        (PUDDOCK, 3),
        (BROOKHORN, 2),
        (KELPUP, 2),
        (KELPWARDEN, 1),
        (SCAMPIT, 2),
        (BURROWBIT, 1),
        (LUCKY_SATCHEL, 2),
        (TRAIL_COMPASS, 2),
        (MOSS_POULTICE, 2),
        (RELAY_BATON, 2),
        (DOWSING_ROD, 2),
        (CLEARWATER_VIAL, 2),
        (FIRE_ENERGY, 13),
        (WATER_ENERGY, 13),
    ],
};

/// Crossroads' Neutral toolbox, lent once Rook's story is told (#295). Not one
/// of the [`PREBUILT`] six: it unlocks, it is never a starting choice.
pub static OPEN_ROAD: Prebuilt = Prebuilt {
    name: T::new("Open Road", "La grand-route"),
    description: T::new(
        "Neutral Hexons that grow with a full Bench, powered by any energy.",
        "Des Hexons Neutres qui grandissent avec un Banc plein, nourris par n'importe quelle énergie.",
    ),
    list: &[
        (HAILPUP, 4),
        (HORNHOUND, 3),
        (BUNDLET, 4),
        (PACKRAM, 3),
        (CARAVOX, 2),
        (QUILTLET, 3),
        (QUILTUSK, 2),
        (SPOOLIT, 2),
        (TETHERFOX, 2),
        (FIELD_GUIDE, 2),
        (LUCKY_SATCHEL, 3),
        (WIDE_SATCHEL, 2),
        (CARAVAN_WHISTLE, 2),
        (SECOND_WIND_FLASK, 2),
        (TWOFOLD_ENERGY, 4),
        (CAMPFIRE_ENERGY, 3),
        (FIGHTING_ENERGY, 17),
    ],
};

/// The six faces Blankin can take, all in one deck, lent once the collection
/// holds them all (#295).
pub static SIX_FACES: Prebuilt = Prebuilt {
    name: T::new("Six Faces", "Les six visages"),
    description: T::new(
        "Blankin takes whichever face the moment asks for, behind a Neutral caravan.",
        "Lissou prend le visage que le moment réclame, à l'abri d'une caravane Neutre.",
    ),
    list: &[
        (BLANKIN, 4),
        (MOSSMUZZLE, 1),
        (EMBERFELT, 1),
        (BRIMFELT, 1),
        (ZAPFELT, 1),
        (CAIRNFELT, 1),
        (DREAMFELT, 1),
        (BUNDLET, 4),
        (PACKRAM, 3),
        (CARAVOX, 2),
        (FIELD_GUIDE, 3),
        (LUCKY_SATCHEL, 3),
        (WIDE_SATCHEL, 3),
        (DRAIN_BRUSH, 2),
        (JOLT_WIRE, 2),
        (TRAIL_COMPASS, 2),
        (WAYSTONE_ENERGY, 3),
        (TWOFOLD_ENERGY, 4),
        (GRASS_ENERGY, 3),
        (LIGHTNING_ENERGY, 4),
        (FIGHTING_ENERGY, 4),
        (PSYCHIC_ENERGY, 4),
        (FIRE_ENERGY, 2),
        (WATER_ENERGY, 2),
    ],
};

/// Deep Seals' lock: the Dream Sleeper's hush and damage that moves, lent once
/// its duel is won (#312).
pub static LANTERN_LOCK: Prebuilt = Prebuilt {
    name: T::new("Lantern Lock", "Verrou des lanternes"),
    description: T::new(
        "The Dream Sleeper silences every Power while Ache Thread moves the damage.",
        "Le Dormeur de Songe fait taire tous les Pouvoirs pendant que le Fil à douleur déplace les dégâts.",
    ),
    list: &[
        (WELLDROWSE, 1),
        (DOZEL, 3),
        (SOMNITAR, 2),
        (HEXLET, 4),
        (HEXMAGE, 3),
        (HEXARCH, 2),
        (MURMURKIN, 3),
        (MURMURMAW, 3),
        (MUFFLING_MOSS, 2),
        (ACHE_THREAD, 2),
        (SMOKE_PELLET, 1),
        (LUCKY_SATCHEL, 4),
        (TRAIL_COMPASS, 2),
        (RECALL_HORN, 1),
        (STILLWATER_ENERGY, 2),
        (PSYCHIC_ENERGY, 25),
    ],
};

/// Deep Seals' wall: the Stone Sleeper's threshold and healing over the deep
/// Stone lines, lent once its duel is won (#312).
pub static DEEP_STRATA: Prebuilt = Prebuilt {
    name: T::new("Deep Strata", "Strates profondes"),
    description: T::new(
        "A Stone wall that shrugs off big hits, healing while the deep lines rise behind it.",
        "Un mur de Roc qui encaisse les gros coups et se soigne pendant que les lignées des profondeurs montent derrière.",
    ),
    list: &[
        (BASTIONAP, 1),
        (SEAMKIN, 4),
        (SEAMBURROW, 3),
        (STRATAKING, 2),
        (ADITLING, 4),
        (ADITGUARD, 3),
        (BRAWLET, 3),
        (IRONBRAWL, 2),
        (SEALSTONE_SLAB, 2),
        (PIT_PROP, 2),
        (HEARTY_BROTH, 2),
        (MOSS_POULTICE, 2),
        (SURVEYORS_LENS, 2),
        (LUCKY_SATCHEL, 3),
        (TRAIL_COMPASS, 2),
        (FIGHTING_ENERGY, 21),
        (TWOFOLD_ENERGY, 2),
    ],
};

/// Every prebuilt deck, for the deck picker.
pub static PREBUILT: [&Prebuilt; 6] = [
    &EMBER_RUSH,
    &TIDE_MIND,
    &GROVE_BLOOM,
    &STORM_FRONT,
    &STONE_FIST,
    &DREAM_VEIL,
];

pub fn ember_rush() -> Vec<CardId> {
    EMBER_RUSH.cards()
}

pub fn tide_mind() -> Vec<CardId> {
    TIDE_MIND.cards()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;
    use crate::{validate_deck, Config, Event, Game};

    /// R-DECK-01..03: every prebuilt deck and the starter are legal, and
    /// their names are unique.
    #[test]
    fn prebuilt_decks_validate() {
        let all: Vec<&Prebuilt> = PREBUILT.iter().copied().chain([&STARTER]).collect();
        for d in &all {
            assert_eq!(validate_deck(&d.cards()), Ok(()), "{}", d.name);
        }
        for (i, d) in all.iter().enumerate() {
            assert!(all[..i].iter().all(|e| e.name != d.name), "{}", d.name);
        }
        assert!(STARTER
            .cards()
            .iter()
            .all(|&id| crate::card::card(id).rarity < crate::card::Rarity::Rare));
    }

    /// Smoke run: seeded games of random legal play between every deck and
    /// the next one (the starter included, seats alternate) end without a
    /// refused action, and every listed action reads cleanly.
    #[test]
    fn prebuilt_decks_random_play_finishes() {
        let all: Vec<Vec<CardId>> = PREBUILT
            .iter()
            .chain([&&STARTER])
            .map(|d| d.cards())
            .collect();
        for seed in 0..140u64 {
            let a = seed as usize % all.len();
            let mut decks = [all[a].clone(), all[(a + 1) % all.len()].clone()];
            if seed / all.len() as u64 % 2 == 1 {
                decks.swap(0, 1);
            }
            let mut g = Game::new(decks, seed, Config::default()).unwrap();
            let mut pick = Rng::new(seed ^ 0xdec4);
            let mut actions = 0;
            while g.winner().is_none() {
                actions += 1;
                assert!(actions < 100_000, "seed {seed}: action cap hit");
                let legal = g.legal_actions();
                assert!(!legal.is_empty(), "seed {seed}: no action");
                let a = legal[pick.below(legal.len() as u32) as usize];
                let v = g.view(g.view(0).waiting_on.unwrap());
                assert!(!v.describe_action(a).contains('?'), "seed {seed}: {a:?}");
                let ev = g
                    .apply(a)
                    .unwrap_or_else(|e| panic!("seed {seed}: listed {a:?} refused: {e:?}"));
                ev.iter().for_each(|e| {
                    e.describe(0);
                });
            }
            assert!(matches!(g.log().last(), Some(Event::GameOver { .. })));
        }
    }
}
