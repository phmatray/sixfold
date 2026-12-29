//! Card art: an illustration from `cards/<slug>.webp` when the card has one,
//! else original procedural SVG built from a hash of the card name, so each
//! card always gets the same picture.

use std::fmt::Write;

use sixfold_engine::{CardDef, CardKind, Color, Creature, Effect, EnergyCard, Gear, Stage};

include!(concat!(env!("OUT_DIR"), "/art_files.rs"));

/// The file name stem of a card's illustration: its English identity name
/// (never the translated one), lowercased, with anything but letters and
/// digits turned into `-` ("Trail Compass" -> `trail-compass`).
pub fn slug(name: &str) -> String {
    let s: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    s.split('-')
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

/// The URL of a card's illustration, when `cards/` has one (listed at build
/// time by build.rs). The query carries the file's hash, so a redrawn picture
/// gets a new URL past every cache.
pub fn art_src(def: &CardDef) -> Option<String> {
    let slug = slug(def.name);
    ART_FILES
        .binary_search_by(|(s, _)| (*s).cmp(slug.as_str()))
        .ok()
        .map(|i| format!("cards/{slug}.webp?v={}", ART_FILES[i].1))
}

/// CSS class suffix for a colour (`t-fire` etc. in style.css).
pub fn color_key(c: Color) -> &'static str {
    match c {
        Color::Grass => "grass",
        Color::Fire => "fire",
        Color::Water => "water",
        Color::Lightning => "lightning",
        Color::Fighting => "fighting",
        Color::Psychic => "psychic",
        Color::Colorless => "colorless",
    }
}

/// The colour a card is framed in.
pub fn card_color(def: &CardDef) -> Option<Color> {
    match &def.kind {
        CardKind::Creature(c) | CardKind::GearBasic(c) => Some(c.color),
        CardKind::Energy(EnergyCard::Basic(c)) => Some(*c),
        CardKind::Energy(_) => Some(Color::Colorless),
        CardKind::Gear(_) => None,
    }
}

/// One 24×24 path per colour, filled with `currentColor`.
pub(crate) fn glyph_path(c: Color) -> &'static str {
    match c {
        Color::Grass => "M12 2.5C5 7 4.5 15 12 21.5C19.5 15 19 7 12 2.5ZM12 7.5V18.5L11 18.5V7.5Z",
        Color::Fire => "M12 2C14.5 6.5 19 9 18.5 15A6.5 6.5 0 0 1 5.5 15C5.5 11.5 8 10 8.5 6.5C10.5 8.5 12 6.5 12 2Z",
        // A drop crossed by a wave, so it can't be taken for Fire's flame without its colour.
        Color::Water => "M12 2.5C16.5 9 18.5 12 18.5 15A6.5 6.5 0 0 1 5.5 15C5.5 12 7.5 9 12 2.5ZM6.6 14.6C8.6 12.9 10.2 12.9 12 14.4S15.4 15.9 17.4 14.2L17.6 16.9C15.6 18.6 13.8 18.6 12 17.1S8.6 15.6 6.4 17.3Z",
        Color::Lightning => "M13.5 1.5L4.5 13.5H11L9.5 22.5L19.5 9H13Z",
        Color::Fighting => "M12 2.5L20.5 8.5L17.5 20.5H6.5L3.5 8.5ZM12 7L8 10L9.5 16H14.5L16 10Z",
        Color::Psychic => "M1.5 12C6 4.5 18 4.5 22.5 12C18 19.5 6 19.5 1.5 12ZM12 8A4 4 0 1 0 12 16A4 4 0 1 0 12 8Z",
        Color::Colorless => "M12 1.5L14.6 9.4L22.5 12L14.6 14.6L12 22.5L9.4 14.6L1.5 12L9.4 9.4Z",
    }
}

/// A standalone icon for a colour.
pub fn glyph_svg(c: Color) -> String {
    path_svg(glyph_path(c))
}

fn path_svg(d: &str) -> String {
    format!(
        r#"<svg viewBox="0 0 24 24" class="glyph" aria-hidden="true"><path fill-rule="evenodd" d="{d}"/></svg>"#
    )
}

/// The frame badge's icon: a special energy shows its own mark, not the
/// Colorless glyph its frame colour falls back to (#428).
pub fn badge_svg(def: &CardDef) -> Option<String> {
    if let CardKind::Energy(e) = &def.kind {
        if let Some(d) = special_path(*e) {
            return Some(path_svg(d));
        }
    }
    card_color(def).map(glyph_svg)
}

/// Tiny deterministic sequence (splitmix64) seeded from the card name.
struct Seq(u64);

impl Seq {
    fn of(name: &str) -> Seq {
        // FNV-1a, so the art follows the name, not the position in the set.
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for b in name.bytes() {
            h = (h ^ b as u64).wrapping_mul(0x100_0000_01b3);
        }
        Seq(h)
    }

    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (z >> 40) as f32 / (1u64 << 24) as f32
    }

    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.next()
    }
}

/// The picture window of any card.
pub fn card_art(def: &CardDef) -> String {
    match &def.kind {
        CardKind::Creature(c) | CardKind::GearBasic(c) => creature_art(def.name, c),
        CardKind::Energy(e) => energy_art(*e),
        CardKind::Gear(t) => gear_art(def.name, t),
    }
}

fn motifs(s: &mut String, r: &mut Seq, c: Color, count: usize) {
    for _ in 0..count {
        let (x, y) = (r.range(-4.0, 100.0), r.range(-4.0, 66.0));
        let (rot, sc) = (r.range(0.0, 360.0), r.range(0.45, 1.25));
        let _ = write!(
            s,
            r#"<path class="motif" fill-rule="evenodd" transform="translate({x:.1} {y:.1}) rotate({rot:.0}) scale({sc:.2}) translate(-12 -12)" d="{}"/>"#,
            glyph_path(c)
        );
    }
}

/// A seeded blob creature: smooth body, a crest in its colour's glyph, eyes.
fn creature_art(name: &str, c: &Creature) -> String {
    let mut r = Seq::of(name);
    let mut s = String::from(
        r#"<svg viewBox="0 0 100 70" preserveAspectRatio="xMidYMid slice" aria-hidden="true">"#,
    );
    motifs(&mut s, &mut r, c.color, 7);
    let stage = match c.stage {
        Stage::Basic => 0.0,
        Stage::Stage1 => 1.0,
        Stage::Stage2 => 2.0,
    };
    let (cx, cy) = (50.0, 39.0 - stage);
    let base = 13.5 + stage * 3.2;
    let _ = write!(
        s,
        r#"<ellipse class="shadow" cx="50" cy="{:.1}" rx="{:.1}" ry="3.6"/>"#,
        cy + base + 5.0,
        base * 1.25
    );
    if c.stage == Stage::Stage2 {
        let _ = write!(
            s,
            r#"<circle class="aura" cx="{cx}" cy="{cy}" r="{:.1}"/>"#,
            base + 9.0
        );
    }
    // Body: n jittered points, smoothed with quadratic curves through midpoints.
    let n = 6 + (r.next() * 4.0) as usize;
    let spin = r.range(0.0, std::f32::consts::TAU);
    let pts: Vec<(f32, f32)> = (0..n)
        .map(|i| {
            let a = spin + i as f32 / n as f32 * std::f32::consts::TAU + r.range(-0.25, 0.25);
            let rad = base * r.range(0.82, 1.18);
            (cx + a.cos() * rad * 1.15, cy + a.sin() * rad)
        })
        .collect();
    let mid = |a: (f32, f32), b: (f32, f32)| ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    let start = mid(pts[n - 1], pts[0]);
    let _ = write!(s, r#"<path class="body" d="M{:.1} {:.1}"#, start.0, start.1);
    for i in 0..n {
        let m = mid(pts[i], pts[(i + 1) % n]);
        let _ = write!(s, " Q{:.1} {:.1} {:.1} {:.1}", pts[i].0, pts[i].1, m.0, m.1);
    }
    s.push_str(r#"Z"/>"#);
    let _ = write!(
        s,
        r#"<ellipse class="belly" cx="{cx}" cy="{:.1}" rx="{:.1}" ry="{:.1}"/>"#,
        cy + base * 0.35,
        base * 0.62,
        base * 0.42
    );
    // Crest: the colour glyph sitting on the head, tilted.
    let tilt = r.range(-25.0, 25.0);
    let _ = write!(
        s,
        r#"<path class="crest" fill-rule="evenodd" transform="translate({cx} {:.1}) rotate({tilt:.0}) scale({:.2}) translate(-12 -20)" d="{}"/>"#,
        cy - base * 0.78,
        0.55 + stage * 0.12,
        glyph_path(c.color)
    );
    // Eyes, looking somewhere.
    let gap = r.range(4.5, 8.0) + stage;
    let ey = cy - r.range(0.0, 4.0);
    let (lx, ly) = (r.range(-1.2, 1.2), r.range(-0.8, 1.0));
    for side in [-1.0f32, 1.0] {
        let ex = cx + side * gap;
        let _ = write!(
            s,
            r#"<ellipse class="eye" cx="{ex:.1}" cy="{ey:.1}" rx="3" ry="3.6"/><circle class="pupil" cx="{:.1}" cy="{:.1}" r="1.7"/>"#,
            ex + lx,
            ey + ly
        );
    }
    let my = ey + 6.0;
    let _ = write!(
        s,
        r#"<path class="mouth" d="M{:.1} {my:.1} Q{cx} {:.1} {:.1} {my:.1}"/>"#,
        cx - 3.0,
        my + r.range(1.0, 3.0),
        cx + 3.0
    );
    s.push_str("</svg>");
    s
}

/// The one-unit specials' own marks (original placeholder shapes, not the
/// colour glyphs): a diamond, a triangle, a plus, a hexagon, a pentagon, a
/// shield, a square.
fn special_path(e: EnergyCard) -> Option<&'static str> {
    match e {
        EnergyCard::AnyColour => Some("M12 2L22 12L12 22L2 12Z"),
        EnergyCard::Homing => Some("M12 3L21.5 20H2.5Z"),
        EnergyCard::Mending => Some("M9.5 3h5v6.5H21v5h-6.5V21h-5v-6.5H3v-5h6.5Z"),
        EnergyCard::Anchored => Some("M12 2l8.7 5v10L12 22l-8.7-5V7Z"),
        EnergyCard::AnyColourWeakStone => Some("M12 2l10 7.3-3.8 11.7H5.8L2 9.3Z"),
        EnergyCard::StatusWard => Some("M12 2l9 3v7c0 5-4 8.5-9 10-5-1.5-9-5-9-10V5Z"),
        EnergyCard::Drawing => Some("M4 4h16v16H4Z"),
        _ => None,
    }
}

fn energy_art(e: EnergyCard) -> String {
    let c = match e {
        EnergyCard::Basic(c) => c,
        _ => Color::Colorless,
    };
    let mark = special_path(e).unwrap_or(glyph_path(c));
    let mut s = String::from(
        r#"<svg viewBox="0 0 100 70" preserveAspectRatio="xMidYMid slice" aria-hidden="true">"#,
    );
    s.push_str(r#"<circle class="ring" cx="50" cy="35" r="27"/><circle class="ring" cx="50" cy="35" r="19"/>"#);
    let marks: &[f32] = if e == EnergyCard::DoubleColorless {
        &[38.0, 62.0]
    } else {
        &[50.0]
    };
    for &x in marks {
        let _ = write!(
            s,
            r#"<path class="crest" fill-rule="evenodd" transform="translate({x} 35) scale(1.25) translate(-12 -12)" d="{}"/>"#,
            mark
        );
    }
    s.push_str("</svg>");
    s
}

/// A Gear card's emblem, from what its first effect does (24×24 strokes).
fn gear_icon(t: &Gear) -> &'static str {
    match t.effects.first() {
        // Search: a magnifier.
        Some(Effect::Search(_)) => "M10 4a6 6 0 1 0 0 12a6 6 0 1 0 0-12ZM14.5 14.5L20 20",
        // Draw or look ahead: two cards.
        Some(
            Effect::Draw(_)
            | Effect::DiscardHand
            | Effect::DrawPerPrizeTaken { .. }
            | Effect::Arrange(_),
        ) => "M5 7h9v13H5ZM10 4h9v13",
        // Heal: a heart (not a cross: no shape that reads as a faith's symbol).
        Some(Effect::Heal(_) | Effect::HealAll(_)) => {
            "M12 20s-7-4.4-7-10a4 4 0 0 1 7-2.6A4 4 0 0 1 19 10c0 5.6-7 10-7 10Z"
        }
        // Cure: a vial.
        Some(Effect::Cure { .. }) => {
            "M9 3h6M10 3v6l-4.5 9.5A2 2 0 0 0 7.3 21h9.4a2 2 0 0 0 1.8-2.5L14 9V3M7.5 15h9"
        }
        // Switch: two arrows.
        Some(Effect::SwitchSelf | Effect::SwitchDefender { .. }) => "M4 8h15l-4-4M20 16H5l4 4",
        // Recover from the discard pile: a return arrow.
        Some(Effect::Recover(_) | Effect::BenchFromDiscard) => {
            "M9 14L5 10l4-4M5 10h9a5 5 0 0 1 0 10h-3"
        }
        // Take away (energy, an evolution): an arrow down to a line.
        Some(Effect::DiscardDefenderEnergy | Effect::Devolve) => "M12 4v11M7 10l5 5l5-5M5 20h14",
        // Skip a stage: a sprout.
        Some(Effect::StageSkip) => {
            "M12 21v-9M12 12c0-4 3-7 7-7c0 4-3 7-7 7ZM12 15c0-3-2.5-5-6-5c0 3 2.5 5 6 5Z"
        }
        // Energy from the deck: a bolt.
        Some(Effect::AttachFromDeck(_)) => "M13 3L6 13h5l-1 8l7-10h-5Z",
        // Attached tools: a shield.
        Some(Effect::AttachPlus10 | Effect::AttachMinus20) => {
            "M12 3l7 3v5c0 5-3 8-7 10c-4-2-7-5-7-10V6Z"
        }
        // Strikes at the opponent: a target.
        _ => "M12 4a8 8 0 1 0 0 16a8 8 0 1 0 0-16ZM12 9a3 3 0 1 0 0 6a3 3 0 1 0 0-6Z",
    }
}

/// Gear: seeded arcs behind a brass medallion with the Gear's emblem.
fn gear_art(name: &str, t: &Gear) -> String {
    let mut r = Seq::of(name);
    let mut s = String::from(
        r#"<svg viewBox="0 0 100 70" preserveAspectRatio="xMidYMid slice" aria-hidden="true">"#,
    );
    for i in 0..4 {
        let rad = 14.0 + i as f32 * 8.0 + r.range(-2.0, 2.0);
        let _ = write!(
            s,
            r#"<circle class="arc" cx="50" cy="35" r="{rad:.1}" stroke-dasharray="{:.0} {:.0}" transform="rotate({:.0} 50 35)"/>"#,
            r.range(10.0, 40.0),
            r.range(6.0, 18.0),
            r.range(0.0, 360.0)
        );
    }
    let _ = write!(
        s,
        r#"<circle class="medal" cx="50" cy="35" r="17"/><path class="emblem" transform="translate(38 23)" d="{}"/>"#,
        gear_icon(t)
    );
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The procedural fallback hides a deleted or misnamed illustration, so
    /// every painted set is checked card by card.
    #[test]
    fn every_card_of_a_painted_set_has_an_illustration() {
        use sixfold_engine::set::{ids_in, SetId, CARDS};
        let sets = [SetId::Base, SetId::Crossroads, SetId::DeepSeals];
        for id in sets.into_iter().flat_map(ids_in) {
            let def = &CARDS[id.0 as usize];
            assert!(art_src(def).is_some(), "{} has no web/cards art", def.name);
        }
    }

    #[test]
    fn special_energies_each_get_their_own_mark() {
        // The one-unit specials, each against the other three and the
        // shared Neutral art they used to reuse (#283, #408).
        let neutral = energy_art(EnergyCard::Basic(Color::Colorless));
        let specials = [
            EnergyCard::AnyColour,
            EnergyCard::Homing,
            EnergyCard::Mending,
            EnergyCard::Anchored,
            EnergyCard::AnyColourWeakStone,
            EnergyCard::StatusWard,
            EnergyCard::Drawing,
        ]
        .map(energy_art);
        for (i, a) in specials.iter().enumerate() {
            assert_ne!(*a, neutral, "special {i} still shows the Neutral art");
            for b in &specials[i + 1..] {
                assert_ne!(a, b, "two special energies share a mark");
            }
        }
    }

    #[test]
    fn special_energy_badges_are_not_the_neutral_glyph() {
        use sixfold_engine::Rarity;
        let neutral = glyph_svg(Color::Colorless);
        let mut seen = Vec::new();
        for e in [
            EnergyCard::AnyColour,
            EnergyCard::Homing,
            EnergyCard::Mending,
            EnergyCard::Anchored,
            EnergyCard::AnyColourWeakStone,
            EnergyCard::StatusWard,
            EnergyCard::Drawing,
        ] {
            let def = CardDef {
                limit_one: false,
                name: "x",
                rarity: Rarity::Energy,
                kind: CardKind::Energy(e),
            };
            let badge = badge_svg(&def).expect("a special energy has a badge");
            let mark = special_path(e).expect("a special energy has a mark");
            assert_eq!(
                badge,
                path_svg(mark),
                "{e:?} badge is not its picture-window mark"
            );
            assert_ne!(
                badge, neutral,
                "{e:?} badge falls back to the Neutral glyph"
            );
            assert!(
                !seen.contains(&badge),
                "{e:?} badge repeats another special's"
            );
            seen.push(badge);
        }
    }

    #[test]
    fn card_art_routes_each_special_to_its_own_mark() {
        use sixfold_engine::Rarity;
        for e in [
            EnergyCard::AnyColour,
            EnergyCard::Homing,
            EnergyCard::Mending,
            EnergyCard::Anchored,
            EnergyCard::AnyColourWeakStone,
            EnergyCard::StatusWard,
            EnergyCard::Drawing,
        ] {
            let def = CardDef {
                limit_one: false,
                name: "x",
                rarity: Rarity::Energy,
                kind: CardKind::Energy(e),
            };
            assert_eq!(card_art(&def), energy_art(e));
        }
    }
}
