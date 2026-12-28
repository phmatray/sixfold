//! The action bar and the choice dialog. Every button comes from
//! `Game::legal_actions()`; nothing here decides what is legal.

use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use sixfold_engine::{
    energy_units, fr, total_units, tr, Action, CardId, Choice, Color, Effect as CardEffect, Game,
    PromptKind, RuleError,
};

use crate::cards::{attack_text, damage_label, energy_pips, CardBack, CardFace};
use crate::ctl::{Ctl, AI, HUMAN};
use crate::Legal;

/// Why an attack button is greyed out.
pub(crate) fn reason(e: RuleError) -> &'static str {
    match e {
        RuleError::NotEnoughEnergy => tr("Not enough energy", "Pas assez d'énergie"),
        RuleError::AsleepOrParalyzed => tr("Asleep or Paralyzed", "Endormi ou Paralysé"),
        RuleError::FirstTurn => tr("Not on your first turn", "Pas au premier tour"),
        RuleError::CantAttack => tr("Can't attack this turn", "Pas d'attaque ce tour"),
        RuleError::AttackDisabled => tr("Disabled this turn", "Bloquée ce tour"),
        RuleError::AlreadyUsed => tr("Already used", "Déjà utilisé"),
        RuleError::DeckEmpty => tr("Your deck is empty", "Votre deck est vide"),
        RuleError::NoTarget => tr("Nothing to target", "Aucune cible"),
        RuleError::NotNow => tr("Not now", "Pas maintenant"),
        RuleError::AlreadyRetreated => tr(
            "Already retreated this turn",
            "Retraite déjà utilisée ce tour",
        ),
        RuleError::NoLiveBench => tr("No Benched Hexon to swap in", "Aucun Hexon sur le Banc"),
        RuleError::CantRetreat | RuleError::GearBasicCantRetreat => {
            tr("It can't retreat", "Il ne peut pas battre en retraite")
        }
        RuleError::RetreatFailedThisTurn => {
            tr("Retreat failed this turn", "Retraite ratée ce tour")
        }
        RuleError::EnergyAlreadyAttached => tr(
            "Energy already attached this turn",
            "Énergie déjà attachée ce tour",
        ),
        RuleError::BenchFull => tr("Your Bench is full", "Votre Banc est plein"),
        RuleError::NotThisTurn => tr(
            "Played this turn: awaken it next turn",
            "Posé ce tour\u{a0}: éveil au prochain tour",
        ),
        RuleError::NoMatchingCreature => tr("No Hexon it awakens from", "Aucun Hexon à éveiller"),
        RuleError::EvolutionLocked => tr("Awakening is blocked", "L'Éveil est bloqué"),
        RuleError::GearLocked => tr("Gear is blocked", "Les Objets sont bloqués"),
        RuleError::PowerBlocked => tr("Its Power is blocked", "Son Pouvoir est bloqué"),
        RuleError::PowerAlreadyUsed => tr(
            "Power already used this turn",
            "Pouvoir déjà utilisé ce tour",
        ),
        _ => tr("Can't use it now", "Impossible pour l'instant"),
    }
}

#[derive(Clone, PartialEq)]
pub(crate) struct AttackBtn {
    pub action: Action,
    pub name: &'static str,
    pub cost: &'static [Color],
    pub damage: Option<String>,
    /// (amount, weakness, resistance) against the opposing Active now.
    pub preview: Option<(u16, bool, bool)>,
    /// Coins can add damage on top of the preview (which assumes tails).
    pub coins: bool,
    pub ko: bool,
    pub blocked: Option<&'static str>,
    pub text: String,
    /// An effect on your Active: heads first, or the attack does nothing.
    pub needs_heads: bool,
}

/// The line under an attack's name: why it's blocked, or what it will do.
pub(crate) fn attack_note(a: &AttackBtn) -> String {
    let note = attack_note_core(a);
    if a.needs_heads && a.blocked.is_none() {
        let first = tr("Flip heads first", "Face d'abord");
        if note.is_empty() {
            first.to_string()
        } else {
            format!("{first} · {note}")
        }
    } else {
        note
    }
}

fn attack_note_core(a: &AttackBtn) -> String {
    match (a.blocked, a.preview) {
        (Some(r), _) => r.to_string(),
        (None, Some((0, ..))) if a.coins => {
            tr("Damage depends on coin flips", "Dégâts selon pile ou face").to_string()
        }
        (None, Some((amt, w, r))) if fr() => format!(
            "{}{amt} dégâts{}{}{}",
            if a.coins { "Au moins " } else { "" },
            if w { ", Faiblesse ×2" } else { "" },
            if r { ", résisté" } else { "" },
            if a.ko { ", met K.O." } else { "" }
        ),
        (None, Some((amt, w, r))) => format!(
            "{}{amt} damage{}{}{}",
            if a.coins { "At least " } else { "" },
            if w { ", weak ×2" } else { "" },
            if r { ", resisted" } else { "" },
            if a.ko { ", knocks it out" } else { "" }
        ),
        (None, None) => String::new(),
    }
}

pub(crate) fn is_modal(kind: &PromptKind) -> bool {
    !matches!(
        kind,
        PromptKind::ChooseActive | PromptKind::ChooseBench | PromptKind::MainPhase
    )
}

pub(crate) fn attack_buttons(g: &Game, legal: &[Action]) -> Vec<AttackBtn> {
    let v = g.view(HUMAN);
    let Some(active) = v.sides[HUMAN].active else {
        return vec![];
    };
    let defender_hp = v.sides[AI].active.map(|d| d.hp);
    active
        .creature()
        .attacks
        .iter()
        .enumerate()
        .map(|(i, a)| {
            let action = Action::Attack(i);
            let preview = g
                .preview_attack(HUMAN, i)
                .map(|h| (h.amount, h.weakness, h.resistance));
            AttackBtn {
                action,
                name: a.label(),
                cost: a.cost,
                damage: damage_label(a),
                preview,
                coins: a.effects.iter().any(|e| matches!(e, CardEffect::AddPerHeads { .. })),
                ko: matches!((preview, defender_hp), (Some((amt, ..)), Some(hp)) if amt >= hp && amt > 0),
                // Probing a clone only reads the human's own options.
                blocked: (!legal.contains(&action))
                    // An engine-legal attack held back is the guided duel's "later".
                    .then(|| g.clone().apply(action).err().map_or(tr("Follow the lesson first", "Suivez d'abord la leçon"), reason)),
                text: attack_text(a),
                needs_heads: v.sides[HUMAN].effects.placed == Some(sixfold_engine::Placed::Accuracy),
            }
        })
        .collect()
}

#[derive(Clone, PartialEq)]
enum Visual {
    Card(CardId),
    Energy(CardId),
    Prize,
    Text,
}

#[derive(Clone, PartialEq)]
struct Opt {
    action: Action,
    label: String,
    visual: Visual,
    extra: Option<String>,
    /// A two-pick choice's first step: this click only remembers it, it plays nothing yet.
    pick: Option<First>,
    /// The Hexon it stands for (player, slot), to follow the table's Bench order.
    spot: Option<(usize, usize)>,
}

#[derive(Clone, PartialEq)]
struct Dialog {
    title: String,
    sub: Option<String>,
    options: Vec<Opt>,
    /// The cards an `Arrange` prompt shows, top first: they get their own list.
    arrange: Vec<CardId>,
    cancel: bool,
    grid: bool,
    /// The second step of a two-pick choice: a way back to the first.
    back: bool,
}

/// What a two-pick choice asks first: Trade's hand card, or a mover's source.
/// The engine offers every (first, second) pair; the dialog asks one at a time.
#[derive(Clone, Copy, Debug, PartialEq)]
enum First {
    /// Trade: the hand card (by index) to swap away.
    Hand(usize),
    /// Move damage: the opposing Hexon it leaves.
    Damage(usize),
    /// Move energy: the slot it leaves and which energy.
    Energy(usize, CardId),
}

fn first_of(c: &Choice) -> Option<First> {
    match *c {
        Choice::Trade { hand, .. } => Some(First::Hand(hand)),
        Choice::MoveDamage { from, .. } => Some(First::Damage(from)),
        Choice::MoveEnergy { from, energy, .. } => Some(First::Energy(from, energy)),
        _ => None,
    }
}

/// Each first pick once, in the engine's order, with the index of its first option.
fn first_picks(options: &[Choice]) -> Vec<(First, usize)> {
    let mut firsts: Vec<(First, usize)> = options
        .iter()
        .enumerate()
        .filter_map(|(i, c)| Some((first_of(c)?, i)))
        .collect();
    firsts.dedup_by_key(|f| f.0);
    firsts
}

fn dialog_model(g: &Game, legal: &[Action], first: Option<First>) -> Option<Dialog> {
    let v = g.view(HUMAN);
    let prompt = v.prompt.filter(|p| is_modal(&p.kind))?;
    let creature_at = |player: usize, slot: usize| {
        let s = &v.sides[player];
        if slot == 0 {
            s.active
        } else {
            s.bench.get(slot - 1)
        }
    };
    let hp_note = |player: usize, slot: usize| {
        creature_at(player, slot).map(|c| match (c.energy.len(), fr()) {
            (n, false) => format!("{}/{} HP, {n} energy", c.hp, c.creature().hp),
            (n @ (0 | 1), true) => format!("{}/{} PV, {n} énergie", c.hp, c.creature().hp),
            (n, true) => format!("{}/{} PV, {n} énergies", c.hp, c.creature().hp),
        })
    };
    let mut options = vec![];
    let choices: &[Choice] = match &prompt.kind {
        PromptKind::Choose { options: o, .. } => o,
        _ => &[],
    };
    let firsts = first_picks(choices);
    let two_step = !firsts.is_empty();
    let picked = first.filter(|p| firsts.iter().any(|(f, _)| f == p));
    let energy_name = |e: CardId| sixfold_engine::card(e).label();
    let slot_label = |player, slot| v.describe_choice(Choice::Slot { player, slot });
    if two_step && picked.is_none() {
        for &(first, i) in &firsts {
            let (label, visual, extra, spot) = match first {
                First::Hand(h) => {
                    let Some(&id) = v.hand.get(h) else { continue };
                    (
                        sixfold_engine::card(id).label().to_string(),
                        Visual::Card(id),
                        None,
                        None,
                    )
                }
                First::Damage(from) => (
                    slot_label(AI, from),
                    creature_at(AI, from).map_or(Visual::Text, |c| Visual::Card(c.top())),
                    hp_note(AI, from),
                    Some((AI, from)),
                ),
                First::Energy(from, energy) => (
                    {
                        let (energy, at) = (energy_name(energy), slot_label(HUMAN, from));
                        tr(format!("{energy}: {at}"), format!("{energy}\u{a0}: {at}"))
                    },
                    Visual::Energy(energy),
                    hp_note(HUMAN, from),
                    Some((HUMAN, from)),
                ),
            };
            options.push(Opt {
                action: Action::Choose(i),
                label,
                visual,
                extra,
                pick: Some(first),
                spot,
            });
        }
    }
    let arrange = match &prompt.kind {
        PromptKind::Arrange { cards } => cards.clone(),
        _ => vec![],
    };
    // Every order is legal: the list below builds one, rather than a button for each.
    for &a in legal.iter().filter(|_| arrange.is_empty()) {
        if two_step && picked.is_none() {
            break;
        }
        let mut label = None;
        let mut spot = None;
        let (visual, extra) = match a {
            Action::Cancel => continue,
            Action::Promote(slot) => {
                spot = Some((HUMAN, slot));
                (
                    creature_at(HUMAN, slot).map_or(Visual::Text, |c| Visual::Card(c.top())),
                    hp_note(HUMAN, slot),
                )
            }
            Action::DiscardEnergy(i) => (
                v.sides[HUMAN]
                    .active
                    .and_then(|c| c.energy.get(i))
                    .map_or(Visual::Text, |&e| Visual::Energy(e)),
                None,
            ),
            Action::TakePrize(_) => (Visual::Prize, None),
            Action::Choose(i) => {
                let choice = choices.get(i);
                // The second step offers only what goes with the first pick.
                if two_step && choice.and_then(first_of) != picked {
                    continue;
                }
                match choice {
                    Some(&Choice::Slot { player, slot }) => {
                        spot = Some((player, slot));
                        (
                            creature_at(player, slot)
                                .map_or(Visual::Text, |c| Visual::Card(c.top())),
                            hp_note(player, slot),
                        )
                    }
                    Some(&Choice::Energy(e)) => (
                        v.sides[1 - HUMAN]
                            .active
                            .and_then(|c| c.energy.get(e))
                            .map_or(Visual::Text, |&e| Visual::Energy(e)),
                        None,
                    ),
                    Some(&Choice::Card(id)) => (Visual::Card(id), None),
                    Some(&(Choice::MoveDamage { to, .. } | Choice::MoveEnergy { to, .. })) => {
                        let player = if matches!(choice, Some(Choice::MoveDamage { .. })) {
                            AI
                        } else {
                            HUMAN
                        };
                        label = Some(slot_label(player, to));
                        spot = Some((player, to));
                        (
                            creature_at(player, to).map_or(Visual::Text, |c| Visual::Card(c.top())),
                            hp_note(player, to),
                        )
                    }
                    Some(&Choice::Evolve { hand, .. }) => (
                        v.hand
                            .get(hand)
                            .map_or(Visual::Text, |&id| Visual::Card(id)),
                        None,
                    ),
                    Some(&Choice::Trade { deck, .. }) => {
                        label = Some(sixfold_engine::card(deck).label().to_string());
                        (Visual::Card(deck), None)
                    }
                    Some(&Choice::Attack(_)) | None => (Visual::Text, None),
                }
            }
            _ => (Visual::Text, None),
        };
        options.push(Opt {
            action: a,
            label: label.unwrap_or_else(|| v.describe_action(a)),
            visual,
            extra,
            pick: None,
            spot,
        });
    }
    // Benched Hexons are offered in the order they sit on the table, left to right.
    if let Some(places) = use_context::<crate::table::BenchPlaces>() {
        options.sort_by_key(|o: &Opt| {
            o.spot
                .filter(|&(_, slot)| slot > 0)
                .and_then(|(player, slot)| places.place(player, creature_at(player, slot)?.uid))
                .unwrap_or(0)
        });
    }
    let sub = match &prompt.kind {
        PromptKind::Choose { .. } if two_step => match (picked, firsts[0].0) {
            (None, First::Hand(_)) => Some(
                tr(
                    "First pick the Hexon in your hand to swap away.",
                    "Choisissez d'abord le Hexon de votre main à échanger.",
                )
                .into(),
            ),
            (None, First::Damage(_)) => Some(
                tr(
                    "First pick the Hexon to take damage from.",
                    "Choisissez d'abord le Hexon à qui retirer des dégâts.",
                )
                .into(),
            ),
            (None, First::Energy(..)) => Some(
                tr(
                    "First pick the energy to move.",
                    "Choisissez d'abord l'énergie à déplacer.",
                )
                .into(),
            ),
            (Some(First::Hand(h)), _) => {
                let give = v
                    .hand
                    .get(h)
                    .map_or("?", |&id| sixfold_engine::card(id).label());
                Some(tr(
                    format!("Swapping away {give}. Now pick the Hexon from your deck to take."),
                    format!(
                        "Échange de {give}. Choisissez maintenant le Hexon de votre deck à prendre."
                    ),
                ))
            }
            (Some(First::Damage(from)), _) => {
                let from = slot_label(AI, from);
                Some(tr(
                    format!("Moving damage from {from}. Now pick the Hexon that takes it."),
                    format!(
                        "Dégâts retirés à {from}. Choisissez maintenant le Hexon qui les reçoit."
                    ),
                ))
            }
            (Some(First::Energy(from, energy)), _) => {
                let (energy, from) = (energy_name(energy), slot_label(HUMAN, from));
                Some(tr(
                    format!("Moving {energy} from {from}. Now pick the Hexon that receives it."),
                    format!(
                        "{energy} quitte {from}. Choisissez maintenant le Hexon qui la reçoit."
                    ),
                ))
            }
        },
        PromptKind::Choose { effect, .. } => Some(effect.to_string()),
        PromptKind::ChooseRetreatEnergy { cost, chosen } => {
            let active = v.sides[HUMAN].active;
            let picked: Vec<CardId> = active
                .map(|a| {
                    chosen
                        .iter()
                        .filter_map(|&i| a.energy.get(i).copied())
                        .collect()
                })
                .unwrap_or_default();
            let paid = total_units(&energy_units(&picked)).min(*cost as u32);
            Some(tr(
                format!("Paid {paid} of {cost}. The chosen energy is discarded when you pick who comes in."),
                format!("Payé : {paid} sur {cost}. L'énergie choisie sera défaussée quand vous choisirez qui entre."),
            ))
        }
        PromptKind::ChoosePrize { .. } => Some(
            tr(
                "Prizes are face down: any one is a surprise.",
                "Les Récompenses sont face cachée : chacune est une surprise.",
            )
            .into(),
        ),
        PromptKind::ChooseReplacement => Some(
            tr(
                "Pick a Benched Hexon to become your Active.",
                "Choisissez un Hexon de Banc qui deviendra votre Actif.",
            )
            .into(),
        ),
        PromptKind::Arrange { .. } => Some(
            tr(
                "The first card is the top of your deck: you draw it next.",
                "La première carte est le dessus de votre deck\u{a0}: vous la piocherez en premier.",
            )
            .into(),
        ),
        _ => None,
    };
    let grid = options.iter().all(|o| o.visual != Visual::Text);
    Some(Dialog {
        title: prompt.kind.to_string(),
        sub,
        cancel: legal.contains(&Action::Cancel),
        options,
        arrange,
        grid,
        back: picked.is_some(),
    })
}

/// The cards of an `Arrange` prompt, top first, moved up and down with buttons
/// (so the keyboard, the mouse and touch all work), then confirmed.
/// `order[pos]` is the prompt's card now at position `pos`.
#[component]
fn ArrangeList(cards: Vec<CardId>, order: RwSignal<[u8; 4]>) -> impl IntoView {
    let ctl = expect_context::<Ctl>();
    let said = RwSignal::new(String::new());
    let list = NodeRef::<leptos::html::Ol>::new();
    let n = cards.len();
    let cards = StoredValue::new(cards);
    let name = move |i: u8| cards.with_value(|c| sixfold_engine::card(c[usize::from(i)]).label());
    let step = move |pos: usize, to: usize, dir: &'static str| {
        order.update(|o| o.swap(pos, to));
        let moved = name(order.get_untracked()[to]);
        said.set(tr(
            format!("{moved}: card {} of {n}", to + 1),
            format!("{moved}\u{a0}: carte {} sur {n}", to + 1),
        ));
        // The rows are redrawn: focus follows the card to its new place.
        request_animation_frame(move || {
            let sel = format!("[data-pos='{to}'] [data-dir='{dir}']");
            if let Some(Ok(Some(b))) = list.get_untracked().map(|l| l.query_selector(&sel)) {
                if let Ok(b) = b.dyn_into::<leptos::web_sys::HtmlElement>() {
                    let _ = b.focus();
                }
            }
        });
    };
    view! {
        <ol class="arrange" node_ref=list>
            {move || {
                let o = order.get();
                (0..n).map(|pos| {
                    let i = o[pos];
                    let id = cards.with_value(|c| c[usize::from(i)]);
                    let card_name = name(i);
                    let (first, last) = (pos == 0, pos + 1 == n);
                    view! {
                        <li data-pos=pos>
                            <span class="arrange-pos" aria-hidden="true">{pos + 1}</span>
                            <span class="opt-card" aria-hidden="true"><CardFace id=id hidden=true /></span>
                            <span class="arrange-name">{card_name}</span>
                            <button class="btn" data-dir="up" aria-disabled=first.to_string()
                                aria-label=tr(format!("Move {card_name} up (card {})", pos + 1), format!("Monter {card_name} (carte {})", pos + 1))
                                on:click=move |_| if !first { step(pos, pos - 1, "up") }>"↑"</button>
                            <button class="btn" data-dir="down" aria-disabled=last.to_string()
                                aria-label=tr(format!("Move {card_name} down (card {})", pos + 1), format!("Descendre {card_name} (carte {})", pos + 1))
                                on:click=move |_| if !last { step(pos, pos + 1, "down") }>"↓"</button>
                        </li>
                    }
                }).collect_view()
            }}
        </ol>
        <p class="sr-only" aria-live="polite">{move || said.get()}</p>
        <button class="btn primary arrange-done" on:click=move |_| ctl.act(Action::Arrange(order.get_untracked()))>
            {tr("Put them back in this order", "Les reposer dans cet ordre")}
        </button>
    }
}

/// The modal for every prompt that is a choice (targets, prizes, retreat).
#[component]
pub fn PromptModal() -> impl IntoView {
    let ctl = expect_context::<Ctl>();
    let Legal(legal) = expect_context::<Legal>();
    let peek = RwSignal::new(false);
    let first = RwSignal::new(None::<First>);
    let order = RwSignal::new([0u8, 1, 2, 3]);
    let dialog = Memo::new(move |_| {
        let f = first.get();
        legal.with(|l| {
            ctl.shown
                .with(|g| g.as_ref().and_then(|g| dialog_model(g, l, f)))
        })
    });
    // A new prompt always opens the dialog again.
    Effect::new(move |_| {
        dialog.track();
        peek.set(false);
        order.set([0, 1, 2, 3]);
    });
    let panel = NodeRef::<leptos::html::Div>::new();
    Effect::new(move |_| {
        if dialog.with(|d| d.is_some()) && !peek.get() {
            if let Some(el) = panel.get() {
                if let Ok(Some(b)) =
                    el.query_selector("button.opt, button:not([aria-disabled='true'])")
                {
                    if let Ok(b) = b.dyn_into::<leptos::web_sys::HtmlElement>() {
                        let _ = b.focus();
                    }
                }
            }
        }
    });
    move || {
        // While the choice plays out (a prize flying to the hand), the old
        // prompt has nothing left to offer: let the table be seen.
        if ctl.busy.get() {
            return None;
        }
        let d = dialog.get()?;
        if peek.get() {
            return Some(
                view! {
                    <button class="btn peek-return" on:click=move |_| peek.set(false)>
                        {tr("Back to the choice: ", "Retour au choix : ")} {d.title.clone()}
                    </button>
                }
                .into_any(),
            );
        }
        let cancel = d.cancel;
        let options = d
            .options
            .into_iter()
            .map(|o| {
                let action = o.action;
                let pick = o.pick;
                let art = match o.visual {
                    Visual::Card(id) => {
                        view! { <span class="opt-card" aria-hidden="true"><CardFace id=id /></span> }.into_any()
                    }
                    Visual::Energy(id) => {
                        view! { <span class="opt-energy">{energy_pips(id)}</span> }.into_any()
                    }
                    Visual::Prize => {
                        view! { <span class="opt-card"><CardBack /></span> }.into_any()
                    }
                    Visual::Text => ().into_any(),
                };
                view! {
                    <button class="opt" on:click=move |_| match pick {
                        Some(f) => first.set(Some(f)),
                        None => {
                            first.set(None);
                            ctl.act(action)
                        }
                    }>
                        {art}
                        <span class="opt-label">{o.label}</span>
                        {o.extra.map(|e| view! { <span class="opt-extra">{e}</span> })}
                    </button>
                }
            })
            .collect_view();
        Some(
            view! {
                <div class="scrim" on:keydown=move |e| { if cancel && e.key() == "Escape" { first.set(None); ctl.act(Action::Cancel) } }>
                    <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="dialog-title" node_ref=panel>
                        <h2 id="dialog-title">{d.title}</h2>
                        {d.sub.map(|s| view! { <p class="dialog-sub">{s}</p> })}
                        {if d.arrange.is_empty() {
                            view! { <div class=if d.grid { "opts grid" } else { "opts" }>{options}</div> }.into_any()
                        } else {
                            view! { <ArrangeList cards=d.arrange order=order /> }.into_any()
                        }}
                        <div class="dialog-foot">
                            <button class="btn ghost" on:click=move |_| peek.set(true)>{tr("Look at the table", "Voir la table")}</button>
                            {d.back.then(|| view! {
                                <button class="btn ghost" on:click=move |_| first.set(None)>{tr("Back", "Retour")}</button>
                            })}
                            {d.cancel.then(|| view! {
                                <button class="btn ghost" on:click=move |_| { first.set(None); ctl.act(Action::Cancel) }>{tr("Cancel", "Annuler")}</button>
                            })}
                        </div>
                    </div>
                </div>
            }
            .into_any(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_pick_choices_ask_each_first_pick_once() {
        let id = CardId(0);
        let t = |hand| Choice::Trade { hand, deck: id };
        assert_eq!(
            first_picks(&[t(0), t(0), t(2), t(2), t(2)]),
            vec![(First::Hand(0), 0), (First::Hand(2), 2)]
        );
        let d = |from, to| Choice::MoveDamage { from, to };
        assert_eq!(
            first_picks(&[d(0, 1), d(0, 2), d(2, 0)]),
            vec![(First::Damage(0), 0), (First::Damage(2), 2)]
        );
        // One Hexon with two kinds of energy gives two picks.
        let (a, b) = (CardId(1), CardId(2));
        let e = |energy, to| Choice::MoveEnergy {
            from: 0,
            energy,
            to,
        };
        assert_eq!(
            first_picks(&[e(a, 1), e(a, 2), e(b, 1)]),
            vec![(First::Energy(0, a), 0), (First::Energy(0, b), 2)]
        );
        assert!(first_picks(&[Choice::Card(id)]).is_empty());
    }
}
