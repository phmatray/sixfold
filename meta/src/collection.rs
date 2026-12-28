//! A player's card collection: how many copies of each card they own.
//!
//! Basic energy is unlimited and never stored. [`Collection::save`] gives a
//! compact, versioned string for browser storage; [`Collection::load`] reads
//! it back and rejects anything malformed or corrupted.

use std::collections::BTreeMap;

use sixfold_engine::decks::STARTER;
use sixfold_engine::{try_card, CardId};

/// The saved-string version this build writes and reads.
const VERSION: &str = "v1";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Collection {
    owned: BTreeMap<CardId, usize>,
}

/// Why [`Collection::load`] refused a saved string.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadError {
    /// Not a collection string, or one from an unknown version.
    Version,
    /// The checksum doesn't match: the string was cut short or altered.
    Checksum,
    /// An entry isn't `id:count` with a positive count, or repeats an id.
    Malformed,
}

/// Basic energy (unlimited) and unknown ids are handled specially.
fn is_unlimited(id: CardId) -> bool {
    try_card(id).is_some_and(|c| c.is_basic_energy())
}

impl Collection {
    pub fn new() -> Self {
        Self::default()
    }

    /// Copies owned. Basic energy reports `usize::MAX` (unlimited).
    pub fn count(&self, id: CardId) -> usize {
        if is_unlimited(id) {
            return usize::MAX;
        }
        self.owned.get(&id).copied().unwrap_or(0)
    }

    /// Adds `n` copies. Basic energy is a no-op (always owned).
    pub fn add(&mut self, id: CardId, n: usize) {
        if n > 0 && !is_unlimited(id) {
            *self.owned.entry(id).or_default() += n;
        }
    }

    /// Adds one copy of each card, e.g. a booster's contents.
    pub fn add_all(&mut self, cards: &[CardId]) {
        cards.iter().for_each(|&id| self.add(id, 1));
    }

    /// Removes `n` copies; false (and nothing removed) when fewer are owned.
    pub fn remove(&mut self, id: CardId, n: usize) -> bool {
        if is_unlimited(id) {
            return true;
        }
        let have = self.count(id);
        if have < n {
            return false;
        }
        if have == n {
            self.owned.remove(&id);
        } else {
            self.owned.insert(id, have - n);
        }
        true
    }

    /// Owned cards with their counts, in id order (basic energy not listed).
    pub fn iter(&self) -> impl Iterator<Item = (CardId, usize)> + '_ {
        self.owned.iter().map(|(&id, &n)| (id, n))
    }

    /// Cards the deck uses more copies of than are owned, with how many are
    /// missing, in id order.
    pub fn missing(&self, deck: &[CardId]) -> Vec<(CardId, usize)> {
        let mut need: BTreeMap<CardId, usize> = BTreeMap::new();
        for &id in deck {
            *need.entry(id).or_default() += 1;
        }
        need.into_iter()
            .filter_map(|(id, n)| {
                n.checked_sub(self.count(id))
                    .filter(|&m| m > 0)
                    .map(|m| (id, m))
            })
            .collect()
    }

    /// Owns enough copies of every card in the deck.
    pub fn can_build(&self, deck: &[CardId]) -> bool {
        self.missing(deck).is_empty()
    }

    /// Binder progress over the set's cards that `keep` selects: (distinct
    /// cards owned, cards in the selection). Basic energy is left out (it is
    /// always owned), so a selection of only basic energy is (0, 0).
    pub fn completion(&self, keep: impl Fn(CardId) -> bool) -> (usize, usize) {
        sixfold_engine::set::ids()
            .filter(|&id| sixfold_engine::set::is_released(id))
            .filter(|&id| !sixfold_engine::card(id).is_basic_energy() && keep(id))
            .fold((0, 0), |(have, all), id| {
                (have + usize::from(self.count(id) > 0), all + 1)
            })
    }

    /// `v1;<id>:<count>,...;<checksum>`: decimal ids in ascending order,
    /// checksum the FNV-1a hash of everything before the last `;`, as 8 hex
    /// digits. The same collection always gives the same string.
    pub fn save(&self) -> String {
        sign(&format!("{VERSION};{}", counts_body(self.iter())))
    }

    /// Reads a [`save`](Self::save) string. Ids that aren't in the card set
    /// (e.g. from a newer build) are dropped and returned with their counts;
    /// basic energy entries are ignored.
    pub fn load(s: &str) -> Result<(Collection, Vec<(CardId, usize)>), LoadError> {
        let (known, dropped) = parse_counts(unsign(s, VERSION)?)?;
        let mut c = Collection::new();
        known.into_iter().for_each(|(id, n)| c.add(id, n));
        Ok((c, dropped))
    }
}

/// Appends `;<checksum>` to a save string's head.
pub(crate) fn sign(head: &str) -> String {
    format!("{head};{:08x}", fnv1a(head))
}

/// Checks the version tag and checksum of a [`sign`]ed string and returns
/// what lies between them.
pub(crate) fn unsign<'a>(s: &'a str, version: &str) -> Result<&'a str, LoadError> {
    let (head, sum) = s.rsplit_once(';').ok_or(LoadError::Version)?;
    let (v, body) = head.split_once(';').ok_or(LoadError::Version)?;
    if v != version {
        return Err(LoadError::Version);
    }
    if sum.len() != 8 || u32::from_str_radix(sum, 16).ok() != Some(fnv1a(head)) {
        return Err(LoadError::Checksum);
    }
    Ok(body)
}

/// `<id>:<count>,...` for a list of counts.
pub(crate) fn counts_body(counts: impl Iterator<Item = (CardId, usize)>) -> String {
    counts
        .map(|(id, n)| format!("{}:{n}", id.0))
        .collect::<Vec<_>>()
        .join(",")
}

/// Parses `<id>:<count>,...` into (cards in the set, unknown ids), each with
/// its count. Rejects zero counts and repeated ids.
#[allow(clippy::type_complexity)]
pub(crate) fn parse_counts(
    body: &str,
) -> Result<(Vec<(CardId, usize)>, Vec<(CardId, usize)>), LoadError> {
    let mut seen = std::collections::BTreeSet::new();
    let (mut known, mut dropped) = (vec![], vec![]);
    for entry in body.split(',').filter(|_| !body.is_empty()) {
        let (id, n) = entry.split_once(':').ok_or(LoadError::Malformed)?;
        let id = CardId(id.parse().map_err(|_| LoadError::Malformed)?);
        let n: usize = n.parse().map_err(|_| LoadError::Malformed)?;
        if n == 0 || !seen.insert(id) {
            return Err(LoadError::Malformed);
        }
        match try_card(id) {
            Some(_) => known.push((id, n)),
            None => dropped.push((id, n)),
        }
    }
    Ok((known, dropped))
}

/// 32-bit FNV-1a: enough to catch a truncated or edited save string.
pub(crate) fn fnv1a(s: &str) -> u32 {
    s.bytes()
        .fold(0x811c_9dc5, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193))
}

/// What a new player starts with: the cards of the [`STARTER`] deck, one
/// deck's worth (basic energy is unlimited anyway). The rest comes from packs.
pub fn starter_collection() -> Collection {
    let mut c = Collection::new();
    c.add_all(&STARTER.cards());
    c
}

#[cfg(test)]
mod tests {
    use super::*;
    use sixfold_engine::card;
    use sixfold_engine::decks::ember_rush;
    use sixfold_engine::set::*;

    #[test]
    fn completion_counts_distinct_cards_owned() {
        let mut c = Collection::new();
        let released = || ids().filter(|&id| is_released(id));
        let total = released().filter(|&id| !card(id).is_basic_energy()).count();
        assert_eq!(c.completion(|_| true), (0, total));
        c.add(CINDREL, 3);
        c.add(PYREQUILL, 1);
        assert_eq!(c.completion(|_| true), (2, total));
        let rares = released().filter(|&id| card(id).rarity == sixfold_engine::Rarity::Rare);
        assert_eq!(
            c.completion(|id| card(id).rarity == sixfold_engine::Rarity::Rare),
            (1, rares.count())
        );
        assert_eq!(c.completion(|id| card(id).is_basic_energy()), (0, 0));
    }

    #[test]
    fn add_remove_count() {
        let mut c = Collection::new();
        assert_eq!(c.count(CINDREL), 0);
        c.add(CINDREL, 2);
        c.add_all(&[CINDREL, FLARROW]);
        assert_eq!((c.count(CINDREL), c.count(FLARROW)), (3, 1));
        assert!(!c.remove(CINDREL, 4));
        assert_eq!(c.count(CINDREL), 3);
        assert!(c.remove(FLARROW, 1));
        assert_eq!(c.iter().collect::<Vec<_>>(), [(CINDREL, 3)]);
    }

    #[test]
    fn basic_energy_is_unlimited_and_not_stored() {
        let mut c = Collection::new();
        assert_eq!(c.count(FIRE_ENERGY), usize::MAX);
        c.add(FIRE_ENERGY, 5);
        assert!(c.remove(FIRE_ENERGY, 100));
        assert_eq!(c.iter().count(), 0);
        // The special energy is a normal card.
        assert_eq!(c.count(TWOFOLD_ENERGY), 0);
    }

    #[test]
    fn can_build_needs_enough_copies() {
        let deck = STARTER.cards();
        let mut c = starter_collection();
        assert!(c.can_build(&deck) && !c.can_build(&ember_rush()));
        assert!(c.remove(FLARROW, 1));
        assert_eq!(c.missing(&deck), [(FLARROW, 1)]);
        assert!(!c.can_build(&deck));
        assert_eq!(Collection::new().missing(&deck).len(), 17); // all but the 2 basic energies
    }

    #[test]
    fn starter_holds_one_starter_deck() {
        let c = starter_collection();
        assert_eq!(c.iter().map(|(_, n)| n).sum::<usize>(), 60 - 26); // 26 basic energy
        assert_eq!((c.count(CINDREL), c.count(SCAMPIT)), (3, 2));
        assert_eq!(c.count(PYREQUILL), 0);
    }

    #[test]
    fn save_round_trips_and_is_stable() {
        let c = starter_collection();
        let s = c.save();
        assert!(s.starts_with("v1;0:3,1:2,"), "{s}");
        assert_eq!(Collection::load(&s), Ok((c.clone(), vec![])));
        let mut again = Collection::new();
        for (id, n) in c.iter().collect::<Vec<_>>().into_iter().rev() {
            again.add(id, n);
        }
        assert_eq!(again.save(), s);
        let empty = Collection::new().save();
        assert_eq!(Collection::load(&empty), Ok((Collection::new(), vec![])));
    }

    /// Build a string with a valid checksum around any body.
    fn signed(head: &str) -> String {
        sign(head)
    }

    #[test]
    fn load_rejects_corrupted_input() {
        let s = starter_collection().save();
        assert_eq!(Collection::load(""), Err(LoadError::Version));
        assert_eq!(Collection::load("hello"), Err(LoadError::Version));
        assert_eq!(Collection::load(&signed("v9;0:1")), Err(LoadError::Version));
        assert_eq!(
            Collection::load(&s[..s.len() - 1]),
            Err(LoadError::Checksum)
        );
        assert_eq!(
            Collection::load(&s.replacen("0:3", "0:9", 1)),
            Err(LoadError::Checksum)
        );
        for bad in [
            "v1;0",
            "v1;0:",
            "v1;x:1",
            "v1;0:-1",
            "v1;0:0",
            "v1;0:1,0:2",
            "v1;0:1,",
        ] {
            assert_eq!(
                Collection::load(&signed(bad)),
                Err(LoadError::Malformed),
                "{bad}"
            );
        }
    }

    #[test]
    fn load_drops_unknown_ids_with_a_report() {
        let (c, dropped) = Collection::load(&signed("v1;1:2,9999:3,28:7")).unwrap();
        assert_eq!(dropped, [(CardId(9999), 3)]);
        assert_eq!(c.count(FLARROW), 2);
        assert_eq!(c.iter().count(), 1); // Fire Energy (28) ignored
    }
}
