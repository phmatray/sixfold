//! AI opponent (R-AI-*): a greedy rule-of-thumb player, in original code.
//!
//! It decides only from what its player may see: [`Game::view`],
//! [`Game::legal_actions`] and the public queries [`Game::preview_attack`],
//! [`Game::retreat_cost`] and [`Game::power_works`]. It always answers with one
//! of the listed actions (R-AI-01) and never looks at hidden cards. Hard looks
//! ahead only on copies made by `Game::determinize`, which deal the unseen cards
//! and the coins anew.
//!
//! A main phase is answered one action per call. Every call walks the same
//! fixed order (R-AI-02, `docs/RULES.md` §16) and takes the first step that
//! applies: draw and search Gear cards, Powers, benching, evolving, support
//! Gear cards, retreat, energy, pre-attack Gear cards, then the best attack or the
//! end of the turn. Each step is a small additive score with a threshold.
//!
//! Use one [`Ai`] per AI player: it remembers a little about the current turn
//! (whether it retreated, which plays it skipped, R-AI-18's no-damage count). Same seed, same choices.

use crate::action::{Action, PromptKind, ARRANGE_MAX};
use crate::card::{
    card, energy_units, Attack, CardId, CardKind, Color, Creature, EnergyCard, PowerKind, Stage,
    Units,
};
use crate::condition::{Placed, Poison, Shield, Special, Status};
use crate::effect::{Choice, Effect, Find};
use crate::game::Game;
use crate::player::InPlay;
use crate::rng::Rng;
use crate::view::{Side, View};

/// How well the AI plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Difficulty {
    /// R-AI-03: skips a valid Gear or Power play one time in four. On
    /// top of the handheld's mistakes, Sixfold's Easy picks any attack that
    /// does something rather than the best one, and retreats only to dodge
    /// a knock-out.
    Easy,
    /// Full heuristics, no random skips.
    #[default]
    Normal,
    /// Normal's heuristics, plus a look ahead in the main phase: each
    /// candidate action is tried on a determinized copy of the game, the
    /// rest of the turn is played out as Normal would, and the position the
    /// opponent then faces is scored.
    Hard,
}

/// How the AI leans, on top of its [`Difficulty`]: a few extra weights in
/// the same scores, not another AI (`docs/WORLD_DESIGN.md` §4.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Style {
    /// The plain heuristics.
    #[default]
    Balanced,
    /// Damage now: energy to the Active first, any usable attack, a retreat
    /// only to dodge a knock-out.
    Aggressive,
    /// Outlasting: heals early, prizes Sleep and Paralysis, retreats a hurt
    /// Active sooner and spreads energy over the Bench.
    Stall,
    /// The weakest target: Bench damage scores by how close it brings a
    /// creature to a knock-out, and a forced switch drags up the lowest HP.
    BenchSniper,
}

/// A Gear card or a creature's Power (by uid), remembered for the turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Play {
    Gear(CardId),
    Power(u32),
}

/// The main-phase steps a Gear card can be played in (R-AI-02).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    Draw,
    Support,
    PreAttack,
}

/// One AI player. Deterministic for a given seed.
#[derive(Debug, Clone)]
pub struct Ai {
    pub difficulty: Difficulty,
    pub style: Style,
    rng: Rng,
    /// The turn the memory below is about.
    turn: Option<u32>,
    actions: u32,
    retreated: bool,
    /// Gear and Powers not to try again this turn.
    done: Vec<Play>,
    /// The last Gear or Power started, in case its choice is cancelled.
    last: Option<Play>,
    /// R-AI-18: my turns in a row that this Active (by uid) ended without a
    /// damaging attack, and whether this turn's attack does damage.
    idle: u32,
    idle_uid: Option<u32>,
    hit: bool,
    /// Look-ahead applies the last decision used (Hard only).
    pub(crate) nodes: u32,
}

/// Main-phase answers per turn before the AI just ends its turn (a safety net).
const MAX_ACTIONS: u32 = 100;

impl Ai {
    pub fn new(seed: u64, difficulty: Difficulty) -> Ai {
        Ai {
            difficulty,
            style: Style::Balanced,
            rng: Rng::new(seed),
            turn: None,
            actions: 0,
            retreated: false,
            done: Vec::new(),
            last: None,
            idle: 0,
            idle_uid: None,
            hit: false,
            nodes: 0,
        }
    }

    /// The same AI with another [`Style`].
    pub fn with_style(mut self, style: Style) -> Ai {
        self.style = style;
        self
    }

    /// Answer the prompt player `me` is being asked. The answer is always one
    /// of `game.legal_actions()`. Panics when `me` isn't being asked.
    pub fn choose_action(&mut self, game: &Game, me: usize) -> Action {
        let v = game.view(me);
        let kind = v
            .prompt
            .expect("the AI is asked only on its own prompt")
            .kind
            .clone();
        let x = Ctx {
            game,
            v,
            me,
            legal: game.legal_actions(),
            style: self.style,
        };
        let hard = self.difficulty == Difficulty::Hard;
        let a = match &kind {
            PromptKind::ChooseActive if hard => hard_setup(&x),
            PromptKind::ChooseActive | PromptKind::ChooseBench => setup(&x),
            PromptKind::MainPhase => self.main_phase(&x),
            PromptKind::ChooseRetreatEnergy { chosen, .. } => retreat_energy(&x, chosen),
            PromptKind::ChooseRetreatTarget { .. } | PromptKind::ChooseReplacement => {
                promote(&x).unwrap_or(Action::Cancel)
            }
            // R-AI-16: at random among the prizes still face down.
            PromptKind::ChoosePrize { .. } => {
                x.legal[self.rng.below(x.legal.len() as u32) as usize]
            }
            PromptKind::Choose {
                effect, options, ..
            } => self.choose(&x, *effect, options),
            PromptKind::Arrange { cards } => arrange(&x, cards),
        };
        if x.legal.contains(&a) {
            a
        } else {
            x.legal[0]
        }
    }

    fn main_phase(&mut self, x: &Ctx) -> Action {
        if self.turn != Some(x.v.turn) {
            let uid = x.mine().active.map(|a| a.uid);
            self.idle = if self.turn.is_none() || self.hit || uid != self.idle_uid {
                0
            } else {
                self.idle + 1
            };
            self.idle_uid = uid;
            self.hit = false;
            self.turn = Some(x.v.turn);
            self.actions = 0;
            self.retreated = false;
            self.done.clear();
        }
        self.actions += 1;
        if self.actions > MAX_ACTIONS {
            return self.attack(x);
        }
        if self.difficulty == Difficulty::Hard {
            return self.look_ahead(x);
        }
        self.heuristic(x)
    }

    /// R-AI-02's fixed order of steps: the first that applies.
    fn heuristic(&mut self, x: &Ctx) -> Action {
        if let Some(a) = self.gear(x, Step::Draw) {
            return a;
        }
        if let Some(a) = self.power(x) {
            return a;
        }
        if let Some(a) = bench(x).or_else(|| evolve(x)) {
            return a;
        }
        if let Some(a) = self.gear(x, Step::Support) {
            return a;
        }
        if let Some(a) = self.retreat(x) {
            return a;
        }
        if let Some(a) = attach(x) {
            return a;
        }
        if let Some(a) = self.gear(x, Step::PreAttack) {
            return a;
        }
        self.attack(x)
    }

    /// The best attack, or the end of the turn; remembers whether it hits.
    fn attack(&mut self, x: &Ctx) -> Action {
        let pick = if self.difficulty == Difficulty::Easy {
            let useful: Vec<usize> = attacks(x).filter(|&i| attack_score(x, i) > 0.0).collect();
            (!useful.is_empty()).then(|| useful[self.rng.below(useful.len() as u32) as usize])
        } else {
            best_attack(x)
        };
        let Some(i) = pick else {
            return Action::Done;
        };
        self.hit = outcomes(x, x.me, i).iter().any(|&(_, d)| d > 0);
        Action::Attack(i)
    }

    /// R-AI-03: Easy skips a valid Gear or Power play one time in four,
    /// and then leaves it for the rest of the turn.
    fn skips(&mut self, play: Play) -> bool {
        let skip = self.difficulty == Difficulty::Easy && self.rng.below(4) == 0;
        if skip {
            self.done.push(play);
        }
        skip
    }

    fn gear(&mut self, x: &Ctx, step: Step) -> Option<Action> {
        for &a in &x.legal {
            let Action::PlayGear(h) = a else { continue };
            let id = x.v.hand[h];
            let CardKind::Gear(t) = &card(id).kind else {
                continue;
            };
            let play = Play::Gear(id);
            if self.done.contains(&play) || gear_step(x, t.effects) != Some(step) {
                continue;
            }
            if self.skips(play) {
                continue;
            }
            // R-AI-13: the force-switch Gear once per turn.
            if t.effects.contains(&Effect::SwitchDefender {
                chooser_is_attacker: true,
            }) {
                self.done.push(play);
            }
            self.last = Some(play);
            return Some(a);
        }
        None
    }

    /// R-AI-17: activated Powers, each by what it does. Every Power is used at
    /// most once per turn by the AI, so a Power without a per-turn limit can't
    /// loop. (A Power that doesn't work isn't listed by the engine.)
    fn power(&mut self, x: &Ctx) -> Option<Action> {
        for &a in &x.legal {
            let Action::UsePower(slot) = a else { continue };
            let c = x.at(x.me, slot)?;
            let play = Play::Power(c.uid);
            let Some(PowerKind::Activated { effects, .. }) =
                c.creature().power.as_ref().map(|p| p.kind)
            else {
                continue;
            };
            if self.done.contains(&play) || !power_wanted(x, slot, effects) {
                continue;
            }
            if self.skips(play) {
                continue;
            }
            self.done.push(play);
            self.last = Some(play);
            return Some(a);
        }
        None
    }

    /// R-AI-07, R-AI-08: retreat a creature in trouble, at most once per turn,
    /// when a clearly better one waits on the Bench. A self-switch Gear is
    /// used instead when the cost is 3 or more, or when retreat isn't possible
    /// (it also frees an Asleep or Paralyzed Active).
    fn retreat(&mut self, x: &Ctx) -> Option<Action> {
        if self.retreated {
            return None;
        }
        let active = x.mine().active?;
        let cond = x.mine().condition;
        let stuck = active
            .creature()
            .attacks
            .iter()
            .all(|a| missing(&active.units(), a.cost) > 1);
        // R-AI-18: two idle turns in a row count as trouble, and each one
        // makes the Bench look 10 points better. Aggressive only runs from a
        // knock-out; Stall also from half its HP gone, and for less.
        let hurt = x.style == Style::Stall && active.damage() >= active.hp;
        let trouble = match x.style {
            _ if self.difficulty == Difficulty::Easy || x.style == Style::Aggressive => {
                in_danger(x)
            }
            _ => in_danger(x) || !cond.is_empty() || stuck || self.idle >= 2 || hurt,
        };
        let margin = if x.style == Style::Stall { 5 } else { 20 };
        let best = x.legal_bench().map(|c| bring_in_score(x, c)).max()?;
        // Shut out by a wall or ward with a Benched creature that gets through.
        let escape = self.difficulty != Difficulty::Easy
            && x.theirs().active.is_some_and(|def| {
                let w = ward(x);
                shut_out(w, active.creature(), def)
                    && x.legal_bench().any(|c| {
                        c.creature().attacks.iter().any(|a| {
                            missing(&c.units(), a.cost) <= 1
                                && gets_through(w, c.creature(), a, def)
                        })
                    })
            });
        if !escape && (!trouble || best <= active_score(x) + margin - 10 * self.idle as i32) {
            return None;
        }
        let switch = x.legal.iter().copied().find(|&a| {
            matches!(a, Action::PlayGear(h)
                if matches!(&card(x.v.hand[h]).kind, CardKind::Gear(t) if t.effects == [Effect::SwitchSelf]))
        });
        let can_retreat = x.has(Action::Retreat);
        let a = match switch {
            Some(t) if x.mine().retreat_cost >= 3 || !can_retreat => t,
            _ if can_retreat => Action::Retreat,
            _ => return None,
        };
        self.retreated = true;
        Some(a)
    }

    fn choose(&mut self, x: &Ctx, effect: Effect, options: &[Choice]) -> Action {
        let picks: Vec<usize> = x
            .legal
            .iter()
            .filter_map(|&a| match a {
                Action::Choose(i) => Some(i),
                _ => None,
            })
            .collect();
        let Some(&first) = picks.first() else {
            // Nothing to pick: back out, and don't start that play again this turn.
            if let Some(play) = self.last {
                self.done.push(play);
            }
            return Action::Cancel;
        };
        let mut best = (i32::MIN, first);
        for &i in &picks {
            let s = choice_score(x, effect, options[i]);
            if s >= best.0 {
                best = (s, i);
            }
        }
        Action::Choose(best.1)
    }
}

// ----- Hard: look ahead -----

/// A Hard decision starts no new round of play-outs once it has used this
/// many applies, so one decision costs at most `NODE_BUDGET + CANDIDATES *
/// ROLLOUT` (about 5 µs each natively: a few ms, inside the 50 ms a phone
/// may spend in wasm).
pub(crate) const NODE_BUDGET: u32 = 600;
/// Most candidate actions tried per decision, Normal's pick first.
const CANDIDATES: usize = 10;
/// Most applies one play-out may use.
const ROLLOUT: u32 = 80;
/// Most rounds of play-outs (one determinized copy each) per decision.
const SAMPLES: u64 = 6;
/// How much better (in thousandths of a win) another action must average
/// to replace Normal's pick.
const MARGIN: i32 = 30;

impl Ai {
    /// Hard's main phase: Normal's pick, unless another action, played out on
    /// determinized copies of the game, leaves a clearly better position.
    fn look_ahead(&mut self, x: &Ctx) -> Action {
        self.nodes = 0;
        let seed = u64::from(self.rng.next_u32()) << 32 | u64::from(self.rng.next_u32());
        let mut normal = self.clone();
        normal.difficulty = Difficulty::Normal;
        let pick = normal.heuristic(x);
        let candidates = self.candidates(x, pick);
        let mut chosen = pick;
        if candidates.len() > 1 {
            // Each candidate's memory of the turn, as Normal would carry on.
            let ais: Vec<Ai> = candidates
                .iter()
                .map(|&a| {
                    if a == pick {
                        return normal.clone();
                    }
                    let mut ai = self.clone();
                    ai.difficulty = Difficulty::Normal;
                    ai.note(x, a);
                    ai
                })
                .collect();
            // Every candidate is played out on the same copies (common
            // random numbers), round after round while the budget lasts.
            let mut totals = vec![0i64; candidates.len()];
            let mut rounds = 0;
            while rounds < SAMPLES && self.nodes < NODE_BUDGET {
                for (i, &a) in candidates.iter().enumerate() {
                    let copy = x.game.determinize(x.me, seed.wrapping_add(rounds));
                    totals[i] += i64::from(self.play_out(copy, x.me, a, ais[i].clone()));
                }
                rounds += 1;
            }
            let mut best = i64::MIN;
            for (i, &a) in candidates.iter().enumerate() {
                let score = totals[i]
                    + if a == pick {
                        i64::from(MARGIN) * rounds as i64
                    } else {
                        0
                    };
                if score > best {
                    (best, chosen) = (score, a);
                }
            }
        }
        if chosen == pick {
            normal.difficulty = Difficulty::Hard;
            normal.nodes = self.nodes;
            *self = normal;
        } else {
            self.note(x, chosen);
        }
        chosen
    }

    /// The main-phase actions worth trying: Normal's pick, attacks, then the
    /// rest, without plays the turn's memory rules out, one per distinct card.
    /// A retreat is tried only when Normal itself picks it, and ending the
    /// turn is not tried instead of an attack: in the Dream Veil mirror those
    /// departures cost more games than the look-ahead could see they cost.
    fn candidates(&self, x: &Ctx, pick: Action) -> Vec<Action> {
        let mut seen = Vec::new();
        let mut out = vec![pick];
        let attacks = x.legal.iter().filter(|a| matches!(a, Action::Attack(_)));
        let rest = x.legal.iter().filter(|a| !matches!(a, Action::Attack(_)));
        for &a in attacks.chain(rest) {
            let key = match a {
                Action::Retreat if self.retreated || pick != Action::Retreat => continue,
                Action::Done if matches!(pick, Action::Attack(_)) => continue,
                Action::UsePower(slot) => {
                    let used = x.at(x.me, slot).map(|c| Play::Power(c.uid));
                    if used.is_some_and(|p| self.done.contains(&p)) {
                        continue;
                    }
                    None
                }
                Action::PlayGear(h) => {
                    let id = x.v.hand[h];
                    let waste = x.mine().active.is_some_and(|me| {
                        matches!(&card(id).kind, CardKind::Gear(t) if wasted(x, me, t.effects))
                    });
                    if waste || self.done.contains(&Play::Gear(id)) {
                        continue;
                    }
                    Some((1, x.v.hand[h], 0))
                }
                Action::PlayBasic(h) => Some((2, x.v.hand[h], 0)),
                Action::Evolve { hand, slot } => Some((3, x.v.hand[hand], slot)),
                Action::AttachEnergy { hand, slot } => Some((4, x.v.hand[hand], slot)),
                _ => None,
            };
            if let Some(k) = key {
                if seen.contains(&k) {
                    continue;
                }
                seen.push(k);
            }
            if !out.contains(&a) && out.len() < CANDIDATES {
                out.push(a);
            }
        }
        out
    }

    /// Remember a main-phase action Hard chose itself, as Normal's steps do,
    /// so the loop guards (one retreat, each Power once) still hold.
    fn note(&mut self, x: &Ctx, a: Action) {
        match a {
            Action::Retreat => self.retreated = true,
            Action::UsePower(slot) => {
                if let Some(c) = x.at(x.me, slot) {
                    self.done.push(Play::Power(c.uid));
                    self.last = Some(Play::Power(c.uid));
                }
            }
            Action::PlayGear(h) => {
                let id = x.v.hand[h];
                if let CardKind::Gear(t) = &card(id).kind {
                    if t.effects.contains(&Effect::SwitchSelf) {
                        self.retreated = true;
                    }
                    if t.effects
                        .iter()
                        .any(|e| matches!(e, Effect::SwitchDefender { .. }))
                    {
                        self.done.push(Play::Gear(id));
                    }
                }
                self.last = Some(Play::Gear(id));
            }
            Action::Attack(i) => self.hit = outcomes(x, x.me, i).iter().any(|&(_, d)| d > 0),
            _ => {}
        }
    }

    /// Play `first` on the copy `g`, then the rest of my turn and the
    /// opponent's whole turn with Normal on both sides, and score the
    /// position at the start of my next turn.
    fn play_out(&mut self, mut g: Game, me: usize, first: Action, mut mine: Ai) -> i32 {
        let turn = g.turn();
        let mut theirs = Ai::new(g.turn().into(), Difficulty::Normal);
        let mut a = first;
        let mut used = 0;
        while g.apply(a).is_ok() {
            used += 1;
            let Some(p) = g.prompt().cloned() else { break };
            let next_turn = p.kind == PromptKind::MainPhase && p.player == me && g.turn() != turn;
            if next_turn || used >= ROLLOUT {
                break;
            }
            a = if p.player == me {
                mine.choose_action(&g, me)
            } else {
                theirs.choose_action(&g, p.player)
            };
        }
        self.nodes += used;
        evaluate(&g, me)
    }
}

/// How good a position is for `me`, from what `me` can see: a logistic
/// model of the chance to win, in thousandths, with one set of weights for
/// when `me` moves next and one for when the opponent does, both fitted on
/// Normal self-play (`fit_evaluation`).
fn evaluate(g: &Game, me: usize) -> i32 {
    if let Some(w) = g.winner() {
        return if w == me { 100_000 } else { -100_000 };
    }
    let f = features(g, me);
    let w = if g.turn_player() == me {
        &WEIGHTS_MOVER
    } else {
        &WEIGHTS
    };
    let z: f32 = f.iter().zip(w).map(|(a, b)| a * b).sum();
    (1000.0 / (1.0 + (-z).exp())) as i32 + status_value(g, me)
}

/// What a stalled Active is worth, in thousandths of a win: a Special
/// condition (the fitted model never sees one: it is rare in Normal
/// self-play) and a poison level. Each side's total stays under
/// `STATUS_CAP`, a small fraction of a prize, so it only tips close calls.
const SPECIAL_VALUE: [(Special, i32); 3] = [
    (Special::Asleep, 20),
    (Special::Paralyzed, 15),
    (Special::Confused, 12),
];
const POISON_VALUE: i32 = 5;
const STATUS_CAP: i32 = 30;

/// Conditions on the opponent's Active count for `me`, mine against me.
fn status_value(g: &Game, me: usize) -> i32 {
    let worth = |p: usize| {
        let c = g.players[p].condition;
        let special = SPECIAL_VALUE
            .iter()
            .find(|&&(s, _)| Some(s) == c.special)
            .map_or(0, |&(_, v)| v);
        let poison = match c.poison {
            Poison::None => 0,
            Poison::Poisoned => POISON_VALUE,
            Poison::DoublePoisoned => 2 * POISON_VALUE,
        };
        (special + poison).min(STATUS_CAP)
    };
    worth(1 - me) - worth(me)
}

const FEATURES: usize = 27;
/// Fitted by `fit_evaluation`, one per entry of [`features`]: the opponent
/// to move, then `me` to move.
const WEIGHTS: [f32; FEATURES] = [
    0.39718226,
    0.7870016,
    0.18753661,
    -0.3754833,
    0.048995342,
    0.0049366252,
    -0.6680076,
    0.6135055,
    -0.10091926,
    -0.003768259,
    0.11002835,
    -0.001954892,
    -0.45910537,
    0.5530678,
    0.0007743411,
    0.099940956,
    -0.8258491,
    0.6170795,
    -0.055078264,
    0.013527156,
    0.04535905,
    -0.081234,
    0.75164086,
    -0.87260026,
    -1.6279335,
    0.6388165,
    -0.17969212,
];

const WEIGHTS_MOVER: [f32; FEATURES] = [
    0.39745295,
    0.78587186,
    0.18689716,
    -0.37343752,
    0.050217204,
    0.0050548324,
    -0.61672324,
    0.66666514,
    0.010532318,
    0.105723314,
    -0.06359801,
    -0.18685217,
    -0.5449137,
    0.46321884,
    -0.11065214,
    -0.00404466,
    -0.47362363,
    0.96004915,
    -0.03862891,
    0.03271243,
    0.16040944,
    0.014248213,
    0.8691288,
    -0.75039935,
    -0.60746765,
    1.7699143,
    0.1487383,
];

/// The position seen by `me`: each entry is mine minus theirs, a chance, a
/// flag, or one side's count.
fn features(g: &Game, me: usize) -> [f32; FEATURES] {
    let [m, o] = [me, 1 - me].map(|p| Ctx {
        game: g,
        v: g.view(p),
        me: p,
        legal: Vec::new(),
        style: Style::Balanced,
    });
    let left = |x: &Ctx| x.mine().prizes.iter().filter(|&&b| b).count() as f32;
    let sum = |x: &Ctx, f: &dyn Fn(&InPlay) -> f32| -> f32 {
        let s = x.mine();
        s.active.into_iter().chain(s.bench).map(f).sum()
    };
    let hp = |x: &Ctx| sum(x, &|c| c.hp as f32) / 100.0;
    let energy = |x: &Ctx| sum(x, &|c| total(&c.units()) as f32);
    let count = |x: &Ctx| sum(x, &|_| 1.0);
    let evolved = |x: &Ctx| sum(x, &|c| (c.stack.len() - 1) as f32);
    let thin = |x: &Ctx| 10usize.saturating_sub(x.mine().deck_count) as f32;
    let alone = |x: &Ctx| f32::from(x.mine().bench.is_empty() as u8);
    let cond = |x: &Ctx| {
        x.mine().active.map_or(0.0, |a| {
            (bring_in_score(x, a) - active_score(x)) as f32 / 40.0
        })
    };
    let ready = |x: &Ctx| {
        x.mine().active.map_or(3.0, |a| {
            a.creature()
                .attacks
                .iter()
                .map(|t| missing(&a.units(), t.cost))
                .min()
                .unwrap_or(3) as f32
        })
    };
    [
        left(&o) - left(&m),
        hp(&m) - hp(&o),
        energy(&m) - energy(&o),
        count(&m) - count(&o),
        evolved(&m) - evolved(&o),
        m.mine().hand_count as f32 - o.mine().hand_count as f32,
        thin(&m),
        thin(&o),
        alone(&m),
        alone(&o),
        ko_chance(&o, 0.7),
        ko_chance(&m, 0.5),
        cond(&m),
        cond(&o),
        ready(&m),
        ready(&o),
        hit(&o, 0.7),
        hit(&m, 0.5),
        on_active(&m, &|c| total(&c.units()) as f32),
        on_active(&o, &|c| total(&c.units()) as f32),
        on_active(&m, &|c| c.hp as f32 / 100.0),
        on_active(&o, &|c| c.hp as f32 / 100.0),
        f32::from(left(&m) == 1.0),
        f32::from(left(&o) == 1.0),
        // A knock-out that ends the game: the last prize, or no Bench left.
        ko_chance(&o, 0.7) * f32::from(alone(&m) > 0.0 || left(&o) == 1.0),
        ko_chance(&m, 0.5) * f32::from(alone(&o) > 0.0 || left(&m) == 1.0),
        1.0,
    ]
}

fn on_active(x: &Ctx, f: &dyn Fn(&InPlay) -> f32) -> f32 {
    x.mine().active.map_or(0.0, f)
}

/// The share of the opposing Active's HP that x's Active takes off on
/// average with its best attack, one energy short counting `short` as much.
fn hit(x: &Ctx, short: f32) -> f32 {
    let (Some(a), Some(d)) = (x.mine().active, x.theirs().active) else {
        return 0.0;
    };
    (0..a.creature().attacks.len())
        .filter_map(|j| {
            let w = match missing(&a.units(), a.creature().attacks[j].cost) {
                0 => 1.0,
                1 => short,
                _ => return None,
            };
            let e: f32 = outcomes(x, x.me, j)
                .iter()
                .map(|&(c, dmg)| c * dmg.min(d.hp) as f32)
                .sum();
            Some(w * e / d.hp.max(1) as f32)
        })
        .fold(0.0, f32::max)
}

/// The chance that x's Active knocks out the opposing Active with one of its
/// attacks, an attack one energy short counting `short` as much.
fn ko_chance(x: &Ctx, short: f32) -> f32 {
    let (Some(a), Some(d)) = (x.mine().active, x.theirs().active) else {
        return 0.0;
    };
    (0..a.creature().attacks.len())
        .filter_map(|j| {
            let w = match missing(&a.units(), a.creature().attacks[j].cost) {
                0 => 1.0,
                1 => short,
                _ => return None,
            };
            let p: f32 = outcomes(x, x.me, j)
                .iter()
                .filter(|&&(_, dmg)| dmg >= d.hp)
                .map(|&(c, _)| c)
                .sum();
            Some(w * p)
        })
        .fold(0.0, f32::max)
}

/// Everything one decision reads.
struct Ctx<'a> {
    game: &'a Game,
    v: View<'a>,
    me: usize,
    legal: Vec<Action>,
    style: Style,
}

impl<'a> Ctx<'a> {
    fn opp(&self) -> usize {
        1 - self.me
    }
    fn mine(&self) -> &Side<'a> {
        &self.v.sides[self.me]
    }
    fn theirs(&self) -> &Side<'a> {
        &self.v.sides[self.opp()]
    }
    fn has(&self, a: Action) -> bool {
        self.legal.contains(&a)
    }
    /// The creature at (p, slot): slot 0 is the Active.
    fn at(&self, p: usize, slot: usize) -> Option<&'a InPlay> {
        let s = &self.v.sides[p];
        if slot == 0 {
            s.active
        } else {
            s.bench.get(slot - 1)
        }
    }
    /// My Benched creatures that could come in (not knocked out).
    fn legal_bench(&self) -> impl Iterator<Item = &'a InPlay> {
        self.mine().bench.iter().filter(|c| c.hp > 0)
    }
    fn in_play(&self) -> usize {
        self.mine().active.iter().count() + self.mine().bench.len()
    }
}

// ----- Setup and promotion -----

/// R-AI-14: every Basic, in hand order: real Basics before Gear-as-Basics.
fn setup(x: &Ctx) -> Action {
    let basic = |real: bool| {
        x.legal
            .iter()
            .copied()
            .find(|&a| matches!(a, Action::PlayBasic(h) if card(x.v.hand[h]).is_basic() == real))
    };
    basic(true).or_else(|| basic(false)).unwrap_or(Action::Done)
}

/// Hard's opening Active: a real Basic that can attack soon, sturdy and quick
/// to retreat, keeping one whose evolution is in hand for the Bench.
fn hard_setup(x: &Ctx) -> Action {
    x.legal
        .iter()
        .copied()
        .filter_map(|a| match a {
            Action::PlayBasic(h) => Some((h, a)),
            _ => None,
        })
        .max_by_key(|&(h, _)| {
            let d = card(x.v.hand[h]);
            let Some(c) = d.creature() else {
                return i32::MIN;
            };
            let cheapest = c.attacks.iter().map(|a| a.cost.len()).min().unwrap_or(4) as i32;
            let evo = x.v.hand.iter().any(|&e| evolves_from(e) == Some(d.name));
            1000 * d.is_basic() as i32 + c.hp as i32
                - 20 * cheapest
                - 10 * c.retreat_cost as i32
                - 30 * evo as i32
        })
        .map_or(Action::Done, |(_, a)| a)
}

/// R-AI-09: the best creature to bring in; ties go to the later slot.
fn promote(x: &Ctx) -> Option<Action> {
    let mut best = None;
    for &a in &x.legal {
        let Action::Promote(slot) = a else { continue };
        let s = bring_in_score(x, x.at(x.me, slot)?);
        if best.is_none_or(|(b, _)| s >= b) {
            best = Some((s, a));
        }
    }
    best.map(|(_, a)| a)
}

/// R-AI-09: how good `c` would be as my Active against the opposing Active.
fn bring_in_score(x: &Ctx, c: &InPlay) -> i32 {
    if c.hp == 0 {
        return i32::MIN;
    }
    let mut s = c.hp as i32;
    if c.is_gear_basic() {
        s -= 100;
    }
    if let Some(def) = x.theirs().active {
        let mine = best_rough(ward(x), c, def, 0);
        s += mine as i32;
        if mine >= def.hp {
            s += 60;
        }
        if best_rough(None, def, c, 1) >= c.hp {
            s -= 50;
        }
        if shut_out(ward(x), c.creature(), def) {
            // More than any HP or damage could make up.
            s -= 1000;
        }
    }
    let need = c
        .creature()
        .attacks
        .iter()
        .map(|a| missing(&c.units(), a.cost))
        .min()
        .unwrap_or(3);
    s - 15 * need as i32 - 5 * c.creature().retreat_cost as i32
}

/// My Active's score as it stands: its conditions count against it.
fn active_score(x: &Ctx) -> i32 {
    let Some(a) = x.mine().active else {
        return i32::MIN;
    };
    let cond = x.mine().condition;
    let mut s = bring_in_score(x, a);
    s -= match cond.poison {
        Poison::None => 0,
        Poison::Poisoned => 20,
        Poison::DoublePoisoned => 40,
    };
    s -= match cond.special {
        None => 0,
        Some(Special::Confused) => 30,
        Some(Special::Asleep | Special::Paralyzed) => 40,
    };
    s
}

/// Which retreat energy to pay with: keep as many attacks payable as possible.
fn retreat_energy(x: &Ctx, chosen: &[usize]) -> Action {
    let Some(active) = x.mine().active else {
        return Action::Cancel;
    };
    let mut best = (-1, Action::Cancel);
    for &a in &x.legal {
        let Action::DiscardEnergy(i) = a else {
            continue;
        };
        let kept: Vec<CardId> = (0..active.energy.len())
            .filter(|j| *j != i && !chosen.contains(j))
            .map(|j| active.energy[j])
            .collect();
        let units = energy_units(&kept);
        let payable = active
            .creature()
            .attacks
            .iter()
            .filter(|atk| missing(&units, atk.cost) == 0)
            .count() as i32;
        if payable > best.0 {
            best = (payable, a);
        }
    }
    best.1
}

// ----- Main-phase steps -----

/// R-AI-04: bench while fewer than 4 creatures are in play. Real Basics first,
/// then one whose evolution is in hand, then the sturdiest.
fn bench(x: &Ctx) -> Option<Action> {
    if x.in_play() >= 4 {
        return None;
    }
    x.legal
        .iter()
        .filter_map(|&a| match a {
            Action::PlayBasic(h) => Some((h, a)),
            _ => None,
        })
        .max_by_key(|&(h, _)| {
            let d = card(x.v.hand[h]);
            let evo = x.v.hand.iter().any(|&e| evolves_from(e) == Some(d.name));
            (d.is_basic(), evo, d.creature().map_or(0, |c| c.hp))
        })
        .map(|(_, a)| a)
}

/// R-AI-05: evolving keeps the damage and the energy and adds HP, better
/// attacks and a cure, so the AI always evolves, the Active first, unless the
/// opposing wall or ward would then shut it out ([`evolves_into_wall`]). A branching
/// line (several awakenings of one Basic in hand) takes the awakening worth
/// the most with the energy already attached ([`evolve_value`]).
fn evolve(x: &Ctx) -> Option<Action> {
    x.legal
        .iter()
        .copied()
        .filter_map(|a| match a {
            Action::Evolve { hand, slot } if !evolves_into_wall(x, hand, slot) => {
                Some((slot, evolve_value(x, hand, slot), a))
            }
            _ => None,
        })
        .min_by_key(|&(slot, value, _)| (slot, std::cmp::Reverse(value)))
        .map(|(_, _, a)| a)
}

/// The opposing Active's working Power when it can shut an attacker out: a
/// threshold wall or an anti-evolution ward. A blocked or hushed one is none.
fn ward(x: &Ctx) -> Option<PowerKind> {
    x.game.passive(x.opp(), 0).filter(|p| {
        matches!(
            p,
            PowerKind::PreventAtLeast(_) | PowerKind::ShieldFromEvolved
        )
    })
}

/// What `ward` lets through of `damage` from an attacker of this stage.
fn lands(ward: Option<PowerKind>, stage: Stage, damage: u16) -> u16 {
    match ward {
        Some(PowerKind::PreventAtLeast(n)) if damage >= n => 0,
        Some(PowerKind::ShieldFromEvolved) if stage != Stage::Basic => 0,
        _ => damage,
    }
}

/// Some outcome of `a`, coins landing either way, can damage `def` through
/// `ward`. An attack whose damage is all computed (copy, per damage, per
/// Bench) counts as getting under a threshold.
fn gets_through(ward: Option<PowerKind>, c: &Creature, a: &Attack, def: &InPlay) -> bool {
    let scales = a.effects.iter().any(|e| {
        matches!(
            e,
            Effect::CopyAttack | Effect::AddPerDamage { .. } | Effect::AddPerBench { .. }
        )
    });
    if a.damage == 0 && scales {
        return ward != Some(PowerKind::ShieldFromEvolved) || c.stage == Stage::Basic;
    }
    let tails = Attack { effects: &[], ..*a };
    [&tails, a]
        .iter()
        .any(|a| lands(ward, c.stage, rough(c.color, a, def)) > 0)
}

/// The threshold wall at opposing (slot) stops `n` damage from an attack.
fn walled_off(x: &Ctx, slot: usize, n: u16) -> bool {
    matches!(x.game.passive(x.opp(), slot), Some(PowerKind::PreventAtLeast(t)) if n >= t)
}

/// No attack of `c` can damage `def` through `ward`.
fn shut_out(ward: Option<PowerKind>, c: &Creature, def: &InPlay) -> bool {
    ward.is_some() && !c.attacks.iter().any(|a| gets_through(ward, c, a, def))
}

/// R-AI-05: don't evolve the Active (or my last creature that can hurt it)
/// into one the opposing wall or ward shuts out.
fn evolves_into_wall(x: &Ctx, hand: usize, slot: usize) -> bool {
    let (Some(c), Some(def)) = (x.at(x.me, slot), x.theirs().active) else {
        return false;
    };
    let Some(to) = card(x.v.hand[hand]).creature() else {
        return false;
    };
    let w = ward(x);
    if shut_out(w, c.creature(), def) || !shut_out(w, to, def) {
        return false;
    }
    let side = x.mine();
    slot == 0
        || !side
            .active
            .into_iter()
            .chain(side.bench)
            .any(|o| o.uid != c.uid && !shut_out(w, o.creature(), def))
}

/// What evolving this slot into this hand card is worth: its best attack's
/// damage, less 15 for each energy unit it still lacks, then its HP.
fn evolve_value(x: &Ctx, hand: usize, slot: usize) -> (i32, u16) {
    let Some(c) = x.at(x.me, slot) else {
        return (0, 0);
    };
    let units = c.units();
    let Some(to) = card(x.v.hand[hand]).creature() else {
        return (0, 0);
    };
    let attack = to
        .attacks
        .iter()
        .map(|a| a.damage as i32 - 15 * missing(&units, a.cost) as i32)
        .max()
        .unwrap_or(0);
    (attack, to.hp)
}

/// R-AI-06: attach to the creature the energy helps most. It must bring an
/// attack closer (its own, or one of an evolution in hand); finishing the
/// Active's attack scores more, and a knock-out much more. Ties go to the
/// lower slot.
fn attach(x: &Ctx) -> Option<Action> {
    let mut best: Option<(i32, Action)> = None;
    for &a in &x.legal {
        let Action::AttachEnergy { hand, slot } = a else {
            continue;
        };
        let Some(s) = attach_score(x, x.v.hand[hand], slot) else {
            continue;
        };
        if best.is_none_or(|(b, _)| s > b) {
            best = Some((s, a));
        }
    }
    best.map(|(_, a)| a)
}

fn attach_score(x: &Ctx, energy: CardId, slot: usize) -> Option<i32> {
    let c = x.at(x.me, slot)?;
    let before = c.units();
    let after = add_units(before, energy);
    let mut best = None;
    // An attack the opposing wall or ward prevents is worth no damage.
    let w = ward(x);
    let worth = |of: &Creature, atk: &Attack| {
        let through = x
            .theirs()
            .active
            .is_none_or(|d| lands(w, of.stage, rough(of.color, atk, d)) > 0);
        if atk.damage == 0 || through {
            atk.damage as i32 / 2
        } else {
            -10
        }
    };
    for (i, atk) in c.creature().attacks.iter().enumerate() {
        let (was, now) = (missing(&before, atk.cost), missing(&after, atk.cost));
        if now >= was {
            continue;
        }
        let mut s = 20 + worth(c.creature(), atk) - 10 * now as i32;
        if slot == 0 && now == 0 {
            s += 30;
            let ko = x.game.preview_attack(x.me, i).zip(x.theirs().active);
            if ko.is_some_and(|(hit, def)| hit.amount >= def.hp) {
                s += 100;
            }
        }
        best = best.max(Some(s));
    }
    let name = card(c.top()).name;
    for &e in x.v.hand.iter().filter(|&&e| evolves_from(e) == Some(name)) {
        let Some(to) = card(e).creature() else {
            continue;
        };
        for atk in to.attacks {
            let (was, now) = (missing(&before, atk.cost), missing(&after, atk.cost));
            if now < was {
                best = best.max(Some(10 + worth(to, atk) - 10 * now as i32));
            }
        }
    }
    let mut s = best?;
    // Don't feed an Active that is about to be knocked out, unless it wins now.
    if slot == 0 && s < 100 && in_danger(x) {
        s -= 30;
    }
    // R-ENERGY-09: what being made weak to Stone would add to a Stone hit,
    // worth half its damage like an attack's. Nothing if already weak to it
    // (a changed weakness is left out: the energy outlasts it).
    let drawback = matches!(
        card(energy).kind,
        CardKind::Energy(EnergyCard::AnyColourWeakStone)
    );
    if drawback && !c.weak_to(c.creature().weakness, Color::Fighting) {
        let hit = stone_hit(x, c);
        s -= hit as i32 / 2;
        // Don't hand them a knock-out they didn't have, unless this wins now.
        let hp = c.hp.saturating_sub(poison(x));
        if slot == 0 && s < 100 && hit < hp && 2 * hit >= hp {
            s -= 100;
        }
    }
    match x.style {
        Style::Aggressive if slot == 0 => s += 25,
        Style::Stall if slot > 0 => s += 15,
        _ => {}
    }
    Some(s)
}

/// The biggest Stone attack they can bring to bear on `def`: any of their
/// Active's, or a Benched creature's at most one energy short.
fn stone_hit(x: &Ctx, def: &InPlay) -> u16 {
    let side = x.theirs();
    let active = side.active.map(|c| (c, u32::MAX));
    active
        .into_iter()
        .chain(side.bench.iter().map(|c| (c, 1)))
        .filter(|&(c, _)| color(c) == Color::Fighting)
        .flat_map(|(c, short)| {
            let attacks = c.creature().attacks.iter();
            attacks
                .filter(move |a| missing(&c.units(), a.cost) <= short)
                .map(move |a| (c, a))
        })
        .filter(|(_, a)| !a.effects.contains(&Effect::IgnoreWeaknessResistance))
        .map(|(c, a)| {
            let per_damage = a.effects.iter().fold(0_u16, |sum, e| match *e {
                Effect::AddPerDamage { per, own } => {
                    let hurt = if own { c } else { def }.damage() / 10;
                    sum.saturating_add(hurt.saturating_mul(per))
                }
                _ => sum,
            });
            a.damage
                .saturating_add(avg_heads(a))
                .saturating_add(per_damage)
        })
        .max()
        .unwrap_or(0)
}

/// When a Gear card is worth playing, and in which step (R-AI-11/12/13).
/// `None` means not now.
fn gear_step(x: &Ctx, effects: &[Effect]) -> Option<Step> {
    use Effect::*;
    let active = x.mine().active?;
    let deck = x.mine().deck_count;
    // R-AI-12: discard-hand-and-draw only with a big deck and a poor hand.
    if effects.contains(&DiscardHand) {
        return (deck >= 15 && x.v.hand.len() <= 3).then_some(Step::Draw);
    }
    // ponytail: the AI doesn't know these yet and would hurt itself with them.
    if effects.iter().any(misplayed) {
        return None;
    }
    if wasted(x, active, effects) {
        return None;
    }
    // The first effect that does something decides the step.
    effects.iter().find_map(|&e| effect_step(x, active, e))
}

/// Playing this Gear now would gain nothing, or cost more than it should.
/// Holds at every difficulty.
fn wasted(x: &Ctx, active: &InPlay, effects: &[Effect]) -> bool {
    // A cost is paid whatever the rest gains: not with energy the Active needs.
    effects.iter().any(|e| spends_needed_energy(active, e))
        || effects.iter().all(|e| match e {
            // A second shield Gear would only replace the first.
            Effect::Protect { .. } => x.mine().effects.gear_shield.is_some(),
            // Gloves already on, or no attack of their Active to soften: it
            // can't pay one next turn, is Paralyzed, or goes down first.
            Effect::Place {
                placed: placed @ Placed::Weaken(_),
                ..
            } => {
                let opp = x.theirs();
                opp.effects.has(*placed)
                    || opp.condition.special == Some(Special::Paralyzed)
                    || (sure_ko(x) && !may_miss(x))
                    || threat(x) == 0
            }
            // Nothing to hush: no Power, or one a condition or hush has off.
            Effect::Place {
                placed: Placed::PowersOff,
                ..
            } => {
                let opp = x.theirs();
                opp.condition.special.is_some()
                    || opp.effects.has(Placed::PowersOff)
                    || opp.active.is_none_or(|d| d.creature().power.is_none())
            }
            _ => false,
        })
}

/// The step one effect of a Gear card is worth playing in; `None` if it would
/// be wasted now.
fn effect_step(x: &Ctx, active: &InPlay, effect: Effect) -> Option<Step> {
    use Effect::*;
    let deck = x.mine().deck_count;
    let yes = |step, ok: bool| ok.then_some(step);
    match effect {
        // R-AI-12
        Draw(_) => yes(Step::Draw, deck >= 10),
        Search(find) => yes(Step::Draw, deck >= 5 && search_wanted(x, find)),
        Recover(_) => Some(Step::Draw),
        // R-AI-20: a damaged Basic is a prize on offer, so only to fill the board.
        BenchFromDiscard => yes(Step::Support, x.in_play() < 4),
        // Last, after the draws, searches and attachments from the deck, which
        // would draw or shuffle the order away.
        Arrange(_) => yes(Step::PreAttack, deck >= 2),
        DrawPerPrizeTaken { base } => yes(Step::Draw, deck >= 10 && base > 0),
        Trade => yes(Step::Draw, deck >= 5),
        // Only to rescue a badly hurt Benched Hexon.
        PickUp => yes(
            Step::Support,
            x.mine().bench.iter().any(|c| c.damage() >= 30),
        ),
        Heal(n) => yes(Step::Support, active.damage() >= n.min(heal_at(x))),
        HealAll(n) => yes(Step::Support, side_damage(x.mine(), n) >= heal_at(x)),
        AttachFromDeck(_) => {
            let short = active
                .creature()
                .attacks
                .iter()
                .any(|a| missing(&active.units(), a.cost) > 0);
            yes(Step::Support, short)
        }
        // R-AI-13
        SwitchDefender { .. } => yes(
            Step::Support,
            !sure_ko(x) && (ko_able_bench(x) || softer_bench(x)),
        ),
        // R-AI-11
        AttachPlus10 => yes(Step::PreAttack, plus10_makes_ko(x)),
        AttachMinus20 => {
            let t = threat(x).saturating_add(poison(x));
            yes(Step::PreAttack, t >= active.hp && t < active.hp + 20)
        }
        // Once the energy is down, right before the attack; `wasted` holds it
        // back when no attack is coming.
        Place {
            placed: Placed::Weaken(_),
            ..
        } => Some(Step::PreAttack),
        // Only when it brings damage onto their Active.
        MoveDamage { .. } => yes(Step::Support, damage_to_pile(x)),
        MoveEnergy => yes(Step::Support, energy_move_wanted(x)),
        // Evolving past a stage can walk into a wall or ward: hold it.
        StageSkip => yes(Step::Support, ward(x).is_none()),
        // Played only by the retreat step (R-AI-08).
        SwitchSelf => None,
        // A cost, never a gain.
        DiscardEnergy { .. } => None,
        // Cure, Devolve, StageSkip, energy removal and the rest: the engine
        // lists them only when they can do something.
        _ => Some(Step::Support),
    }
}

/// Paying this effect's energy cost would leave an attack of the Active further
/// from being paid for. The cost takes the last-attached energy.
fn spends_needed_energy(active: &InPlay, effect: &Effect) -> bool {
    let Effect::DiscardEnergy { count, .. } = *effect else {
        return false;
    };
    let mut after = active.clone();
    after
        .energy
        .truncate(active.energy.len().saturating_sub(count.into()));
    active
        .creature()
        .attacks
        .iter()
        .any(|a| missing(&after.units(), a.cost) > missing(&active.units(), a.cost))
}

/// The damage a heal waits for: Stall heals sooner.
fn heal_at(x: &Ctx) -> u16 {
    if x.style == Style::Stall {
        10
    } else {
        20
    }
}

/// Bench sniper: an opposing Benched creature with less HP left than the
/// defender, worth dragging up.
fn softer_bench(x: &Ctx) -> bool {
    let Some(def) = x.theirs().active else {
        return false;
    };
    x.style == Style::BenchSniper && x.theirs().bench.iter().any(|c| c.hp > 0 && c.hp < def.hp)
}

fn search_wanted(x: &Ctx, find: Find) -> bool {
    match find {
        Find::Basic => x.in_play() < 4,
        Find::BasicEnergy => {
            !x.v.hand
                .iter()
                .any(|&c| matches!(card(c).kind, CardKind::Energy(_)))
        }
        _ => true,
    }
}

/// The AI doesn't reset its Bench: it would only throw creatures away.
fn misplayed(e: &Effect) -> bool {
    matches!(e, Effect::BenchToDeck)
}

/// Damage waits on their Bench to be moved onto their Active (which keeps
/// 10 HP, so a move never knocks out by itself; the attack after it does).
fn damage_to_pile(x: &Ctx) -> bool {
    let opp = x.theirs();
    opp.active.is_some_and(|d| d.hp > 10) && opp.bench.iter().any(|c| c.damage() > 0)
}

/// Moving this energy from a Benched creature pays for an attack of my
/// Active that it can't pay now.
fn completes_attack(x: &Ctx, from: usize, energy: CardId, to: usize) -> bool {
    let Some(active) = x.mine().active else {
        return false;
    };
    let before = active.units();
    let after = add_units(before, energy);
    from != 0
        && to == 0
        && active
            .creature()
            .attacks
            .iter()
            .any(|a| missing(&before, a.cost) > 0 && missing(&after, a.cost) == 0)
}

fn energy_move_wanted(x: &Ctx) -> bool {
    x.mine()
        .bench
        .iter()
        .enumerate()
        .any(|(i, c)| c.energy.iter().any(|&e| completes_attack(x, i + 1, e, 0)))
}

/// R-AI-17: each Power by what it does.
fn power_wanted(x: &Ctx, slot: usize, effects: &[Effect]) -> bool {
    use Effect::*;
    let costly = |e: &Effect| {
        matches!(
            e,
            Recoil(_)
                | InflictSelf(_)
                | DiscardEnergy { .. }
                | DiscardAllEnergy
                | DiscardHand
                | SwitchSelf
                | SwitchDefender { .. }
        )
    };
    if effects.iter().any(misplayed) {
        return false;
    }
    if effects.iter().any(costly) {
        return false;
    }
    let Some(active) = x.mine().active else {
        return false;
    };
    match effects.first() {
        Some(Heal(_)) => active.damage() >= 10,
        Some(HealAll(n)) => side_damage(x.mine(), *n) >= 10,
        Some(Draw(_)) => x.mine().deck_count >= 10,
        Some(Search(_)) => x.mine().deck_count >= 5,
        Some(MoveDamage { .. }) => damage_to_pile(x),
        Some(MoveEnergy) => energy_move_wanted(x),
        Some(SetOwnColor(c)) => {
            let weak = x
                .theirs()
                .active
                .is_some_and(|d| weak_to(x.theirs(), d, *c));
            slot == 0 && weak && color(active) != *c
        }
        _ => true,
    }
}

/// How much a heal of `n` on each creature would remove on this side.
fn side_damage(side: &Side, n: u16) -> u16 {
    side.active
        .into_iter()
        .chain(side.bench)
        .map(|c| n.min(c.damage()))
        .sum()
}

/// R-AI-11: the +10 Gear turns a hit that falls 10 short into a knock-out.
fn plus10_makes_ko(x: &Ctx) -> bool {
    let Some(def) = x.theirs().active else {
        return false;
    };
    let stage = x.mine().active.map_or(Stage::Basic, |a| a.creature().stage);
    !sure_ko(x)
        && attacks(x).any(|i| {
            x.game.preview_attack(x.me, i).is_some_and(|h| {
                // +10 can push a hit over a wall's threshold.
                let more = h.amount.saturating_add(10);
                h.amount > 0 && more >= def.hp && lands(ward(x), stage, more) > 0
            })
        })
}

/// R-AI-13: an opposing Benched creature my Active could knock out.
fn ko_able_bench(x: &Ctx) -> bool {
    let Some(me) = x.mine().active else {
        return false;
    };
    x.theirs()
        .bench
        .iter()
        .enumerate()
        .any(|(i, c)| best_rough(x.game.passive(x.opp(), i + 1), me, c, 0) >= c.hp)
}

/// One of my usable attacks knocks out the defender even with every coin tails.
fn sure_ko(x: &Ctx) -> bool {
    let Some(def) = x.theirs().active else {
        return false;
    };
    attacks(x).any(|i| {
        x.game
            .preview_attack(x.me, i)
            .is_some_and(|h| h.amount >= def.hp)
    })
}

/// A coin can still stop my attack: Confusion, the accuracy flip or the
/// defender's coin prevention.
fn may_miss(x: &Ctx) -> bool {
    x.mine().condition.is_confused()
        || x.mine().effects.has(Placed::Accuracy)
        || x.game.passive(x.opp(), 0) == Some(PowerKind::CoinPrevention)
}

/// My usable attacks, by index.
fn attacks<'b>(x: &'b Ctx) -> impl Iterator<Item = usize> + 'b {
    x.legal.iter().filter_map(|&a| match a {
        Action::Attack(i) => Some(i),
        _ => None,
    })
}

// ----- Attacks -----

/// R-AI-10: the usable attack with the best score, if any scores above 0.
/// Ties go to the later attack.
fn best_attack(x: &Ctx) -> Option<usize> {
    let mut best: Option<(f32, usize)> = None;
    for i in attacks(x) {
        let s = attack_score(x, i);
        if best.is_none_or(|(b, _)| s >= b) {
            best = Some((s, i));
        }
    }
    // Aggressive takes any attack that doesn't give a prize away.
    let floor = if x.style == Style::Aggressive {
        -100.0
    } else {
        0.0
    };
    best.filter(|&(s, _)| s > floor).map(|(_, i)| i)
}

/// Expected damage (capped at the defender's HP), +100 times the chance of a
/// knock-out, plus a value for each effect.
fn attack_score(x: &Ctx, i: usize) -> f32 {
    let (Some(me), Some(def)) = (x.mine().active, x.theirs().active) else {
        return 0.0;
    };
    let hp = def.hp;
    let outs = outcomes(x, x.me, i);
    let mut s: f32 = outs
        .iter()
        .map(|&(chance, d)| chance * (d.min(hp) as f32 + if d >= hp { 100.0 } else { 0.0 }))
        .sum();
    // R-DMG-13: a coin-flip defender's heads drops a queued condition, a placed
    // effect and every After-phase effect aimed at it (the damage side is in
    // `outcomes`). The duel flips only on a direct-damage attack (`pd.direct`,
    // resolve.rs) that deals damage or queues or places something, so the
    // After-phase effects are halved only then.
    let flip = x.game.passive(x.opp(), 0) == Some(PowerKind::CoinPrevention);
    let attack = &me.creature().attacks[i];
    let queues_or_places = |e: &Effect| {
        matches!(
            e,
            Effect::Inflict { .. } | Effect::Place { .. } | Effect::DisableAttack
        )
    };
    let direct = attack.damage > 0
        || attack.effects.iter().any(|e| {
            matches!(
                e,
                Effect::AddPerHeads { .. }
                    | Effect::AddPerDamage { .. }
                    | Effect::AddPerBench { .. }
            )
        });
    let fires = flip
        && direct
        && (outs.iter().any(|&(_, d)| d > 0) || attack.effects.iter().any(queues_or_places));
    for e in attack.effects {
        let v = effect_value(x, me, def, e);
        let on_defender = queues_or_places(e);
        let after_phase = matches!(
            e,
            Effect::DiscardDefenderEnergy
                | Effect::Devolve
                | Effect::SwitchDefender { .. }
                | Effect::DefenderWeakness(_)
        );
        s += if (flip && on_defender) || (fires && after_phase) {
            v / 2.0
        } else {
            v
        };
    }
    // R-STATUS-06: a Confused attacker fails on tails and hurts itself.
    if x.mine().condition.is_confused() || x.mine().effects.has(Placed::Accuracy) {
        s = s / 2.0 - 10.0;
    }
    s
}

/// The AI's price for the two shields the deck budget also prices (20 and 15 in
/// `set::budget`). The AI prices a turn on its own scale (docs/BALANCE.md), so the
/// two stay separate on purpose; retuning these changes AI play and needs
/// `hard_deviations_dream_veil` rerun.
const AI_HALVE_PRICE: f32 = 25.0;
const AI_COUNTER_KO_PRICE: f32 = 20.0;

/// What one attack effect is worth, in damage points.
fn effect_value(x: &Ctx, me: &InPlay, def: &InPlay, e: &Effect) -> f32 {
    use Effect::*;
    // A whole-attack shield, or my evolved attacker against a ward.
    let negated = x.game.attack_negated(x.me);
    let coin = |c: bool| if c { 0.5 } else { 1.0 };
    let stall = x.style == Style::Stall;
    // Damage to a creature off the Active spot. The sniper scores it by how
    // close it brings that creature to a knock-out, and a knock-out like an
    // Active one.
    let hits = |c: &InPlay, n: u16| match (x.style, c.hp <= n) {
        (Style::BenchSniper, true) => 100.0 + c.hp as f32,
        (Style::BenchSniper, false) => n as f32 * (1.0 + 6.0 * n as f32 / c.hp.max(1) as f32),
        (_, true) => 60.0,
        (_, false) => n as f32,
    };
    let v = match *e {
        Inflict { status, coin: c } if !negated && !status_immune(x) => {
            let (lock, other) = if stall { (2.0, 1.5) } else { (1.0, 1.0) };
            coin(c)
                * match status {
                    Status::Paralyzed => 40.0 * lock,
                    Status::Asleep => 25.0 * lock,
                    Status::Confused => 25.0 * other,
                    Status::Poisoned => 20.0 * other,
                    Status::DoublePoisoned => 30.0 * other,
                }
        }
        Place { placed, coin: c } if !negated => {
            coin(c)
                * match placed {
                    Placed::CantAttack => 40.0,
                    Placed::Accuracy => 20.0,
                    Placed::Weaken(n) => n as f32,
                    Placed::CantRetreat | Placed::DisabledAttack(_) | Placed::PowersOff => 10.0,
                }
        }
        Protect { shield, coin: c } => {
            coin(c)
                * match shield {
                    Shield::PreventAll => 40.0,
                    Shield::PreventDamage => 35.0,
                    Shield::Reduce(n) => n as f32,
                    Shield::PreventBelow(n) => n as f32 / 2.0,
                    Shield::Halve => AI_HALVE_PRICE,
                    Shield::CounterKo => AI_COUNTER_KO_PRICE,
                }
        }
        DisableAttack if !negated => 15.0,
        DiscardDefenderEnergy if !negated && !def.energy.is_empty() => 20.0,
        Devolve if !negated && def.stack.len() > 1 => 40.0,
        SwitchDefender {
            chooser_is_attacker: true,
        } if !negated => 10.0,
        DefenderWeakness(c) if !negated => {
            if c == color(me) && !weak_to(x.theirs(), def, c) {
                20.0
            } else {
                5.0
            }
        }
        Snipe(n) => {
            let opp = x.theirs();
            // A threshold wall or a ward also stops a snipe on the Active.
            let stage = me.creature().stage;
            opp.active
                .filter(|_| !negated && lands(ward(x), stage, n) > 0)
                .into_iter()
                .chain(
                    opp.bench
                        .iter()
                        .enumerate()
                        .filter(|&(i, _)| !walled_off(x, i + 1, n))
                        .map(|(_, c)| c),
                )
                .map(|c| hits(c, n))
                .fold(0.0, f32::max)
        }
        BenchDamage {
            amount,
            own,
            opponent,
        } => {
            let sum = |side: &Side| -> f32 { side.bench.iter().map(|c| hits(c, amount)).sum() };
            let theirs = if opponent { sum(x.theirs()) } else { 0.0 };
            let mine = if own { sum(x.mine()) } else { 0.0 };
            theirs - 1.5 * mine
        }
        // Recoil that knocks out my own Active gives a prize away.
        Recoil(n) => {
            if me.hp <= n {
                -150.0
            } else {
                -(n as f32) / 2.0
            }
        }
        DiscardEnergy { count, .. } => -10.0 * count as f32,
        DiscardAllEnergy => -10.0 * me.energy.len() as f32,
        Heal(n) => n.min(me.damage()) as f32 * if stall { 2.0 } else { 1.0 },
        HealAll(n) => side_damage(x.mine(), n) as f32 * if stall { 2.0 } else { 1.0 },
        AttachFromDeck(_) if x.mine().deck_count > 0 => 15.0,
        // A road call: 10 per Benched Basic still wanted (R-AI-04's 4 in play)
        // that the deck can supply, 10 more on an empty Bench (one knock-out
        // from losing), half as much again in the opening.
        BenchFromDeck(_) => {
            let open = 4usize.saturating_sub(x.in_play()).min(unseen_basics(x));
            let early = if x.v.turn < 6 { 1.5 } else { 1.0 };
            let alone = open > 0 && x.in_play() == 1;
            10.0 * (open + usize::from(alone)) as f32 * early
        }
        // Worth half the best attack I could pay for next turn.
        DoubleNextAttack => {
            me.creature()
                .attacks
                .iter()
                .filter(|a| missing(&me.units(), a.cost) <= 1)
                .map(|a| a.damage)
                .max()
                .unwrap_or(0) as f32
                / 2.0
        }
        CopyAttack => def
            .creature()
            .attacks
            .iter()
            .map(|a| a.damage.saturating_add(avg_heads(a)))
            .max()
            .unwrap_or(0) as f32,
        OwnResistance(c) => {
            if c == color(def) {
                15.0
            } else {
                2.0
            }
        }
        GearLock => 5.0,
        InflictSelf(_) => -30.0,
        MoveDamage { amount } if !negated && damage_to_pile(x) => f32::from(amount),
        MoveEnergy => 5.0,
        // ponytail: the look itself has no price; `threat` reads the hand once
        // shown. A Bench reset is never worth anything to the AI.
        RevealHand | BenchToDeck => 0.0,
        _ => 0.0,
    };
    v
}

/// Basics among my cards not seen yet: deck and Prizes pooled, which the deck
/// list gives away, so no hidden card is looked at.
fn unseen_basics(x: &Ctx) -> usize {
    let p = &x.game.players[x.me];
    p.deck
        .iter()
        .chain(p.prizes.iter().flatten())
        .filter(|&&c| card(c).is_basic())
        .count()
}

/// The defender's Ward energy or Power makes it immune to conditions right now.
fn status_immune(x: &Ctx) -> bool {
    let def = x.theirs().active;
    def.is_some_and(|d| d.holds(EnergyCard::StatusWard))
        || def
            .and_then(|d| d.creature().power.as_ref())
            .is_some_and(|p| p.kind == PowerKind::StatusImmune)
            && x.game.power_works(x.opp(), 0)
}

/// Player `p`'s attack `i` on the opposing Active, as (chance, damage) for each
/// combination of heads across its `AddPerHeads` effects. Each one goes through the duel's own damage rule
/// (`attack_damage`), so weakness, resistance, the any-colour energy's -10,
/// +10 and -20, doubling and shields count here as they do in play. A
/// defender with coin-flip prevention (R-DMG-13) splits each damaging outcome
/// in two: half the chance keeps the damage, half is negated to 0.
fn outcomes(x: &Ctx, p: usize, i: usize) -> Vec<(f32, u16)> {
    if x.game.preview_attack(p, i).is_none() {
        return Vec::new();
    }
    let Some(att) = x.v.sides[p].active else {
        return Vec::new();
    };
    let atk = &att.creature().attacks[i];
    let ignore = atk.effects.contains(&Effect::IgnoreWeaknessResistance);
    let base = atk.damage as i32 + x.game.effect_bonus(p, atk.effects);
    let negated = x.game.attack_negated(p);
    let flip = x.game.passive(1 - p, 0) == Some(PowerKind::CoinPrevention);
    let split = heads_split(atk.effects);
    let mut out = Vec::with_capacity(split.len() * 2);
    for (chance, extra) in split {
        let dmg = base + extra;
        let amount = x.game.attack_damage(p, dmg, ignore, negated).amount;
        if flip && amount > 0 {
            out.push((chance / 2.0, amount));
            out.push((chance / 2.0, 0));
        } else {
            out.push((chance, amount));
        }
    }
    out
}

/// The most the opposing Active could do to mine next turn: its attacks that
/// it can pay now or after one more attachment, every coin heads. With their
/// hand revealed (R-EFFECT-09), only the energy it holds can be that one.
fn threat(x: &Ctx) -> u16 {
    let Some(def) = x.theirs().active else {
        return 0;
    };
    let units = def.units();
    let shown = x.theirs().revealed_hand;
    let payable = |cost: &[Color]| match shown {
        None => missing(&units, cost) <= 1,
        Some(hand) => {
            missing(&units, cost) == 0
                || hand.iter().any(|&e| {
                    matches!(card(e).kind, CardKind::Energy(_))
                        && missing(&add_units(units, e), cost) == 0
                })
        }
    };
    (0..def.creature().attacks.len())
        .filter(|&j| payable(def.creature().attacks[j].cost))
        .flat_map(|j| outcomes(x, x.opp(), j))
        .map(|(_, d)| d)
        .max()
        .unwrap_or(0)
}

/// Poison damage my Active takes between turns (R-STATUS-08).
fn poison(x: &Ctx) -> u16 {
    match x.mine().condition.poison {
        Poison::None => 0,
        Poison::Poisoned => 10,
        Poison::DoublePoisoned => 20,
    }
}

/// My Active could be knocked out before my next turn.
fn in_danger(x: &Ctx) -> bool {
    x.mine()
        .active
        .is_some_and(|a| threat(x).saturating_add(poison(x)) >= a.hp)
}

// ----- Choices -----

/// How good one option of a `Choose` prompt is for this effect (higher wins).
fn choice_score(x: &Ctx, effect: Effect, choice: Choice) -> i32 {
    use Effect::*;
    match choice {
        Choice::Slot { player, slot } => {
            let Some(c) = x.at(player, slot) else {
                return i32::MIN;
            };
            if player == x.me {
                match effect {
                    AttachMinus20 => i32::from(slot == 0),
                    // Scoop up the most hurt one with the least invested.
                    PickUp => {
                        c.damage() as i32 - 10 * c.energy.len() as i32 - 5 * c.stack.len() as i32
                    }
                    _ => bring_in_score(x, c),
                }
            } else if let SwitchDefender { .. } = effect {
                // R-AI-13: one I can knock out, then one weak to me, then one
                // with little energy and HP.
                let me = x.mine().active;
                let ward = x.game.passive(player, slot);
                let ko = me.is_some_and(|m| best_rough(ward, m, c, 0) >= c.hp);
                if x.style == Style::BenchSniper {
                    // The lowest HP left.
                    return 1000 * ko as i32 - c.hp as i32;
                }
                let weak = me.is_some_and(|m| c.weak_to(c.creature().weakness, color(m)));
                1000 * ko as i32 + 100 * weak as i32 - 20 * c.energy.len() as i32 - c.hp as i32
            } else {
                // Damage to an opposing creature: the knock-out worth most.
                let n = match effect {
                    Snipe(n) => n,
                    _ => 0,
                };
                if walled_off(x, slot, n) {
                    i32::MIN + 1
                } else if c.hp <= n {
                    1000 + 100 * c.stack.len() as i32 + 10 * c.energy.len() as i32
                } else {
                    -(c.hp as i32)
                }
            }
        }
        // The knock-out comes later: load the creature closest to one.
        Choice::MoveDamage { from, to } => {
            let opp = x.opp();
            // Onto their Active first, off it last: moving damage away heals it.
            let active = i32::from(to == 0) - i32::from(from == 0);
            x.at(opp, to)
                .zip(x.at(opp, from))
                .map_or(i32::MIN, |(c, src)| {
                    1000 * active - c.hp as i32 + src.damage() as i32
                })
        }
        // Feed the Active from the Bench, paying for an attack if one can.
        Choice::MoveEnergy { from, energy, to } => {
            10 * i32::from(completes_attack(x, from, energy, to)) + i32::from(to == 0)
                - i32::from(from == 0)
        }
        Choice::Energy(i) => {
            // The energy whose loss hurts the defender's attacks most.
            let Some(def) = x.theirs().active else {
                return 0;
            };
            let mut kept = def.energy.clone();
            let gone = kept.remove(i);
            let units = energy_units(&kept);
            let loss: u32 = def
                .creature()
                .attacks
                .iter()
                .map(|a| missing(&units, a.cost) - missing(&def.units(), a.cost))
                .sum();
            10 * loss as i32 + total(&energy_units(&[gone])) as i32
        }
        Choice::Attack(j) => {
            let Some(def) = x.theirs().active else {
                return 0;
            };
            let a = &def.creature().attacks[j];
            let ready = missing(&def.units(), a.cost) <= 1;
            a.damage.saturating_add(avg_heads(a)) as i32
                + if effect == DisableAttack && ready {
                    50
                } else {
                    0
                }
        }
        Choice::Card(id) => card_score(x, id),
        Choice::Evolve { slot, .. } => i32::from(slot == 0),
        Choice::Trade { hand, deck } => {
            let given = x.v.hand.get(hand).map_or(0, |&h| card_score(x, h));
            card_score(x, deck) - given
        }
    }
}

/// R-AI-20: the most wanted card goes on top, and so on down.
fn arrange(x: &Ctx, cards: &[CardId]) -> Action {
    let mut order: [u8; ARRANGE_MAX] = std::array::from_fn(|i| i as u8);
    order[..cards.len()].sort_by_key(|&i| std::cmp::Reverse(card_score(x, cards[usize::from(i)])));
    Action::Arrange(order)
}

/// How much a deck or discard card is wanted in hand.
fn card_score(x: &Ctx, id: CardId) -> i32 {
    let mine = x.mine();
    let in_play: Vec<&InPlay> = mine.active.iter().copied().chain(mine.bench).collect();
    match &card(id).kind {
        CardKind::Creature(c) if c.stage != Stage::Basic => {
            let fits = in_play
                .iter()
                .any(|p| Some(card(p.top()).name) == c.evolves_from);
            if fits {
                60 + c.hp as i32 / 10
            } else {
                5
            }
        }
        CardKind::Creature(c) => 30 + if x.in_play() < 4 { 20 } else { 0 } + c.hp as i32 / 10,
        // A seal shard, while an Awaken 1 in hand has no shard, in play or in
        // hand, to go on (R-EVO-01).
        CardKind::GearBasic(c) => {
            let name = Some(card(id).name);
            let wanting = x.v.hand.iter().filter(|&&h| evolves_from(h) == name);
            let shards = in_play
                .iter()
                .map(|p| p.top())
                .chain(x.v.hand.iter().copied())
                .filter(|&s| Some(card(s).name) == name);
            if wanting.count() > shards.count() {
                50 + c.hp as i32 / 10
            } else {
                5
            }
        }
        CardKind::Energy(EnergyCard::Basic(col)) => {
            let needed = in_play
                .iter()
                .any(|p| p.creature().attacks.iter().any(|a| a.cost.contains(col)));
            if needed {
                40
            } else {
                15
            }
        }
        CardKind::Energy(EnergyCard::DoubleColorless) => 25,
        CardKind::Energy(EnergyCard::AnyColour) => 30,
        CardKind::Energy(EnergyCard::Homing | EnergyCard::Mending) => 20,
        CardKind::Energy(EnergyCard::Anchored) => 15,
        CardKind::Energy(EnergyCard::AnyColourWeakStone) => 30,
        CardKind::Energy(EnergyCard::Drawing) => 25,
        CardKind::Energy(EnergyCard::StatusWard) => 20,
        CardKind::Gear(_) => 15,
    }
}

// ----- Energy and damage arithmetic -----

/// How many more energy units `units` needs to pay `cost` (R-ENERGY-04):
/// each typed symbol needs its own colour, the rest is paid by what is left.
fn missing(units: &Units, cost: &[Color]) -> u32 {
    let colorless = Color::Colorless as usize;
    let mut need = [0u32; 7];
    for &c in cost {
        need[c as usize] += 1;
    }
    let short: u32 = (0..colorless)
        .map(|i| need[i].saturating_sub(units[i] as u32))
        .sum();
    // Wild units (R-ENERGY-05) cover typed shortfall first.
    let wild = units[crate::card::WILD] as u32;
    let missing_typed = short.saturating_sub(wild);
    let used: u32 = (0..colorless)
        .map(|i| need[i].min(units[i] as u32))
        .sum::<u32>()
        + short.min(wild);
    missing_typed + need[colorless].saturating_sub(total(units) - used)
}

fn total(units: &Units) -> u32 {
    units.iter().map(|&u| u as u32).sum()
}

fn add_units(mut units: Units, energy: CardId) -> Units {
    for (u, add) in units.iter_mut().zip(energy_units(&[energy])) {
        *u += add;
    }
    units
}

/// The chance and extra damage of every heads outcome of an attack's
/// `AddPerHeads` effects. Each effect flips its own coins, as the duel does,
/// so the outcomes are the product of the effects' flips.
// ponytail: one entry per heads combination, so the list grows with the product
// of (coins + 1) over the effects. Fine for the card set (at most one per
// attack); merge equal damages if a card ever stacks several.
fn heads_split(effects: &[Effect]) -> Vec<(f32, i32)> {
    let mut split = vec![(1.0_f32, 0_i32)];
    for e in effects {
        if let Effect::AddPerHeads { coins, per } = *e {
            let n = coins as u32;
            split = split
                .iter()
                .flat_map(|&(c, d)| {
                    // Built term by term in `f64`: `2^n` and `n!` outgrow the
                    // integers long before `coins` does.
                    let mut p = 0.5_f64.powi(n as i32);
                    (0..=n).map(move |h| {
                        let chance = (f64::from(c) * p) as f32;
                        p *= f64::from(n - h) / f64::from(h + 1);
                        (chance, d + h as i32 * per as i32)
                    })
                })
                .collect();
        }
    }
    split
}

/// The average heads damage of an attack: every `AddPerHeads` effect's coins
/// times its damage per heads, summed, then halved once.
fn avg_heads(a: &Attack) -> u16 {
    let total = a.effects.iter().fold(0_u32, |sum, e| match *e {
        Effect::AddPerHeads { coins, per } => sum.saturating_add(u32::from(coins) * u32::from(per)),
        _ => sum,
    });
    (total / 2).min(u32::from(u16::MAX)) as u16
}

/// A creature's colour for weakness and resistance (R-DMG-03), roughly: a
/// Power-made colour counts, a Gear-as-Basic is colorless.
fn color(c: &InPlay) -> Color {
    if c.is_gear_basic() {
        return Color::Colorless;
    }
    c.color_override.unwrap_or(c.creature().color)
}

/// Whether colour `by` hits `c` for double; an Active's changed weakness wins
/// over the printed one (R-DMG-03).
fn weak_to(side: &Side, c: &InPlay, by: Color) -> bool {
    let active = side.active.is_some_and(|a| a.uid == c.uid);
    let changed = if active { side.effects.weakness } else { None };
    c.weak_to(changed.or(c.creature().weakness), by)
}

/// An attack's average damage on `def` from a creature of colour `col`, by
/// its printed weakness and resistance.
fn rough(col: Color, a: &Attack, def: &InPlay) -> u16 {
    let mut d = a.damage.saturating_add(avg_heads(a)) as i32;
    if d > 0 && !a.effects.contains(&Effect::IgnoreWeaknessResistance) {
        if def.weak_to(def.creature().weakness, col) {
            d *= 2;
        }
        if def.creature().resistance == Some(col) {
            d -= 30;
        }
    }
    d.clamp(0, i32::from(u16::MAX)) as u16
}

/// The most `att` could do to `def`, whose Power is `ward`, with an attack at
/// most `short` energy away.
fn best_rough(ward: Option<PowerKind>, att: &InPlay, def: &InPlay, short: u32) -> u16 {
    att.creature()
        .attacks
        .iter()
        .filter(|a| missing(&att.units(), a.cost) <= short)
        .map(|a| lands(ward, att.creature().stage, rough(color(att), a, def)))
        .max()
        .unwrap_or(0)
}

/// The name this card evolves from, for evolution cards.
fn evolves_from(id: CardId) -> Option<&'static str> {
    card(id).creature().and_then(|c| c.evolves_from)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::PromptKind;
    use crate::card::CardId;
    use crate::condition::{Poison, Special};
    use crate::effect::Choice;
    use crate::fixtures::*;
    use crate::game::Config;
    use crate::set;
    use crate::testkit::*;

    fn normal() -> Ai {
        Ai::new(7, Difficulty::Normal)
    }

    /// The AI's answer for whoever is being asked.
    fn pick(g: &Game) -> Action {
        normal().choose_action(g, g.prompt().expect("a prompt").player)
    }

    /// Let one AI answer every prompt until `stop` says so (or 50 actions);
    /// returns the actions it chose.
    fn run_until(g: &mut Game, stop: impl Fn(&Game) -> bool) -> Vec<Action> {
        let mut ai = normal();
        let mut chosen = Vec::new();
        while !stop(g) && chosen.len() < 50 {
            let p = g.prompt().expect("a prompt").player;
            let a = ai.choose_action(g, p);
            chosen.push(a);
            ok(g, a);
        }
        chosen
    }

    fn end_of_turn_0(g: &Game) -> bool {
        g.turn() > 0 || g.winner().is_some()
    }

    /// One whole game. `None` seats play uniformly at random. Every AI answer
    /// must be listed, and the game must end. Returns the winner.
    fn play(decks: [Vec<CardId>; 2], seed: u64, seats: [Option<Difficulty>; 2]) -> usize {
        let mut g = Game::new(decks, seed, Config::default()).unwrap();
        let mut ais = [0, 1].map(|i| seats[i].map(|d| Ai::new(seed * 2 + i as u64, d)));
        let mut random = Rng::new(seed ^ 0xbad5eed);
        let mut actions = 0;
        while g.winner().is_none() {
            actions += 1;
            assert!(actions < 50_000 && g.turn() < 500, "seed {seed}: no end");
            let p = g.prompt().unwrap().player;
            let legal = g.legal_actions();
            let a = match &mut ais[p] {
                Some(ai) => ai.choose_action(&g, p),
                None => legal[random.below(legal.len() as u32) as usize],
            };
            assert!(
                legal.contains(&a),
                "seed {seed}: AI chose unlisted {a:?} at {:?}",
                g.prompt()
            );
            g.apply(a).unwrap();
        }
        g.winner().unwrap()
    }

    fn decks_for(seed: u64) -> [Vec<CardId>; 2] {
        let decks = [deck(), power_deck(), attack_deck()];
        [
            decks[seed as usize % 3].clone(),
            decks[seed as usize / 3 % 3].clone(),
        ]
    }

    /// R-AI-01: 300 seeded AI-vs-AI games (both difficulties, every fixture
    /// deck) only ever answer with listed actions, and all of them end.
    #[test]
    fn ai_never_emits_illegal_action() {
        for seed in 0..300 {
            let easy = (seed % 4 == 0).then_some(Difficulty::Easy);
            let hard = (seed % 5 == 0).then_some(Difficulty::Hard);
            play(
                decks_for(seed),
                seed,
                [
                    Some(easy.unwrap_or_default()),
                    Some(hard.unwrap_or_default()),
                ],
            );
        }
    }

    /// R-AI-01: the same with every prebuilt deck of the real set and the
    /// starter, each against the next one, both ways round.
    #[test]
    fn ai_plays_prebuilt_decks_legally() {
        use crate::decks::{PREBUILT, STARTER};
        let decks: Vec<Vec<CardId>> = PREBUILT
            .iter()
            .chain([&&STARTER])
            .map(|d| d.cards())
            .collect();
        for seed in 0..56u64 {
            let a = seed as usize % decks.len();
            let mut pair = [decks[a].clone(), decks[(a + 1) % decks.len()].clone()];
            if seed / decks.len() as u64 % 2 == 1 {
                pair.swap(0, 1);
            }
            let other = if seed % 4 == 0 {
                Difficulty::Hard
            } else {
                Difficulty::Easy
            };
            play(pair, seed, [Some(Difficulty::Normal), Some(other)]);
        }
    }

    /// The Normal AI also beats a random player with the prebuilt decks.
    #[test]
    fn ai_beats_random_player_with_prebuilt_decks() {
        use crate::decks::{ember_rush, tide_mind};
        let decks = [ember_rush(), tide_mind()];
        let wins = (0..200u64)
            .filter(|&seed| {
                let ai = (seed % 2) as usize;
                let mut seats = [None, None];
                seats[ai] = Some(Difficulty::Normal);
                let pair = [
                    decks[seed as usize / 2 % 2].clone(),
                    decks[seed as usize / 4 % 2].clone(),
                ];
                play(pair, seed, seats) == ai
            })
            .count();
        eprintln!("Normal AI vs random, prebuilt decks: {wins}/200");
        assert!(wins >= 150, "only {wins}/200 wins");
    }

    /// The Normal AI beats a uniformly random player in at least 75% of 200
    /// seeded games, sitting in either seat.
    #[test]
    fn ai_beats_random_player() {
        let wins = (0..200u64)
            .filter(|&seed| {
                let ai = (seed % 2) as usize;
                let mut seats = [None, None];
                seats[ai] = Some(Difficulty::Normal);
                play(decks_for(seed / 2), seed, seats) == ai
            })
            .count();
        eprintln!("Normal AI vs random: {wins}/200");
        assert!(wins >= 150, "only {wins}/200 wins");
    }

    /// R-AI-14: the first real Basic in hand order becomes the Active, then
    /// every other Basic goes to the Bench, Gear-as-Basics last.
    #[test]
    fn ai_setup_first_basic_active() {
        let mut g = Game::new([deck(), deck()], 3, Config::default()).unwrap();
        assert_eq!(prompt_of(&g), (0, PromptKind::ChooseActive));
        set_hand(&mut g, 0, &[GRASS_E, STRAW_DECOY, EMBERKIT, MOSSLING]);
        let chosen = run_until(&mut g, |g| g.prompt().unwrap().player != 0);
        assert_eq!(
            chosen,
            [
                Action::PlayBasic(2),
                Action::PlayBasic(2),
                Action::PlayBasic(1),
                Action::Done
            ]
        );
        assert_eq!(g.players[0].active.as_ref().unwrap().top(), EMBERKIT);
    }

    /// R-AI-04, R-AI-02: bench a Basic first, then attach, then attack.
    #[test]
    fn ai_turn_benches_before_attach_before_attack() {
        let mut g = main_phase(2);
        set_hand(&mut g, 0, &[GRASS_E, EMBERKIT]);
        let chosen = run_until(&mut g, |g| g.turn() > 2 || g.winner().is_some());
        assert_eq!(
            chosen,
            [
                Action::PlayBasic(1),
                Action::AttachEnergy { hand: 0, slot: 0 },
                Action::Attack(0)
            ]
        );
    }

    /// R-AI-04: with four creatures in play, a fifth Basic stays in hand.
    #[test]
    fn ai_benches_basic_under_four_in_play() {
        let mut g = main_phase(0);
        set_hand(&mut g, 0, &[EMBERKIT]);
        g.players[0].bench = vec![creature(PEBBLET, &[]); 2];
        assert_eq!(pick(&g), Action::PlayBasic(0));
        g.players[0].bench.push(creature(PEBBLET, &[]));
        assert_ne!(pick(&g), Action::PlayBasic(0));
    }

    /// R-AI-05: a Confused Active evolves (which also cures it).
    #[test]
    fn ai_evolves_statused_active() {
        let mut g = main_phase(2);
        g.players[0].condition.special = Some(Special::Confused);
        set_hand(&mut g, 0, &[MOSSBACK]);
        assert_eq!(pick(&g), Action::Evolve { hand: 0, slot: 0 });
    }

    /// A seal shard is wanted for the Awaken 1 in hand that goes on it.
    #[test]
    fn ai_fetches_the_shard_its_awakening_needs() {
        let id = |name| crate::card::card_id(name).unwrap();
        let mut g = main_phase(2);
        set_hand(&mut g, 0, &[id("Lodecrawl")]);
        let options = [
            Choice::Card(id("Ridged Shard")),
            Choice::Card(id("Glowing Shard")),
            Choice::Card(set::TRAIL_COMPASS),
        ];
        let x = Ctx {
            game: &g,
            v: g.view(0),
            me: 0,
            legal: (0..options.len()).map(Action::Choose).collect(),
            style: Style::Balanced,
        };
        let picked = normal().choose(&x, Effect::Recover(Find::Gear), &options);
        assert_eq!(picked, Action::Choose(0));
        // One already in hand: another is spare.
        set_hand(&mut g, 0, &[id("Lodecrawl"), id("Ridged Shard")]);
        let x = Ctx {
            game: &g,
            v: g.view(0),
            me: 0,
            legal: Vec::new(),
            style: Style::Balanced,
        };
        assert_eq!(card_score(&x, id("Ridged Shard")), 5);
    }

    /// A branching line: with two awakenings in hand, the AI takes the one its
    /// attached energy can already pay for, whichever order they sit in hand.
    #[test]
    fn ai_picks_the_awakening_its_energy_pays_for() {
        for hand in [[CROSS_FIRE, CROSS_WATER], [CROSS_WATER, CROSS_FIRE]] {
            let mut g = main_phase(2);
            g.players[0].active = Some(creature(CROSSLING, &[WATER_E]));
            set_hand(&mut g, 0, &hand);
            let want = hand.iter().position(|&c| c == CROSS_WATER).unwrap();
            assert_eq!(
                pick(&g),
                Action::Evolve {
                    hand: want,
                    slot: 0
                }
            );
        }
    }

    /// 50 seeded AI-vs-AI games with a deck of every Crossroads primitive
    /// (branching line, Bench-counting attack, Trade, Pick Up, Comeback,
    /// Bench from deck, the four special energies) end with only listed actions.
    #[test]
    fn ai_plays_every_crossroads_primitive_legally() {
        for seed in 0..50 {
            play(
                [crossroads_deck(), crossroads_deck()],
                seed,
                [Some(Difficulty::Normal), Some(Difficulty::Hard)],
            );
        }
    }

    /// R-AI-05: the Active isn't evolved into a creature a threshold wall
    /// (Root Slam's 30) or an anti-evolution ward shuts out, and is once the
    /// Power is hushed.
    #[test]
    fn ai_does_not_evolve_into_a_wall_or_a_ward() {
        for wall in [BULWARK, MIRAGE] {
            let mut g = main_phase_with(3, [MOSSLING, wall]);
            set_hand(&mut g, 0, &[MOSSBACK]);
            let evolve = Action::Evolve { hand: 0, slot: 0 };
            assert_ne!(pick(&g), evolve, "{}", card(wall).name);
            g.players[1].effects.placed = Some(Placed::PowersOff);
            assert_eq!(pick(&g), evolve, "a hushed {}", card(wall).name);
        }
    }

    /// R-AI-07: an evolved Active facing a ward makes way for a Basic.
    #[test]
    fn ai_sends_a_basic_against_a_ward() {
        let mut g = main_phase_with(3, [MOSSBACK, MIRAGE]);
        set_hand(&mut g, 0, &[]);
        g.players[0].active = Some(creature(MOSSBACK, &[GRASS_E, GRASS_E, GRASS_E]));
        g.players[0].bench.push(creature(EMBERKIT, &[FIRE_E]));
        assert_eq!(pick(&g), Action::Retreat);
    }

    /// R-POWER-03: a blocked wall is no wall.
    #[test]
    fn ai_evolves_past_a_blocked_wall() {
        let mut g = main_phase_with(3, [MOSSLING, BULWARK]);
        set_hand(&mut g, 0, &[MOSSBACK]);
        g.players[1].bench.push(creature(HUSHMOTH, &[]));
        assert_eq!(pick(&g), Action::Evolve { hand: 0, slot: 0 });
    }

    /// R-AI-09: the escape brings in the creature that gets through, not a
    /// bigger one the ward shuts out too.
    #[test]
    fn ai_promotes_past_a_shut_out_heavyweight() {
        let mut g = main_phase_with(3, [MOSSBACK, MIRAGE]);
        g.players[0]
            .bench
            .push(creature(MOSSGIANT, &[GRASS_E, GRASS_E, GRASS_E]));
        g.players[0].bench.push(creature(EMBERKIT, &[]));
        let x = Ctx {
            game: &g,
            v: g.view(0),
            me: 0,
            legal: vec![Action::Promote(1), Action::Promote(2)],
            style: Style::Balanced,
        };
        assert_eq!(promote(&x), Some(Action::Promote(2)));
    }

    /// A coin flip that stays under the wall on tails gets through it, and so
    /// does damage that is all computed.
    #[test]
    fn a_wall_does_not_shut_out_a_coin_or_computed_damage() {
        const FLIP: &[Effect] = &[Effect::AddPerHeads { coins: 1, per: 20 }];
        const COPY: &[Effect] = &[Effect::CopyAttack];
        let g = main_phase_with(3, [MOSSLING, BULWARK]);
        let def = g.view(0).sides[1].active.unwrap();
        let mossling = card(MOSSLING).creature().unwrap();
        let wall = Some(PowerKind::PreventAtLeast(30));
        let atk = |damage, effects| Attack {
            name: "Test",
            text: "",
            cost: &[],
            damage,
            effects,
        };
        assert!(gets_through(wall, mossling, &atk(20, FLIP), def));
        assert!(gets_through(wall, mossling, &atk(0, COPY), def));
        assert!(!gets_through(wall, mossling, &atk(30, &[]), def));
    }

    /// R-AI-06: against a wall the energy pays for an attack that gets through.
    #[test]
    fn ai_does_not_feed_an_attack_the_wall_stops() {
        let score = |wall| {
            let mut g = main_phase_with(3, [MOSSLING, wall]);
            g.players[0].active = Some(creature(MOSSLING, &[GRASS_E]));
            let x = Ctx {
                game: &g,
                v: g.view(0),
                me: 0,
                legal: Vec::new(),
                style: Style::Balanced,
            };
            attach_score(&x, GRASS_E, 0)
        };
        assert!(score(BULWARK) < score(PEBBLET));
    }

    /// A snipe the wall would stop goes to another target.
    #[test]
    fn ai_snipes_around_a_wall() {
        let mut g = main_phase_with(3, [MOSSLING, BULWARK]);
        g.players[1].bench.push(creature(EMBERKIT, &[]));
        let x = Ctx {
            game: &g,
            v: g.view(0),
            me: 0,
            legal: Vec::new(),
            style: Style::Balanced,
        };
        let snipe = |slot| choice_score(&x, Effect::Snipe(30), Choice::Slot { player: 1, slot });
        assert!(snipe(1) > snipe(0));
    }

    /// R-EFFECT-07: damage moves onto their Active, never off it.
    #[test]
    fn ai_moves_damage_only_onto_the_active() {
        let mut g = main_phase(3);
        set_hand(&mut g, 0, &[SHIFT_SALVE]);
        g.players[1].bench.push(creature(EMBERKIT, &[]));
        g.players[1].active.as_mut().unwrap().hp -= 20;
        assert_ne!(pick(&g), Action::PlayGear(0), "it would heal their Active");
        g.players[1].bench[0].hp -= 20;
        assert_eq!(pick(&g), Action::PlayGear(0));
    }

    /// R-EFFECT-08: energy moves from the Bench when it pays for an attack.
    #[test]
    fn ai_moves_energy_to_pay_for_an_attack() {
        let mut g = main_phase(3);
        set_hand(&mut g, 0, &[]);
        g.players[0].active = Some(creature(PORTERLING, &[]));
        g.players[0].bench.push(creature(MOSSLING, &[]));
        assert!(!matches!(pick(&g), Action::UsePower(_)), "nothing to move");
        g.players[0].bench[0] = creature(MOSSLING, &[GRASS_E]);
        assert_eq!(pick(&g), Action::UsePower(0));
    }

    /// R-EFFECT-09: with their hand shown and no energy in it, the attack one
    /// energy short is no threat.
    #[test]
    fn ai_reads_a_revealed_hand() {
        let mut g = main_phase(3);
        g.players[1].active = Some(creature(PEBBLET, &[FIGHTING_E]));
        set_hand(&mut g, 1, &[]);
        let worst = |g: &Game| {
            threat(&Ctx {
                game: g,
                v: g.view(0),
                me: 0,
                legal: Vec::new(),
                style: Style::Balanced,
            })
        };
        let hidden = worst(&g);
        g.players[1].hand_revealed = true;
        assert!(worst(&g) < hidden, "{} vs {hidden}", worst(&g));
        set_hand(&mut g, 1, &[FIGHTING_E]);
        assert_eq!(worst(&g), hidden);
    }

    /// R-AI-06: the energy goes to the Active when it enables a knock-out,
    /// and never to a creature that can't use it.
    #[test]
    fn ai_attaches_to_active_for_ko() {
        let mut g = main_phase(0);
        g.players[0].active = Some(creature(MOSSLING, &[GRASS_E, GRASS_E]));
        g.players[0].bench = vec![creature(MOSSBACK, &[GRASS_E, GRASS_E])];
        set_hand(&mut g, 0, &[GRASS_E]);
        assert_eq!(pick(&g), Action::AttachEnergy { hand: 0, slot: 0 });

        g.players[0].active = Some(creature(EMBERKIT, &[]));
        assert_eq!(pick(&g), Action::AttachEnergy { hand: 0, slot: 1 });
    }

    /// R-AI-06, R-ENERGY-09: facing a Stone attacker, a plain energy goes on
    /// before one that would make the Active weak to Stone.
    #[test]
    fn ai_avoids_stone_weak_energy_against_a_stone_attacker() {
        let mut g = main_phase(2);
        g.players[1].active = Some(creature(PEBBLET, &[]));
        set_hand(&mut g, 0, &[DEEP_E, GRASS_E]);
        assert_eq!(pick(&g), Action::AttachEnergy { hand: 1, slot: 0 });

        // A Benched Stone attacker one energy short counts too.
        g.players[1].active = Some(creature(MOSSLING, &[]));
        g.players[1].bench = vec![creature(PEBBLET, &[FIGHTING_E])];
        assert_eq!(pick(&g), Action::AttachEnergy { hand: 1, slot: 0 });
    }

    /// R-ENERGY-09: the drawback adds nothing to a creature already weak to
    /// Stone, and never hands them a knock-out it can avoid.
    #[test]
    fn ai_weighs_the_stone_drawback_by_what_it_adds() {
        let mut g = main_phase(2);
        g.players[1].active = Some(creature(PEBBLET, &[]));
        set_hand(&mut g, 0, &[DEEP_E, GRASS_E]);
        let scores = |g: &Game, slot| {
            let x = Ctx {
                game: g,
                v: g.view(0),
                me: 0,
                legal: g.legal_actions(),
                style: Style::default(),
            };
            (
                attach_score(&x, DEEP_E, slot),
                attach_score(&x, GRASS_E, slot),
            )
        };
        g.players[0].active = Some(creature(MOSSLING, &[DEEP_E]));
        let (deep, plain) = scores(&g, 0);
        assert!(deep.is_some());
        assert_eq!(deep, plain);

        // An HP total one Stone hit leaves standing and a doubled one does not.
        g.players[0].active = Some(creature(MOSSLING, &[]));
        // Pebble Toss does 20: 40 HP is safe from one, not from a doubled one.
        g.players[0].active.as_mut().unwrap().hp = 40;
        g.players[0].bench = vec![creature(MOSSLING, &[])];
        let (active, _) = scores(&g, 0);
        let (bench, _) = scores(&g, 1);
        assert!(active.is_some() && active < bench, "{active:?} {bench:?}");
    }

    /// With no Stone attacker in reach, both energies score the same.
    #[test]
    fn ai_ignores_the_stone_drawback_without_a_stone_attacker() {
        let mut g = main_phase(2);
        g.players[1].active = Some(creature(MOSSLING, &[]));
        g.players[1].bench = vec![creature(PEBBLET, &[])];
        set_hand(&mut g, 0, &[DEEP_E, GRASS_E]);
        let x = Ctx {
            game: &g,
            v: g.view(0),
            me: 0,
            legal: g.legal_actions(),
            style: Style::default(),
        };
        assert_eq!(attach_score(&x, DEEP_E, 0), attach_score(&x, GRASS_E, 0));
    }

    /// R-AI-10: a sure knock-out beats a coin attack with a similar average.
    #[test]
    fn ai_picks_attack_that_kos() {
        let mut g = main_phase(2);
        g.players[0].active = Some(creature(TIDEPUP, &[WATER_E, WATER_E]));
        g.players[1].active.as_mut().unwrap().hp = 20;
        assert_eq!(pick(&g), Action::Attack(1));
    }

    /// R-AI-03 (Sixfold): Easy picks any useful attack, not the best one,
    /// and still never one that can do nothing.
    #[test]
    fn ai_easy_attacks_at_random() {
        let mut g = main_phase(2);
        g.players[0].active = Some(creature(TIDEPUP, &[WATER_E, WATER_E]));
        g.players[1].active.as_mut().unwrap().hp = 20;
        let picks: Vec<Action> = (0..40)
            .map(|s| Ai::new(s, Difficulty::Easy).choose_action(&g, 0))
            .collect();
        assert!(picks.contains(&Action::Attack(0)) && picks.contains(&Action::Attack(1)));
        let mut g = main_phase(2);
        g.players[0].active = Some(creature(SPARKLET, &[LIGHTNING_E]));
        g.players[1].active = Some(creature(WARDEN, &[]));
        assert!((0..40).all(|s| Ai::new(s, Difficulty::Easy).choose_action(&g, 0) == Action::Done));
    }

    /// R-AI-10: an attack that can do nothing is not used; the turn ends.
    #[test]
    fn ai_ends_turn_with_useless_attack() {
        let mut g = main_phase(2);
        g.players[0].active = Some(creature(SPARKLET, &[LIGHTNING_E]));
        g.players[1].active = Some(creature(WARDEN, &[]));
        assert!(g.legal_actions().contains(&Action::Attack(1)));
        assert_eq!(pick(&g), Action::Done);
    }

    /// Knock out player 1's Active and answer player 0's prize prompt, so
    /// player 1 must choose a replacement.
    fn replacement_for_player_1(g: &mut Game) {
        attack_with(g, 200, &[]);
        ok(g, Action::TakePrize(0));
        assert_eq!(prompt_of(g), (1, PromptKind::ChooseReplacement));
    }

    /// R-AI-09: the replacement is a creature that can knock out the defender.
    #[test]
    fn ai_promotes_creature_that_can_ko() {
        let mut g = main_phase(0);
        g.players[0].active.as_mut().unwrap().hp = 20;
        g.players[1].bench = vec![creature(EMBERKIT, &[FIRE_E]), creature(PEBBLET, &[])];
        replacement_for_player_1(&mut g);
        assert_eq!(pick(&g), Action::Promote(1));
    }

    /// R-AI-09: a healthy creature is promoted over a badly damaged copy.
    #[test]
    fn ai_replacement_picks_healthy_creature() {
        let mut g = main_phase(0);
        let mut hurt = creature(PEBBLET, &[]);
        hurt.hp = 10;
        g.players[1].bench = vec![creature(PEBBLET, &[]), hurt];
        replacement_for_player_1(&mut g);
        assert_eq!(pick(&g), Action::Promote(1));
    }

    /// Player 0: an Active with 20 HP left (its energy can't pay its attacks)
    /// that Pebblet can knock out, and a healthy Pebblet on the Bench.
    fn threatened_active(cost_three: bool) -> Game {
        let mut g = main_phase(0);
        let (id, energy) = if cost_three {
            (MOSSGIANT, &[FIRE_E; 3][..])
        } else {
            (MOSSLING, &[FIRE_E][..])
        };
        let mut active = creature(id, energy);
        active.hp = 20;
        g.players[0].active = Some(active);
        g.players[0].bench = vec![creature(PEBBLET, &[FIGHTING_E, GRASS_E])];
        g.players[1].active = Some(creature(PEBBLET, &[FIGHTING_E, GRASS_E]));
        g
    }

    /// The pick of a Normal AI of this style for player 0.
    fn pick_styled(g: &Game, style: Style) -> Action {
        normal().with_style(style).choose_action(g, 0)
    }

    /// Aggressive: a Poisoned Active that isn't about to be knocked out
    /// stays in and fights; Balanced retreats it.
    #[test]
    fn aggressive_retreats_only_from_a_knock_out() {
        use crate::set::{BOULDERGUT, FIGHTING_ENERGY, PSYCHIC_ENERGY, PUDDOCK, WISPUN};
        let mut g = main_phase(0);
        g.players[0].active = Some(creature(WISPUN, &[PSYCHIC_ENERGY, PSYCHIC_ENERGY]));
        g.players[0].condition.poison = Poison::Poisoned;
        g.players[0].bench = vec![creature(BOULDERGUT, &[FIGHTING_ENERGY, FIGHTING_ENERGY])];
        g.players[1].active = Some(creature(PUDDOCK, &[]));
        assert_eq!(pick_styled(&g, Style::Balanced), Action::Retreat);
        assert_ne!(pick_styled(&g, Style::Aggressive), Action::Retreat);
    }

    /// Stall: heals a 10-damage scratch that Balanced leaves alone.
    #[test]
    fn stall_heals_early() {
        use crate::set::{GRASS_ENERGY, MOSS_POULTICE, SPRIGGET};
        let mut g = main_phase(0);
        let mut a = creature(SPRIGGET, &[GRASS_ENERGY]);
        a.hp -= 10;
        g.players[0].active = Some(a);
        set_hand(&mut g, 0, &[MOSS_POULTICE]);
        assert_ne!(pick_styled(&g, Style::Balanced), Action::PlayGear(0));
        assert_eq!(pick_styled(&g, Style::Stall), Action::PlayGear(0));
    }

    /// Bench sniper: a 10-damage snipe that brings a hurt Benched creature
    /// halfway to a knock-out beats 20 on the Active; Balanced takes the 20.
    #[test]
    fn bench_sniper_goes_for_the_weakest() {
        use crate::set::{LIGHTNING_ENERGY, OHMLET, RILLET, SPRIGGET};
        let mut g = main_phase(2);
        g.players[0].active = Some(creature(OHMLET, &[LIGHTNING_ENERGY, LIGHTNING_ENERGY]));
        g.players[1].active = Some(creature(SPRIGGET, &[]));
        let mut hurt = creature(RILLET, &[]);
        hurt.hp = 20;
        g.players[1].bench = vec![hurt];
        assert_eq!(pick_styled(&g, Style::Balanced), Action::Attack(1));
        assert_eq!(pick_styled(&g, Style::BenchSniper), Action::Attack(0));
    }

    /// Bench sniper: the forced switch drags up the lowest HP; Balanced the
    /// one weak to the attacker.
    #[test]
    fn bench_sniper_switches_in_the_lowest_hp() {
        use crate::set::{GRASS_ENERGY, KNOLLOP, PUDDOCK, SPRIGGET};
        let mut g = main_phase(0);
        g.players[0].active = Some(creature(SPRIGGET, &[GRASS_ENERGY]));
        let mut low = creature(PUDDOCK, &[]);
        low.hp = 30;
        g.players[1].bench = vec![creature(KNOLLOP, &[]), low];
        let switch = Effect::SwitchDefender {
            chooser_is_attacker: true,
        };
        let pick = |style| {
            let x = Ctx {
                game: &g,
                v: g.view(0),
                me: 0,
                legal: vec![],
                style,
            };
            (1..=2)
                .max_by_key(|&slot| choice_score(&x, switch, Choice::Slot { player: 1, slot }))
                .unwrap()
        };
        assert_eq!(pick(Style::Balanced), 1, "Knollop is weak to Grass");
        assert_eq!(pick(Style::BenchSniper), 2, "Puddock has 30 HP left");
    }

    /// A road call (Road Call, Muster) fills an empty Bench early instead of a
    /// weak hit, and is worth nothing with 4 in play or no Basic left.
    #[test]
    fn ai_values_a_road_call() {
        use crate::set::HAILPUP;
        let mut g = main_phase(2);
        g.players[0].active = Some(creature(HAILPUP, &[GRASS_E; 2]));
        g.players[0].bench = vec![];
        g.players[0].deck = vec![HAILPUP; 3];
        set_hand(&mut g, 0, &[]);
        assert_eq!(pick(&g), Action::Attack(0), "Road Call over Nip");

        let call = Effect::BenchFromDeck(Find::Basic);
        let value = |g: &Game| {
            let x = Ctx {
                game: g,
                v: g.view(0),
                me: 0,
                legal: vec![],
                style: Style::Balanced,
            };
            let (me, def) = (x.mine().active.unwrap(), x.theirs().active.unwrap());
            effect_value(&x, me, def, &call)
        };
        let early = value(&g);
        g.turn = 8;
        assert!(value(&g) < early, "higher early");
        g.players[0].bench = vec![creature(HAILPUP, &[]); 3];
        assert_eq!(value(&g), 0.0, "4 in play");
        g.players[0].bench = vec![];
        // A prized Basic counts like one in the deck: the split is hidden.
        g.players[0].deck = vec![GRASS_E; 3];
        g.players[0].prizes = vec![Some(HAILPUP)];
        assert_eq!(value(&g), 20.0, "one unseen Basic, empty Bench");
        g.turn = 2;
        assert_eq!(pick(&g), Action::Attack(0), "even the last Basic beats Nip");
        g.players[0].prizes.clear();
        assert_eq!(value(&g), 0.0, "no Basic left");
    }

    /// The AI keeps its own shield scale, separate from the deck budget's
    /// (docs/BALANCE.md). Pinned so a change to either scale is deliberate.
    #[test]
    fn ai_keeps_its_own_shield_scale() {
        let g = threatened_active(false);
        let x = Ctx {
            game: &g,
            v: g.view(0),
            me: 0,
            legal: vec![],
            style: Style::Balanced,
        };
        let (me, def) = (x.mine().active.unwrap(), x.theirs().active.unwrap());
        let protect = |shield| Effect::Protect {
            shield,
            coin: false,
        };
        assert_eq!(effect_value(&x, me, def, &protect(Shield::Halve)), 25.0);
        assert_eq!(effect_value(&x, me, def, &protect(Shield::CounterKo)), 20.0);
    }

    /// R-AI-07: a poisoned Active the defender can knock out retreats, once,
    /// to the better Benched creature.
    #[test]
    fn ai_retreats_threatened_poisoned_active() {
        let mut g = threatened_active(false);
        g.players[0].condition.poison = Poison::Poisoned;
        let chosen = run_until(&mut g, end_of_turn_0);
        assert_eq!(
            chosen[..3],
            [
                Action::Retreat,
                Action::DiscardEnergy(0),
                Action::Promote(1)
            ]
        );
        assert!(!chosen[3..].contains(&Action::Retreat));
    }

    /// R-STATUS-04: a Paralyzed Active can't retreat, so the AI never tries.
    #[test]
    fn ai_does_not_retreat_paralyzed_active() {
        let mut g = threatened_active(false);
        g.players[0].condition.special = Some(Special::Paralyzed);
        let chosen = run_until(&mut g, end_of_turn_0);
        assert_eq!(chosen, [Action::Done]);
    }

    /// R-AI-08: with a retreat cost of 3, a self-switch Gear is used instead.
    #[test]
    fn ai_uses_switch_gear_for_cost_three() {
        let mut g = threatened_active(true);
        g.players[0].condition.poison = Poison::Poisoned;
        set_hand(&mut g, 0, &[SWAP_ROPE]);
        assert_eq!(g.retreat_cost(0), 3);
        assert_eq!(pick(&g), Action::PlayGear(0));
    }

    /// R-AI-11: the +10 Gear is played only when it makes the knock-out.
    #[test]
    fn ai_plays_plus10_only_for_ko() {
        let mut g = main_phase(2);
        g.players[0].active = Some(creature(MOSSLING, &[GRASS_E]));
        set_hand(&mut g, 0, &[WHETSTONE]);
        for (hp, plays) in [(30, true), (60, false), (20, false)] {
            g.players[1].active.as_mut().unwrap().hp = hp;
            let expected = if plays {
                Action::PlayGear(0)
            } else {
                Action::Attack(0)
            };
            assert_eq!(pick(&g), expected, "defender at {hp} HP");
        }
    }

    /// R-ENERGY-05: the estimate takes the attacker's any-colour energy's -10
    /// off every heads outcome, as the duel does. Tidepup's Splash is all heads.
    fn estimate(g: &Game) -> Vec<u16> {
        let x = Ctx {
            game: g,
            v: g.view(0),
            me: 0,
            legal: g.legal_actions(),
            style: Style::default(),
        };
        outcomes(&x, 0, 0).iter().map(|&(_, d)| d).collect()
    }

    #[test]
    fn estimate_applies_any_colour_dull() {
        let mut g = main_phase(2);
        g.players[0].active = Some(creature(TIDEPUP, &[ANY_E]));
        assert_eq!(
            estimate(&g),
            vec![0, 10, 30],
            "0, 1 or 2 heads of 20 each, less 10"
        );
    }

    /// R-ENERGY-09, R-ENERGY-10: the AI reads both off the defender.
    #[test]
    fn ai_reads_deepglass_weakness_and_ward_immunity() {
        let stone = creature(PEBBLET, &[FIGHTING_E, FIGHTING_E]);
        let rough = |held: &[CardId]| best_rough(None, &stone, &creature(MOSSLING, held), 0);
        assert_eq!(rough(&[DEEP_E]), 2 * rough(&[]));

        let immune = |held: &[CardId]| {
            let mut g = main_phase(2);
            g.players[1].active = Some(creature(MOSSLING, held));
            status_immune(&Ctx {
                game: &g,
                v: g.view(0),
                me: 0,
                legal: g.legal_actions(),
                style: Style::default(),
            })
        };
        assert!(immune(&[WARD_E]));
        assert!(!immune(&[]));
    }

    /// The estimate follows the duel for a Doubled attacker: each heads counts double.
    #[test]
    fn estimate_doubles_heads_when_doubled() {
        let mut g = main_phase(2);
        g.players[0].active = Some(creature(TIDEPUP, &[WATER_E]));
        g.players[0].effects.doubled = true;
        assert_eq!(estimate(&g), vec![0, 40, 80]);
    }

    /// A PreventAll shield negates a 0-damage heads attack too, as the duel does.
    #[test]
    fn estimate_is_zero_under_prevent_all() {
        let mut g = main_phase(2);
        g.players[0].active = Some(creature(TIDEPUP, &[WATER_E]));
        g.players[1].effects.shield = Some(Shield::PreventAll);
        assert_eq!(estimate(&g), vec![0, 0, 0]);
    }

    /// Two `AddPerHeads` effects flip their coins separately, as the duel does
    /// (resolve.rs): the split's damage reaches 10 + 20 at most, and its
    /// expected extra damage is the sum of both, 5 + 10.
    #[test]
    fn heads_split_sums_every_add_per_heads() {
        use Effect::AddPerHeads;
        const TWO: &[Effect] = &[
            AddPerHeads { coins: 1, per: 10 },
            AddPerHeads { coins: 1, per: 20 },
        ];
        let split = heads_split(TWO);
        assert_eq!(split.iter().map(|&(_, d)| d).max(), Some(30));
        let total: f32 = split.iter().map(|&(c, _)| c).sum();
        assert!((total - 1.0).abs() < 1e-6, "chances sum to 1, got {total}");
        let expected: f32 = split.iter().map(|&(c, d)| c * d as f32).sum();
        assert_eq!(expected, 15.0);
        let atk = Attack {
            name: "",
            text: "",
            cost: &[],
            damage: 0,
            effects: TWO,
        };
        assert_eq!(avg_heads(&atk), 15, "the attack-level average sums both");
    }

    /// Any coin count and damage per heads: no overflow, chances still sum to 1.
    #[test]
    fn heads_estimate_does_not_overflow() {
        use Effect::AddPerHeads;
        let split = heads_split(&[AddPerHeads { coins: 40, per: 10 }]);
        assert_eq!(split.len(), 41);
        let total: f32 = split.iter().map(|&(c, _)| c).sum();
        assert!((total - 1.0).abs() < 1e-5, "chances sum to 1, got {total}");
        let expected: f32 = split.iter().map(|&(c, d)| c * d as f32).sum();
        assert!((expected - 200.0).abs() < 0.01, "got {expected}");

        const HUGE: &[Effect] = &[
            AddPerHeads {
                coins: 255,
                per: u16::MAX,
            },
            AddPerHeads {
                coins: 1,
                per: u16::MAX,
            },
        ];
        assert_eq!(heads_split(&HUGE[..1]).len(), 256);
        let atk = Attack {
            name: "",
            text: "",
            cost: &[],
            damage: u16::MAX,
            effects: HUGE,
        };
        assert_eq!(avg_heads(&atk), u16::MAX);
        let def = creature(MOSSLING, &[]);
        let weak_to = def.creature().weakness.expect("a weakness");
        assert_eq!(rough(weak_to, &atk, &def), u16::MAX);
    }

    /// The estimate's expected damage: each (chance, damage) weighed.
    fn expected(g: &Game) -> f32 {
        let x = Ctx {
            game: g,
            v: g.view(0),
            me: 0,
            legal: g.legal_actions(),
            style: Style::default(),
        };
        outcomes(&x, 0, 0).iter().map(|&(c, d)| c * d as f32).sum()
    }

    /// R-DMG-13: a defender with coin-flip prevention negates half of each
    /// damaging outcome, so the expected damage halves; without it, it does not.
    #[test]
    fn estimate_halves_under_coin_prevention() {
        let mut g = main_phase(2);
        g.players[0].active = Some(creature(TIDEPUP, &[WATER_E]));
        assert_eq!(expected(&g), 20.0, "no coin prevention");
        g.players[1].active = Some(creature(LUCKSHELL, &[]));
        assert_eq!(expected(&g), 10.0, "Luckshell flips half the time");
    }

    /// The estimate's consumers follow it: the attack score and the knock-out
    /// chance both halve under coin prevention. A Doubled Splash of 80 KOs a
    /// 50 HP defender on two heads (chance 1/4).
    #[test]
    fn consumers_see_the_coin_flip() {
        let scores = |g: &Game| {
            let x = Ctx {
                game: g,
                v: g.view(0),
                me: 0,
                legal: g.legal_actions(),
                style: Style::default(),
            };
            (attack_score(&x, 0), ko_chance(&x, 1.0))
        };
        let mut g = main_phase(2);
        g.players[0].active = Some(creature(TIDEPUP, &[WATER_E]));
        g.players[0].effects.doubled = true;
        g.players[1].active = Some(creature(TIDEPUP, &[]));
        g.players[1].active.as_mut().unwrap().hp = 50;
        let (score, ko) = scores(&g);
        assert_eq!(ko, 0.25, "two heads KO: no coin prevention");
        g.players[1].active = Some(creature(LUCKSHELL, &[]));
        g.players[1].active.as_mut().unwrap().hp = 50;
        let (flip_score, flip_ko) = scores(&g);
        assert_eq!(flip_ko, 0.125, "Luckshell flips the KO half the time");
        assert_eq!(flip_score, score / 2.0, "the score halves with the flip");
    }

    /// R-DMG-13: a flip also drops a queued condition, so Lull's Asleep (worth
    /// 25) counts half against a coin-flip defender and in full otherwise.
    #[test]
    fn effect_score_halves_under_coin_prevention() {
        use crate::set::{FLARROW, PSYCHIC_ENERGY, WISPUN};
        let score = |att, def, i| {
            let mut g = main_phase(2);
            g.players[0].active = Some(creature(att, &[PSYCHIC_ENERGY]));
            g.players[1].active = Some(creature(def, &[]));
            let x = Ctx {
                game: &g,
                v: g.view(0),
                me: 0,
                legal: g.legal_actions(),
                style: Style::default(),
            };
            attack_score(&x, i)
        };
        assert_eq!(score(WISPUN, TIDEPUP, 0), 25.0, "no coin prevention");
        assert_eq!(
            score(WISPUN, LUCKSHELL, 0),
            12.5,
            "Luckshell flips the condition half the time"
        );
        // A placed effect (Heat Haze's Accuracy) is dropped on a heads too.
        let placed = score(FLARROW, TIDEPUP, 0);
        assert!(placed > 0.0, "Heat Haze is worth something to the AI");
        assert_eq!(
            score(FLARROW, LUCKSHELL, 0),
            placed / 2.0,
            "Luckshell flips the placed effect"
        );
        // Hush Chant disables an attack, which the heads also drops (damage halves too).
        let disable = score(WISPUN, TIDEPUP, 1);
        assert!(disable > 0.0, "Hush Chant is worth something to the AI");
        assert_eq!(
            score(WISPUN, LUCKSHELL, 1),
            disable / 2.0,
            "Luckshell flips the disable half the time"
        );
    }

    /// R-DMG-13: a heads also negates the After-phase effects aimed at the defender
    /// (Silt Swipe's discard), and the flip fires on the attack's damage, so the
    /// damage and the discard both count half against a coin-flip defender.
    #[test]
    fn after_phase_effect_score_halves_under_coin_prevention() {
        use crate::set::{PSYCHIC_ENERGY, RILLET};
        let score = |def, i| {
            let mut g = main_phase(2);
            g.players[0].active = Some(creature(RILLET, &[WATER_E, WATER_E]));
            g.players[1].active = Some(creature(def, &[PSYCHIC_ENERGY]));
            let x = Ctx {
                game: &g,
                v: g.view(0),
                me: 0,
                legal: g.legal_actions(),
                style: Style::default(),
            };
            attack_score(&x, i)
        };
        // Silt Swipe (attack 0 of Rillet's second attack, index 1) deals damage and discards.
        let plain = score(TIDEPUP, 1);
        assert!(
            plain > 20.0,
            "damage and the discard are both worth something"
        );
        // Heads drops the damage (half) and the discard (half): the flip's trigger holds.
        assert_eq!(
            score(LUCKSHELL, 1),
            (plain - 20.0) / 2.0 + 10.0,
            "Luckshell's coin drops the discard half the time, like the damage"
        );
    }

    /// #567: the hush Gear waits for a Power it can stop.
    #[test]
    fn ai_holds_muffling_moss_without_a_power_to_hush() {
        let mut g = main_phase(0);
        set_hand(&mut g, 0, &[set::MUFFLING_MOSS]);
        g.players[1].active = Some(creature(MENDLEAF, &[]));
        assert_eq!(pick(&g), Action::PlayGear(0));
        g.players[1].effects.placed = Some(Placed::PowersOff);
        assert_ne!(pick(&g), Action::PlayGear(0), "already hushed");
        g.players[1].effects.placed = None;
        g.players[1].condition.special = Some(Special::Paralyzed);
        assert_ne!(pick(&g), Action::PlayGear(0), "its Power is already off");
        g.players[1].condition.special = None;
        g.players[1].active = Some(creature(PEBBLET, &[]));
        assert_ne!(pick(&g), Action::PlayGear(0), "no Power");
    }

    /// #567: a shield Gear would only replace the shield already in place.
    #[test]
    fn ai_holds_a_shield_gear_behind_a_shield() {
        for gear in [set::PIT_PROP, set::SEALSTONE_SLAB] {
            let mut g = main_phase(0);
            set_hand(&mut g, 0, &[gear]);
            assert_eq!(pick(&g), Action::PlayGear(0));
            g.players[0].effects.gear_shield = Some(Shield::Reduce(30));
            assert_ne!(pick(&g), Action::PlayGear(0));
        }
    }

    /// #567: Salvage Winch's cost is the last-attached energy: paid only with
    /// one the Active's attacks can spare.
    #[test]
    fn ai_keeps_the_energy_its_active_needs_from_salvage_winch() {
        let mut g = main_phase(0);
        set_hand(&mut g, 0, &[set::SALVAGE_WINCH]);
        g.players[0].discard = vec![GRASS_E, GRASS_E];
        g.players[0].active = Some(creature(MOSSLING, &[GRASS_E; 4]));
        assert_eq!(pick(&g), Action::PlayGear(0), "a spare energy");
        g.players[0].active = Some(creature(MOSSLING, &[GRASS_E]));
        assert_ne!(pick(&g), Action::PlayGear(0));
        // The cost takes the last card, not any card.
        g.players[0].active = Some(creature(SPARKLET, &[LIGHTNING_E, FIRE_E, FIRE_E]));
        assert_eq!(pick(&g), Action::PlayGear(0), "the last is spare");
        g.players[0].active = Some(creature(SPARKLET, &[FIRE_E, FIRE_E, LIGHTNING_E]));
        assert_ne!(pick(&g), Action::PlayGear(0), "the last is needed");
    }

    /// #567: every effect counts, so a search not wanted still leaves the draw,
    /// and Salvage Winch is played for what it recovers, before attaching.
    #[test]
    fn ai_weighs_every_effect_of_a_gear() {
        let mut g = main_phase(0);
        g.players[0].active = Some(creature(MOSSLING, &[GRASS_E; 4]));
        set_hand(&mut g, 0, &[GRASS_E]);
        let step = |g: &Game, id| {
            let x = Ctx {
                game: g,
                v: g.view(0),
                me: 0,
                legal: vec![],
                style: Style::Balanced,
            };
            let CardKind::Gear(t) = &card(id).kind else {
                panic!("a Gear card")
            };
            gear_step(&x, t.effects)
        };
        assert_eq!(step(&g, set::SALVAGE_WINCH), Some(Step::Draw));
        assert_eq!(
            step(&g, crate::card::card_id("Digger's Haversack").unwrap()),
            Some(Step::Draw)
        );
        g.players[0].deck.truncate(9);
        assert_eq!(
            step(&g, crate::card::card_id("Digger's Haversack").unwrap()),
            None
        );
    }

    /// #567: Hard's look-ahead doesn't try a wasted Gear either.
    #[test]
    fn ai_hard_never_tries_a_wasted_gear() {
        let mut g = main_phase(0);
        set_hand(&mut g, 0, &[set::PIT_PROP]);
        let tried = |g: &Game| {
            let x = Ctx {
                game: g,
                v: g.view(0),
                me: 0,
                legal: g.legal_actions(),
                style: Style::Balanced,
            };
            normal()
                .candidates(&x, Action::Done)
                .contains(&Action::PlayGear(0))
        };
        assert!(tried(&g));
        g.players[0].effects.gear_shield = Some(Shield::Halve);
        assert!(!tried(&g));
    }

    /// #550: Padded Gloves wait for an attack that can reach my Active, at
    /// every difficulty.
    #[test]
    fn ai_plays_padded_gloves_only_against_a_coming_attack() {
        let ready = || {
            let mut g = main_phase(2);
            set_hand(&mut g, 0, &[set::PADDED_GLOVES]);
            g.players[1].active = Some(creature(PEBBLET, &[FIGHTING_E, FIGHTING_E]));
            g
        };
        let tried = |g: &Game| {
            let x = Ctx {
                game: g,
                v: g.view(0),
                me: 0,
                legal: g.legal_actions(),
                style: Style::Balanced,
            };
            normal()
                .candidates(&x, Action::Done)
                .contains(&Action::PlayGear(0))
        };
        let g = ready();
        assert_eq!(pick(&g), Action::PlayGear(0));
        assert!(tried(&g));

        let mut unpaid = ready();
        unpaid.players[1].active = Some(creature(PEBBLET, &[]));
        let mut paralyzed = ready();
        paralyzed.players[1].condition.special = Some(Special::Paralyzed);
        let mut already_on = ready();
        already_on.players[1]
            .effects
            .place_by_gear(Placed::Weaken(20));
        let mut falls_first = ready();
        falls_first.players[0].active = Some(creature(MOSSLING, &[GRASS_E]));
        falls_first.players[1].active.as_mut().unwrap().hp = 10;
        let mut confused = ready();
        confused.players[0].active = Some(creature(MOSSLING, &[GRASS_E]));
        confused.players[1].active.as_mut().unwrap().hp = 10;
        confused.players[0].condition.special = Some(Special::Confused);
        assert_eq!(
            pick(&confused),
            Action::PlayGear(0),
            "the knock-out may fail"
        );

        for (why, g) in [
            ("they can't pay an attack", unpaid),
            ("they are Paralyzed", paralyzed),
            ("the Gloves are already on", already_on),
            ("my attack knocks it out", falls_first),
        ] {
            assert_ne!(pick(&g), Action::PlayGear(0), "{why}");
            assert!(!tried(&g), "{why}");
        }
    }

    /// R-AI-12: draw-2 needs at least 10 cards left in the deck.
    #[test]
    fn ai_skips_draw_gear_on_small_deck() {
        let mut g = main_phase(0);
        set_hand(&mut g, 0, &[FIELD_NOTES]);
        assert_eq!(pick(&g), Action::PlayGear(0));
        g.players[0].deck.truncate(9);
        assert_ne!(pick(&g), Action::PlayGear(0));
    }

    /// R-AI-13: the force-switch Gear pulls in a Benched creature the
    /// Active can knock out, when it can't knock out the defender.
    #[test]
    fn ai_force_switches_ko_able_bench() {
        let mut g = main_phase(0);
        g.players[0].active = Some(creature(MOSSLING, &[GRASS_E]));
        let mut weak = creature(EMBERKIT, &[]);
        weak.hp = 10;
        g.players[1].bench = vec![creature(PEBBLET, &[]), weak];
        set_hand(&mut g, 0, &[GALE_FAN]);
        assert_eq!(pick(&g), Action::PlayGear(0));
        ok(&mut g, Action::PlayGear(0));
        let Some(PromptKind::Choose { options, .. }) = g.prompt().map(|p| p.kind.clone()) else {
            panic!("a choice")
        };
        let Action::Choose(i) = pick(&g) else {
            panic!("a choice")
        };
        assert_eq!(options[i], Choice::Slot { player: 1, slot: 2 });
    }

    /// R-AI-16: prizes are picked at random among those still face down.
    #[test]
    fn ai_prize_pick_is_remaining_slot() {
        let mut g = main_phase(0);
        for prize in &mut g.players[0].prizes[..3] {
            *prize = None;
        }
        g.players[1].bench = vec![creature(PEBBLET, &[])];
        attack_with(&mut g, 200, &[]);
        let mut seen = [false; 6];
        for seed in 0..50 {
            let Action::TakePrize(i) = Ai::new(seed, Difficulty::Normal).choose_action(&g, 0)
            else {
                panic!("a prize")
            };
            seen[i] = true;
        }
        assert_eq!(seen, [false, false, false, true, true, true]);
    }

    /// R-AI-17: a Confused Active's own Power isn't used; a working one is.
    #[test]
    fn ai_skips_active_power_when_confused() {
        let mut g = main_phase(0);
        let mut healer = creature(MENDLEAF, &[]);
        healer.hp = 30;
        g.players[0].active = Some(healer);
        assert_eq!(pick(&g), Action::UsePower(0));
        g.players[0].condition.special = Some(Special::Confused);
        assert_ne!(pick(&g), Action::UsePower(0));
    }

    /// R-AI-03: Easy skips a valid Gear play about one time in four;
    /// Normal never does.
    #[test]
    fn ai_easy_skips_quarter_of_valid_gear_plays() {
        let mut g = main_phase(0);
        set_hand(&mut g, 0, &[FIELD_NOTES]);
        let plays = |d| {
            (0..400)
                .filter(|&s| Ai::new(s, d).choose_action(&g, 0) == Action::PlayGear(0))
                .count()
        };
        assert!((260..=340).contains(&plays(Difficulty::Easy)));
        assert_eq!(plays(Difficulty::Normal), 400);
    }

    /// R-AI-18: each of my turns that ends without a damaging attack by the
    /// same Active adds one to the no-damage counter; a hit or a new Active
    /// resets it.
    #[test]
    fn ai_no_damage_counter_increments() {
        let mut g = main_phase(0);
        g.players[0].active = Some(creature(SPARKLET, &[LIGHTNING_E]));
        g.players[1].active = Some(creature(WARDEN, &[]));
        let mut ai = normal();
        let mut idle = Vec::new();
        for _ in 0..3 {
            assert_eq!(ai.choose_action(&g, 0), Action::Done);
            idle.push(ai.idle);
            ok(&mut g, Action::Done);
            while prompt_of(&g) != (0, PromptKind::MainPhase) {
                let a = g.legal_actions()[0];
                ok(&mut g, a);
            }
            g.players[0].hand.clear();
        }
        assert_eq!(idle, [0, 1, 2]);
        let mut fresh = creature(SPARKLET, &[LIGHTNING_E]);
        fresh.uid = 99;
        g.players[0].active = Some(fresh);
        ai.choose_action(&g, 0);
        assert_eq!(ai.idle, 0, "a new Active starts again");
    }

    /// Normal-vs-Normal round robin of the prebuilt decks: `games` seeded
    /// games per pair, seats alternating. Returns each deck's (wins, games)
    /// and prints the pairwise table.
    #[allow(clippy::needless_range_loop)] // i, j index both PREBUILT and the table
    fn round_robin(games: u64) -> Vec<(u32, u32)> {
        use crate::decks::PREBUILT;
        let n = PREBUILT.len();
        let mut beat = vec![vec![0u32; n]; n];
        let normal = Some(Difficulty::Normal);
        for i in 0..n {
            for j in i + 1..n {
                for g in 0..games {
                    let seed = (i * n + j) as u64 * 1000 + g;
                    let swap = g % 2 == 1;
                    let mut pair = [PREBUILT[i].cards(), PREBUILT[j].cards()];
                    if swap {
                        pair.swap(0, 1);
                    }
                    let first_won = play(pair, seed, [normal, normal]) == 0;
                    let (w, l) = if first_won != swap { (i, j) } else { (j, i) };
                    beat[w][l] += 1;
                }
            }
        }
        let mut total = vec![];
        for (i, d) in PREBUILT.iter().enumerate() {
            let wins: u32 = beat[i].iter().sum();
            let played = games as u32 * (n as u32 - 1);
            let row: Vec<String> = (0..n)
                .map(|j| {
                    if i == j {
                        "  -".into()
                    } else {
                        format!("{:3}", beat[i][j])
                    }
                })
                .collect();
            eprintln!("{:12} {} | {wins}/{played}", d.name, row.join(" "));
            total.push((wins, played));
        }
        total
    }

    /// Balance check: in a seeded round robin every prebuilt deck wins
    /// between 35% and 65% of its games against the others (seeded, so not
    /// flaky; at 80 games a deck one standard error is about 5.5 points).
    #[test]
    fn prebuilt_decks_round_robin_is_balanced() {
        for (d, (w, n)) in crate::decks::PREBUILT.iter().zip(round_robin(16)) {
            let rate = w as f32 / n as f32;
            assert!((0.35..=0.65).contains(&rate), "{} won {w}/{n}", d.name);
        }
    }

    /// The same with 100 games per pair (run with `--ignored --nocapture`,
    /// in release, when tuning cards).
    #[test]
    #[ignore]
    fn prebuilt_decks_round_robin_is_balanced_big() {
        for (d, (w, n)) in crate::decks::PREBUILT.iter().zip(round_robin(100)) {
            let rate = w as f32 / n as f32;
            assert!((0.3..=0.7).contains(&rate), "{} won {w}/{n}", d.name);
        }
    }

    /// Hard against Normal in mirror matches: each prebuilt deck against
    /// itself, `games` seeded games per deck, seats alternating. Returns
    /// Hard's (wins, games), the most look-ahead applies one decision used and
    /// Hard's wins per deck.
    fn hard_vs_normal(games: u64) -> (u32, u32, u32, Vec<u32>) {
        use crate::decks::PREBUILT;
        let (mut wins, mut played, mut most, mut per_deck) = (0, 0, 0, Vec::new());
        for (d, deck) in PREBUILT.iter().enumerate() {
            let mut deck_wins = 0;
            for n in 0..games {
                let seed = d as u64 * 1000 + n;
                let hard = (n % 2) as usize;
                let mut g =
                    Game::new([deck.cards(), deck.cards()], seed, Config::default()).unwrap();
                let mut ais = [0, 1].map(|i| {
                    let level = if i == hard {
                        Difficulty::Hard
                    } else {
                        Difficulty::Normal
                    };
                    Ai::new(seed * 2 + i as u64, level)
                });
                while g.winner().is_none() {
                    assert!(g.turn() < 500, "seed {seed}: no end");
                    let p = g.prompt().unwrap().player;
                    let a = ais[p].choose_action(&g, p);
                    most = most.max(ais[p].nodes);
                    g.apply(a).unwrap();
                }
                deck_wins += u32::from(g.winner() == Some(hard));
            }
            eprintln!("{:12} Hard won {deck_wins}/{games}", deck.name.en);
            wins += deck_wins;
            played += games as u32;
            per_deck.push(deck_wins);
        }
        eprintln!("Hard vs Normal: {wins}/{played}, at most {most} applies per decision");
        (wins, played, most, per_deck)
    }

    /// Hard wins most mirror matches against Normal, and keeps to its
    /// look-ahead budget. 60 games carry about ±6% of noise, so this quick
    /// check asks for 55%; the big run below holds Hard to 60%.
    #[test]
    fn hard_beats_normal_in_mirrors() {
        let (wins, games, most, _) = hard_vs_normal(10);
        assert!(wins * 20 >= games * 11, "Hard won only {wins}/{games}");
        assert!(
            most <= NODE_BUDGET + CANDIDATES as u32 * ROLLOUT,
            "{most} applies in one decision"
        );
    }

    /// The same over 50 games per deck, with decision times (run with
    /// `--release -- --ignored --nocapture`).
    #[test]
    #[ignore]
    fn hard_beats_normal_in_mirrors_big() {
        let start = std::time::Instant::now();
        let (wins, games, _, per_deck) = hard_vs_normal(50);
        eprintln!("{:?} in all", start.elapsed());
        assert!(wins * 10 >= games * 6, "Hard won only {wins}/{games}");
        for (deck, won) in crate::decks::PREBUILT.iter().zip(per_deck) {
            assert!(
                won > 25,
                "Hard won only {won}/50 in the {} mirror",
                deck.name.en
            );
        }
    }

    /// The stall plan is worth something: an asleep opponent Active scores
    /// higher for me, an asleep Active of mine lower.
    #[test]
    fn evaluate_values_a_stalled_opponent() {
        let mut g = main_phase(0);
        let base = evaluate(&g, 0);
        g.players[1].condition.special = Some(Special::Asleep);
        assert!(evaluate(&g, 0) > base);
        g.players[1].condition.special = None;
        g.players[0].condition.special = Some(Special::Asleep);
        assert!(evaluate(&g, 0) < base);
    }

    /// The family an action belongs to, for counting what Hard does.
    fn action_kind(a: Action) -> &'static str {
        match a {
            Action::Attack(_) => "attack",
            Action::Retreat => "retreat",
            Action::AttachEnergy { .. } => "attach",
            Action::Evolve { .. } => "evolve",
            Action::PlayGear(_) => "gear",
            Action::UsePower(_) => "power",
            Action::PlayBasic(_) => "basic",
            Action::Done => "end",
            _ => "other",
        }
    }

    #[test]
    fn action_kind_names_each_action_family() {
        assert_eq!(action_kind(Action::Retreat), "retreat");
        assert_eq!(action_kind(Action::Attack(0)), "attack");
        assert_eq!(
            action_kind(Action::AttachEnergy { hand: 0, slot: 0 }),
            "attach"
        );
    }

    /// Where Hard departs from Normal in the Dream Veil mirror, by kind of
    /// departure ("Normal's kind -> Hard's kind"), counted in games Hard won
    /// and lost (run with `--release -- --ignored --nocapture`).
    #[test]
    #[ignore]
    fn hard_deviations_dream_veil() {
        use crate::decks::PREBUILT;
        use std::collections::BTreeMap;
        let (d, deck) = PREBUILT
            .iter()
            .enumerate()
            .find(|(_, k)| k.name.en == "Dream Veil")
            .unwrap();
        // kind -> (deviations in won games, in lost games, won games with it, lost games with it)
        let mut tally: BTreeMap<String, [u32; 4]> = BTreeMap::new();
        let (mut won, mut games) = (0, 0u32);
        for n in 0..50u64 {
            let seed = d as u64 * 1000 + n;
            let hard = (n % 2) as usize;
            let mut g = Game::new([deck.cards(), deck.cards()], seed, Config::default()).unwrap();
            let mut ais = [0, 1].map(|i| {
                let level = if i == hard {
                    Difficulty::Hard
                } else {
                    Difficulty::Normal
                };
                Ai::new(seed * 2 + i as u64, level)
            });
            let mut counts: BTreeMap<String, u32> = BTreeMap::new();
            while g.winner().is_none() {
                let p = g.prompt().unwrap().player;
                // What Normal would do from Hard's own memory of the turn.
                let mut normal = ais[p].clone();
                normal.difficulty = Difficulty::Normal;
                let a = ais[p].choose_action(&g, p);
                if p == hard && g.prompt().unwrap().kind == PromptKind::MainPhase {
                    let theirs = normal.choose_action(&g, p);
                    if theirs != a {
                        let key = format!("{} -> {}", action_kind(theirs), action_kind(a));
                        *counts.entry(key).or_default() += 1;
                    }
                }
                g.apply(a).unwrap();
            }
            let win = g.winner() == Some(hard);
            won += u32::from(win);
            games += 1;
            for (k, c) in counts {
                let t = tally.entry(k).or_default();
                let i = if win { 0 } else { 1 };
                t[i] += c;
                t[2 + i] += 1;
            }
        }
        eprintln!("Dream Veil: Hard won {won}/{games}");
        for (k, t) in tally {
            eprintln!(
                "{k:18}: in {} won / {} lost games, {} + {} deviations",
                t[2], t[3], t[0], t[1]
            );
        }
    }

    /// Hard's decision time on this machine: mean and worst over a few games.
    #[test]
    #[ignore]
    fn hard_decision_time() {
        use crate::decks::PREBUILT;
        let (mut total, mut worst, mut n) =
            (std::time::Duration::ZERO, std::time::Duration::ZERO, 0);
        let mut nodes = 0u64;
        for (d, deck) in PREBUILT.iter().enumerate() {
            for seed in 0..4u64 {
                let mut g = Game::new(
                    [deck.cards(), deck.cards()],
                    d as u64 * 7 + seed,
                    Config::default(),
                )
                .unwrap();
                let mut ais = [
                    Ai::new(seed, Difficulty::Hard),
                    Ai::new(seed + 1, Difficulty::Normal),
                ];
                while g.winner().is_none() {
                    let p = g.prompt().unwrap().player;
                    let t = std::time::Instant::now();
                    let a = ais[p].choose_action(&g, p);
                    if p == 0 {
                        nodes += ais[0].nodes as u64;
                        let e = t.elapsed();
                        total += e;
                        worst = worst.max(e);
                        n += 1;
                    }
                    g.apply(a).unwrap();
                }
            }
        }
        eprintln!(
            "Hard: {n} decisions, mean {:?}, worst {worst:?}, {:?} per apply",
            total / n,
            total / nodes.max(1) as u32
        );
    }

    /// Fits [`WEIGHTS`] and [`WEIGHTS_MOVER`]: Normal self-play over every
    /// pair of prebuilt decks; at the start of each main phase the position is
    /// seen by the player who waits and by the one who moves, against who won;
    /// logistic regression by gradient descent. Paste the printed arrays.
    /// `cargo test --release -p sixfold-engine fit_evaluation -- --ignored --nocapture`
    #[test]
    #[ignore]
    #[allow(clippy::needless_range_loop)] // i, j index PREBUILT and the seed
    fn fit_evaluation() {
        use crate::decks::PREBUILT;
        type Row = ([f32; FEATURES], f32);
        let mut rows: [Vec<Row>; 2] = [Vec::new(), Vec::new()];
        let n = PREBUILT.len();
        for i in 0..n {
            for j in 0..n {
                for k in 0..400u64 {
                    let seed = 77_000 + (i * n + j) as u64 * 1000 + k;
                    let decks = [PREBUILT[i].cards(), PREBUILT[j].cards()];
                    let mut g = Game::new(decks, seed, Config::default()).unwrap();
                    let mut ais = [0, 1].map(|p| Ai::new(seed * 2 + p, Difficulty::Normal));
                    let mut seen = Vec::new();
                    let mut last = None;
                    while g.winner().is_none() {
                        let pr = g.prompt().unwrap().clone();
                        if pr.kind == PromptKind::MainPhase && last != Some(g.turn()) {
                            last = Some(g.turn());
                            for (side, who) in [(0, 1 - pr.player), (1, pr.player)] {
                                seen.push((side, features(&g, who), who));
                            }
                        }
                        let a = ais[pr.player].choose_action(&g, pr.player);
                        g.apply(a).unwrap();
                    }
                    let w = g.winner();
                    for (side, f, who) in seen {
                        rows[side].push((f, f32::from(w == Some(who))));
                    }
                }
            }
        }
        for (name, rows) in ["WEIGHTS", "WEIGHTS_MOVER"].iter().zip(&rows) {
            let raw = fit(rows);
            let dot = |f: &[f32; FEATURES]| (0..FEATURES).map(|k| raw[k] * f[k]).sum::<f32>();
            let right = rows
                .iter()
                .filter(|(f, y)| (dot(f) > 0.0) == (*y > 0.5))
                .count();
            let pct = 100.0 * right as f32 / rows.len() as f32;
            eprintln!("{} positions, {pct:.1}% called right", rows.len());
            eprintln!("const {name}: [f32; FEATURES] = {raw:?};");
        }
    }

    /// Logistic regression on standardized features (all but the bias, the
    /// last), then the weights for the raw features.
    #[allow(clippy::needless_range_loop)] // k indexes several arrays
    fn fit(rows: &[([f32; FEATURES], f32)]) -> [f32; FEATURES] {
        let len = rows.len() as f32;
        let mut mean = [0.0f32; FEATURES];
        let mut sd = [1.0f32; FEATURES];
        for k in 0..FEATURES - 1 {
            mean[k] = rows.iter().map(|r| r.0[k]).sum::<f32>() / len;
            let var = rows.iter().map(|r| (r.0[k] - mean[k]).powi(2)).sum::<f32>() / len;
            sd[k] = var.sqrt().max(1e-3);
        }
        let z = |f: &[f32; FEATURES], k: usize| {
            if k == FEATURES - 1 {
                1.0
            } else {
                (f[k] - mean[k]) / sd[k]
            }
        };
        let mut w = [0.0f32; FEATURES];
        for _ in 0..800 {
            let mut grad = [0.0f32; FEATURES];
            for (f, y) in rows {
                let s: f32 = (0..FEATURES).map(|k| w[k] * z(f, k)).sum();
                let e = 1.0 / (1.0 + (-s).exp()) - y;
                for k in 0..FEATURES {
                    grad[k] += e * z(f, k);
                }
            }
            for k in 0..FEATURES {
                w[k] -= 0.5 * (grad[k] / len + 0.001 * w[k]);
            }
        }
        let mut raw = [0.0f32; FEATURES];
        for k in 0..FEATURES - 1 {
            raw[k] = w[k] / sd[k];
            raw[FEATURES - 1] -= w[k] * mean[k] / sd[k];
        }
        raw[FEATURES - 1] += w[FEATURES - 1];
        raw
    }

    /// R-AI-20
    #[test]
    fn ai_plays_the_two_trainers_when_they_help() {
        let mut g = crate::testkit::main_phase(0);
        let step = |g: &Game, e: Effect| {
            let x = Ctx {
                game: g,
                v: g.view(0),
                me: 0,
                legal: g.legal_actions(),
                style: Style::Balanced,
            };
            gear_step(&x, &[e])
        };
        assert_eq!(step(&g, Effect::BenchFromDiscard), Some(Step::Support));
        assert_eq!(step(&g, Effect::Arrange(4)), Some(Step::PreAttack));
        g.players[0].bench = vec![crate::testkit::creature(crate::fixtures::MOSSLING, &[]); 3];
        g.players[0].deck.truncate(1);
        assert_eq!(step(&g, Effect::BenchFromDiscard), None);
        assert_eq!(step(&g, Effect::Arrange(4)), None);
    }

    /// R-AI-20
    #[test]
    fn ai_brings_a_basic_back_to_a_thin_board() {
        use crate::fixtures::{MOSSLING, PEBBLET};
        let mut g = crate::testkit::main_phase(0);
        g.players[0].discard = vec![PEBBLET, MOSSLING];
        crate::testkit::gear_with(&mut g, &[Effect::BenchFromDiscard]);
        let a = Ai::new(1, Difficulty::Normal).choose_action(&g, 0);
        crate::testkit::ok(&mut g, a);
        // Pebblet has the more HP (and is not the last offered).
        assert_eq!(g.players[0].bench[0].top(), PEBBLET);
    }

    /// R-AI-20
    #[test]
    fn ai_arranges_the_most_wanted_card_on_top() {
        use crate::fixtures::{FIRE_E, MOSSLING};
        let mut g = crate::testkit::main_phase(0);
        g.players[0].deck = vec![MOSSLING, FIRE_E, FIRE_E];
        crate::testkit::gear_with(&mut g, &[Effect::Arrange(4)]);
        let a = Ai::new(1, Difficulty::Normal).choose_action(&g, 0);
        crate::testkit::ok(&mut g, a);
        assert_eq!(g.players[0].deck.last(), Some(&MOSSLING));
    }
}
