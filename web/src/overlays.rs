//! Everything drawn over or beside the table: coin, callouts, inspector,
//! battle log, discard viewer and the game-over screen.

use leptos::prelude::*;
use sixfold_engine::{card, fr, tr, CardId, Color, Event};
use sixfold_meta::campaign::{self, SealDuel};
use sixfold_meta::duelists::Duelist;
use sixfold_meta::endgame::{self, RungResult, CLEAR_PACKS, GAUNTLET};

use crate::art::glyph_svg;
use crate::board::{find_mon, slot_name, status_class};
use crate::cards::{energy_pips, CardDetails, CardFace, Pip};
use crate::ctl::{Ctl, Post, AI, HUMAN};
use crate::{Inspect, Screen, Ui};

#[component]
pub fn CoinOverlay() -> impl IntoView {
    let ctl = expect_context::<Ctl>();
    let coin = Memo::new(move |_| ctl.fx.with(|f| f.coin.clone()));
    move || {
        coin.get().map(|c| {
            let result = match (c.player == HUMAN, c.heads, fr()) {
                (true, true, false) => "You flipped Heads",
                (true, false, false) => "You flipped Tails",
                (false, true, false) => "Opponent flipped Heads",
                (false, false, false) => "Opponent flipped Tails",
                (true, true, true) => "Vous obtenez face",
                (true, false, true) => "Vous obtenez pile",
                (false, true, true) => "L'adversaire obtient face",
                (false, false, true) => "L'adversaire obtient pile",
            };
            let side = if c.heads { "heads" } else { "tails" };
            view! {
                <div class=format!("coin-overlay side-{side}") class:decide=c.decide aria-hidden="true">
                    <p class="coin-caption">{c.caption}</p>
                    <div class="coin-stage">
                        <div class=format!("coin land-{side}")>
                            <div class="coin-face heads" inner_html=glyph_svg(Color::Colorless)></div>
                            <div class="coin-face tails"><span class="tails-ring"></span></div>
                        </div>
                    </div>
                    <p class="coin-result">{result}</p>
                </div>
            }
        })
    }
}

#[component]
pub fn CalloutOverlay() -> impl IntoView {
    let ctl = expect_context::<Ctl>();
    let callout = Memo::new(move |_| ctl.fx.with(|f| f.callout.clone()));
    move || {
        callout.get().map(|c| {
            view! {
                <div class=if c.mine { "callout mine" } else { "callout theirs" } aria-hidden="true">
                    {c.card.map(|id| view! { <div class="callout-card"><CardFace id=id /></div> })}
                    <div class="callout-text">
                        <strong>{c.title}</strong>
                        <span>{c.sub}</span>
                    </div>
                </div>
            }
        })
    }
}

/// Full card text. In the sidebar on wide screens; a sheet on small ones.
#[component]
pub fn Inspector() -> impl IntoView {
    let ctl = expect_context::<Ctl>();
    let ui = expect_context::<Ui>();
    let in_play = Memo::new(move |_| {
        // Nothing pointed at: the opponent's Active, the card you play against.
        let fallback = move || {
            let acting = ctl
                .fx
                .with(|f| f.callout.as_ref().is_some_and(|c| c.card.is_some()));
            (ui.selected.with(Option::is_none) && !acting).then(|| {
                ctl.shown.with(|g| {
                    g.as_ref()
                        .and_then(|g| g.view(HUMAN).sides[AI].active.map(|a| (AI, a.uid)))
                })
            })?
        };
        let at = match ui.inspect.get() {
            Some(i) => i.at?,
            None => fallback().filter(|_| ctl.revealed.get())?,
        };
        ctl.shown
            .with(|g| g.as_ref().and_then(|g| find_mon(g, at.0, at.1)))
            .map(|m| (at.0, m))
    });
    // The card under the pointer or focus, else the one being played.
    let shown_card = move || {
        in_play
            .with(|m| m.as_ref().map(|(_, m)| m.top))
            .or_else(|| ui.inspect.get().map(|i| i.card))
            .or_else(|| ui.selected.get().map(|k| k.0))
            .or_else(|| ctl.fx.with(|f| f.callout.as_ref().and_then(|c| c.card)))
    };
    let close = NodeRef::<leptos::html::Button>::new();
    Effect::new(move |_| {
        if ui.sheet.get() {
            if let Some(b) = close.get() {
                let _ = b.focus();
            }
        }
    });
    view! {
        // Focusable: it scrolls on its own, and the keyboard can scroll it too.
        <aside class="inspector" tabindex="0" class:open=move || ui.sheet.get() aria-label=tr("Card details", "Détails de la carte")>
            // The board's outline: the duel's h1, then this, then the card's own h3 (#155: no jump from 1 to 3).
            <h2 class="sr-only">{tr("Card details", "Détails de la carte")}</h2>
            <button class="btn ghost close" node_ref=close on:click=move |_| ui.sheet.set(false) aria-label=tr("Close card details", "Fermer les détails de la carte")>{tr("Close", "Fermer")}</button>
            {move || match shown_card() {
                None => view! { <p class="empty-note">{tr("Hover or focus a card, or press and hold it, to read it here.", "Survolez ou sélectionnez une carte, ou maintenez-\u{2060}la appuyée, pour la lire ici.")}</p> }.into_any(),
                Some(id) => view! {
                    <div class="inspect-body">
                        <div class="inspect-card" aria-hidden="true" data-tilt=""><CardFace id=id /></div>
                        {move || in_play.get().map(|(player, m)| view! {
                            <div class="inplay">
                                <h3>{slot_name(player, m.slot)}</h3>
                                <p>{tr(format!("{} of {} HP", m.hp, m.max), format!("{} PV sur {}", m.hp, m.max))}
                                    {(m.stack.len() > 1).then(|| {
                                        let from = card(m.stack[m.stack.len() - 2]).label();
                                        tr(format!(", awakened from {from}"), format!(", s'est éveillé de {from}"))
                                    })}
                                </p>
                                <div class="energy-row">
                                    {if m.energy.is_empty() {
                                        view! { <span class="none">{tr("No energy attached", "Aucune énergie attachée")}</span> }.into_any()
                                    } else {
                                        m.energy.iter().map(|&e| energy_pips(e)).collect_view().into_any()
                                    }}
                                </div>
                                <div class="badges">
                                    {m.statuses.iter().map(|&s| view! {
                                        <span class=format!("badge status {}", status_class(s))>{s.to_string()}</span>
                                    }).collect_view()}
                                    {m.gears.iter().map(|&t| view! { <span class="badge tool">{card(t).label()}</span> }).collect_view()}
                                </div>
                                {(!m.effects.is_empty()).then(|| view! {
                                    <ul class="effects">{m.effects.iter().map(|e| view! { <li>{e.clone()}</li> }).collect_view()}</ul>
                                })}
                                {(m.power == Some(false)).then(|| view! { <p class="note">{tr("Its Power is not working right now.", "Son Pouvoir est inactif pour le moment.")}</p> })}
                            </div>
                        })}
                        <CardDetails id=id />
                    </div>
                }.into_any(),
            }}
        </aside>
    }
}

/// The full text log, newest first: for reading back, and for screen readers.
#[component]
pub fn LogDrawer() -> impl IntoView {
    let ctl = expect_context::<Ctl>();
    let ui = expect_context::<Ui>();
    let all = RwSignal::new(false);
    let close = NodeRef::<leptos::html::Button>::new();
    let list = NodeRef::<leptos::html::Div>::new();
    Effect::new(move |_| {
        if ui.log_open.get() {
            if let Some(b) = close.get() {
                let _ = b.focus();
            }
        }
    });
    move || {
        ui.log_open.get().then(|| view! {
            <div class="sheet-scrim" on:click=move |_| ui.log_open.set(false)></div>
            <section class="drawer" role="dialog" aria-modal="true" aria-labelledby="log-title"
                on:keydown=move |e| { if e.key() == "Escape" { ui.log_open.set(false) } }>
                <header>
                    <h2 id="log-title">{tr("Duel log", "Journal du duel")}</h2>
                    <button class="icon-btn" node_ref=close aria-label=tr("Close", "Fermer") on:click=move |_| ui.log_open.set(false)>
                        <svg class="ic" viewBox="0 0 24 24" aria-hidden="true"><path d="M6 6l12 12M18 6 6 18"/></svg>
                    </button>
                </header>
                <label class="check">
                    <input type="checkbox" prop:checked=move || all.get() on:change=move |e| all.set(event_target_checked(&e)) />
                    {tr("Every event, as text", "Chaque événement, en texte")}
                </label>
                <div class="log-scroll" node_ref=list>
                    {move || if all.get() {
                        view! {
                            <ol class="log-list">
                                {ctl.log.with(|l| l.iter().map(|l| view! { <li class=format!("l-{}", l.kind)>{l.text.clone()}</li> }).collect_view())}
                            </ol>
                        }.into_any()
                    } else {
                        view! { <crate::history::LogPlays /> }.into_any()
                    }}
                </div>
            </section>
        })
    }
}

/// A modal grid of cards, each opening the inspector.
fn card_viewer(
    ui: Ui,
    title: &'static str,
    sub: String,
    cards: Vec<CardId>,
    close: impl Fn() + Copy + 'static,
) -> impl IntoView {
    view! {
        <div class="scrim" on:keydown=move |e| { if e.key() == "Escape" { close() } }>
            <div class="dialog wide" role="dialog" aria-modal="true" aria-labelledby="viewer-title">
                <h2 id="viewer-title">{title}</h2>
                <p class="dialog-sub">{sub}</p>
                <div class="discard-grid">
                    {cards.into_iter().map(|id| view! {
                        <button class="discard-card" on:click=move |_| ui.open(Inspect { card: id, at: None })>
                            <CardFace id=id hidden=true />
                            <span class="sr-only">{crate::cards::face_text(id)}</span>
                        </button>
                    }).collect_view()}
                </div>
                <div class="dialog-foot">
                    <button class="btn" on:click=move |_| close() autofocus>{tr("Close", "Fermer")}</button>
                </div>
            </div>
        </div>
    }
}

#[component]
pub fn DiscardViewer() -> impl IntoView {
    let ctl = expect_context::<Ctl>();
    let ui = expect_context::<Ui>();
    move || {
        let player = ui.discard.get()?;
        let cards = ctl
            .shown
            .with(|g| {
                g.as_ref()
                    .map(|g| g.view(HUMAN).sides[player].discard.to_vec())
            })
            .unwrap_or_default();
        let title = match (player == HUMAN, fr()) {
            (true, false) => "Your discard pile",
            (false, false) => "Opponent's discard pile",
            (true, true) => "Votre défausse",
            (false, true) => "Défausse adverse",
        };
        let sub = if cards.is_empty() {
            tr("Empty.", "Vide.").to_string()
        } else {
            let n = crate::board::cards(cards.len());
            tr(
                format!("{n}, newest last."),
                format!("{n}, la plus récente en dernier."),
            )
        };
        Some(card_viewer(ui, title, sub, cards, move || {
            ui.discard.set(None)
        }))
    }
}

/// The opponent's hand while an effect reveals it (R-EFFECT-09): it opens by
/// itself, and their hand on the table reopens it until the turn ends.
#[component]
pub fn RevealedHand() -> impl IntoView {
    let ctl = expect_context::<Ctl>();
    let ui = expect_context::<Ui>();
    let hand = Memo::new(move |_| {
        ctl.shown.with(|g| {
            g.as_ref()
                .and_then(|g| g.view(HUMAN).sides[AI].revealed_hand.map(<[_]>::to_vec))
        })
    });
    let revealed = Memo::new(move |_| hand.with(Option::is_some));
    Effect::new(move |_| ui.opp_hand.set(revealed.get()));
    move || {
        if !ui.opp_hand.get() {
            return None;
        }
        let cards = hand.get()?;
        let n = crate::board::cards(cards.len());
        let sub = tr(
            format!("{n}, shown until the end of your turn."),
            format!("{n}, visible jusqu'à la fin de votre tour."),
        );
        let title = tr("Opponent's hand", "Main adverse");
        Some(card_viewer(ui, title, sub, cards, move || {
            ui.opp_hand.set(false)
        }))
    }
}

/// "+n Facets".
fn facets_gain(n: u32) -> String {
    tr(format!("+{n} Facets"), format!("+{n} Facettes"))
}

/// A counting figure: the count for the eye, the final figure for screen
/// readers (the reward is a live region, which would read every step).
fn counted(
    (shown, n): (RwSignal<u32>, u32),
    text: impl Fn(u32) -> String + Copy + Send + Sync + 'static,
) -> impl IntoView {
    view! {
        <span aria-hidden="true">{move || text(shown.get())}</span>
        <span class="sr-only">{text(n)}</span>
    }
}

/// Facets counting up into the wallet (WORLD_DESIGN §12.1): 0 → `n` with a
/// tick per step once the reward has risen in, then the reward sound. Under
/// reduced motion the number is there at once and only the reward sounds.
fn count_up(n: u32) -> (RwSignal<u32>, u32) {
    const AT: u32 = 700;
    const STEP: u32 = 60;
    let reduced = crate::cards::reduced_motion();
    let shown = RwSignal::new(if reduced { n } else { 0 });
    if n == 0 {
        return (shown, n);
    }
    let steps = if reduced { 1 } else { n.clamp(1, 12) };
    for s in 1..=steps {
        set_timeout(
            move || {
                if shown.try_set(n * s / steps).is_none() {
                    crate::audio::sfx(if s == steps { "reward" } else { "tick" }, 0.0);
                }
            },
            std::time::Duration::from_millis((AT + s * STEP).into()),
        );
    }
    (shown, n)
}

#[component]
pub fn GameOver() -> impl IntoView {
    let ctl = expect_context::<Ctl>();
    let result = Memo::new(move |_| {
        ctl.shown.with(|g| {
            let g = g.as_ref()?;
            let v = g.view(HUMAN);
            let w = v.winner?;
            let left = v
                .sides
                .clone()
                .map(|s| s.prizes.iter().filter(|p| **p).count());
            let loser = 1 - w;
            let deck_out = g
                .log()
                .iter()
                .any(|e| matches!(e, Event::DeckOut { player } if *player == loser));
            let why = match (deck_out, left[w] == 0, loser == HUMAN) {
                (true, _, true) => tr("You couldn't draw a card.", "Vous ne pouviez plus piocher.").to_string(),
                (true, _, false) => tr(
                    "Your opponent couldn't draw a card.",
                    "Votre adversaire ne pouvait plus piocher.",
                ).to_string(),
                (false, true, false) => tr(
                    "You took every prize.",
                    "Vous avez pris toutes vos Récompenses.",
                ).to_string(),
                (false, true, true) => prized_out(v.sides[w].prizes.len()).to_string(),
                (false, false, true) => tr(
                    "You had no Hexon left in play.",
                    "Vous n'aviez plus d'Hexon en jeu.",
                ).to_string(),
                (false, false, false) => tr(
                    "Your opponent had no Hexon left in play.",
                    "Votre adversaire n'avait plus d'Hexon en jeu.",
                ).to_string(),
            };
            // What the cause teaches, for the "why you lost" panel.
            let cause = match (deck_out, left[w] == 0) {
                (true, _) => tr(
                    "Your deck ran out. Play fewer cards that make you draw, and keep your deck at full size.",
                    "Votre pioche s'est vidée. Jouez moins de cartes qui font piocher, et gardez un deck complet.",
                )
                .to_string(),
                (false, true) => tr(
                    "Each knock-out gave them a prize. Spread energy over two Hexons, so one knock-out doesn't send you back to zero.",
                    "Chaque K.O. leur a donné une Récompense. Répartissez l'énergie sur deux Hexons, pour qu'un K.O. ne vous ramène pas à zéro.",
                )
                .to_string(),
                (false, false) => tr(
                    "Your Active was knocked out with no one on your Bench to take its place. Keep at least one Basic Hexon on your Bench.",
                    "Votre Actif a été mis K.O. sans personne sur le Banc pour le remplacer. Gardez toujours au moins un Hexon de Base sur le Banc.",
                )
                .to_string(),
            };
            Some((w, v.sudden_death, left, why, cause))
        })
    });
    // The reward is granted once per match, when its result first shows: a
    // quick duel pays Facets by the AI's level, a campaign duel the rival's
    // reward.
    let profile = expect_context::<RwSignal<sixfold_meta::profile::Profile>>();
    let progress = expect_context::<RwSignal<sixfold_meta::overworld::Progress>>();
    let opponent = ctl
        .setup
        .with_value(|s| s.as_ref().and_then(|s| s.opponent));
    let rival = opponent.and_then(campaign::rival);
    // Whose last word the result shows: a world rival or a post-game one.
    let quoted = ctl
        .setup
        .with_value(|s| s.as_ref().and_then(|s| s.face()))
        .and_then(campaign::opponent)
        .and_then(|o| o.lines.map(|l| (o.id, o.name, l)));
    let duelist = opponent.and_then(sixfold_meta::duelists::duelist);
    let post = ctl.setup.with_value(|s| s.as_ref().and_then(|s| s.post));
    let back = ctl
        .setup
        .with_value(|s| s.as_ref().map_or(Screen::Title, |s| s.back));
    let level = ctl.setup.with_value(|s| s.as_ref().map(|s| s.difficulty));
    let reward = RwSignal::new(None::<u32>);
    // A loss pays Facets per prize taken (campaign::CONSOLATION_PER_PRIZE).
    let consolation = RwSignal::new(None::<u32>);
    let start_prizes = ctl
        .setup
        .with_value(|s| s.as_ref().map_or(6, |s| usize::from(s.prizes)));
    // The board stays readable behind the result: "Look at the board" hides it.
    let peek = RwSignal::new(false);
    let mags = RwSignal::new(false);
    let lesson = loss_lesson(ctl);
    let campaign_reward = RwSignal::new(None::<campaign::Reward>);
    let duelist_reward = RwSignal::new(None::<campaign::Reward>);
    let rung_result = RwSignal::new(None::<RungResult>);
    // The daily duel's pack, if this win claimed it.
    let daily_pack = RwSignal::new(None::<usize>);
    // "Open it now": a world duel that paid packs offers the reveal before the walk resumes (#206).
    let open_now = move || {
        let n = campaign_reward.get().map_or(0, |r| r.packs.1)
            + rung_result.get().map_or(0, |r| r.packs.1)
            + u32::from(daily_pack.get().is_some());
        (back == Screen::World && n > 0).then(|| {
            let label = if n > 1 {
                tr("Open them now", "Les ouvrir maintenant")
            } else {
                tr("Open it now", "L'ouvrir maintenant")
            };
            let aria = tr(
                format!("{label}: {n} new pack{}", if n > 1 { "s" } else { "" }),
                format!(
                    "{label} : {n} nouveau{} booster{}",
                    if n > 1 { "x" } else { "" },
                    if n > 1 { "s" } else { "" }
                ),
            );
            view! {
                <button class="btn" aria-label=aria on:click=move |_| {
                    crate::packs::OPEN_ON_ENTRY.set(true);
                    crate::go_with(Screen::World, move || ctl.stop())
                }>{label}</button>
            }
        })
    };
    Effect::new(move |_| {
        if let Some((winner, ..)) = result.get() {
            if !ctl.take_result() {
                return;
            }
            let won = winner == HUMAN;
            let taken = result
                .with_untracked(|r| r.as_ref().map(|r| start_prizes.saturating_sub(r.2[HUMAN])))
                .unwrap_or(0);
            if !won && !matches!(post, Some(Post::Tutorial | Post::Gauntlet | Post::Daily(_))) {
                let mut got = 0;
                progress.update(|pr| got = campaign::record_consolation(pr, taken));
                consolation.set(Some(got));
            }
            match (rival, post) {
                (None, Some(Post::Gauntlet)) => {
                    let mut got = None;
                    progress
                        .update(|pr| profile.update(|p| got = endgame::record_rung(pr, p, won)));
                    rung_result.set(got);
                }
                (None, Some(Post::Daily(day))) => {
                    let mut got = None;
                    progress.update(|pr| {
                        profile.update(|p| got = endgame::record_daily(pr, p, day, won))
                    });
                    daily_pack.set(got);
                }
                (Some(r), _) => {
                    let mut got = None;
                    progress.update(|pr| {
                        profile.update(|p| got = Some(campaign::record(r, won, pr, p)))
                    });
                    // After the win fanfare: the stinger as a seal fills (unless
                    // it already rang on the winning prize), the progress chime
                    // for the champion's title.
                    if let Some(name) = got.as_ref().and_then(|g| match (g.seal, g.first) {
                        (true, _) => (!ctl.stung()).then_some("stinger"),
                        (false, true) => Some("progress"),
                        _ => None,
                    }) {
                        set_timeout(
                            move || crate::audio::sfx(name, 0.0),
                            std::time::Duration::from_millis(crate::campaign::SEAL_AT.into()),
                        );
                    }
                    campaign_reward.set(got);
                }
                (None, _) if duelist.is_some() => {
                    let mut got = None;
                    progress.update(|pr| {
                        profile.update(|p| {
                            got = opponent.and_then(|id| campaign::record_opponent(id, won, pr, p))
                        })
                    });
                    duelist_reward.set(got);
                }
                (None, Some(Post::Tutorial)) => {}
                (None, None) => {
                    let mut got = 0;
                    progress.update(|pr| {
                        got = campaign::record_quick_duel(pr, won, level.unwrap_or_default())
                    });
                    reward.set((got > 0).then_some(got));
                }
            }
        }
    });
    // A rematch deals anew; the daily duel deals the same game again.
    let rematch = move |_| {
        if let Some(setup) = ctl.setup.get_value() {
            let seed = match setup.post {
                Some(Post::Daily(day)) => endgame::daily(day).seed,
                _ => crate::new_seed(),
            };
            ctl.start(setup, seed);
        }
    };
    // After a Gauntlet win: the next rung, with the same deck.
    let next_rung = move |_| {
        let Some(s) = ctl.setup.get_value() else {
            return;
        };
        if let Some(rung) = progress.with_untracked(endgame::next_rung) {
            let [name, _] = s.names;
            let [cards, _] = s.decks;
            let setup = crate::campaign::gauntlet_setup(rung, name, cards, s.back);
            ctl.start(setup, crate::new_seed());
        }
    };
    move || {
        let (winner, sudden, left, why, cause) = result.get()?;
        let won = winner == HUMAN;
        if peek.get() {
            return Some(view! {
                <button class="btn primary show-result" on:click=move |_| peek.set(false)>{tr("Show the result", "Voir le résultat")}</button>
            }.into_any());
        }
        let lesson = lesson.clone();
        Some(view! {
            <div class="scrim end">
                <div class=if won { "dialog result won" } else { "dialog result lost" } role="dialog" aria-modal="true" aria-labelledby="result-title">
                    // A seal duel's result speaks the seal's language (#155): its name won, or the seal holding.
                    <h2 id="result-title">{match (ctl.seal(), won) {
                        // With a verb, so it says you won and not only what was at stake (#155).
                        (Some(s), true) if !s.grand => won_heading(s.heading()),
                        (Some(_), true) => tr("Champion of Sixfold", "Champion de Sixfold").to_string(),
                        (Some(s), false) if !s.grand => tr("The seal holds", "Le sceau résiste").to_string(),
                        (Some(s), false) => tr(format!("The title stays with {}", s.rival.name), format!("Le titre reste à {}", s.rival.name)),
                        (None, true) => tr("You win", "Victoire !").to_string(),
                        (None, false) => tr("You lose", "Défaite").to_string(),
                    }}</h2>
                    <p class="dialog-sub">
                        {why} " "
                        {tr(
                            format!("Prizes left: you {}, opponent {}.", left[HUMAN], left[1 - HUMAN]),
                            format!("Récompenses restantes : vous {}, l'adversaire {}.", left[HUMAN], left[1 - HUMAN]),
                        )}
                        {sudden.then_some(tr(" Decided in sudden death.", " Décidé en mort subite."))}
                    </p>
                    {(!won).then(|| {
                        let (hints, advice) = lesson.clone();
                        view! {
                            <section class="why" aria-labelledby="why-title">
                                <h3 id="why-title">{tr("Why you lost", "Pourquoi cette défaite")}</h3>
                                <p class="why-cause">{cause}</p>
                                {(!hints.is_empty()).then(|| view! { <h4>{tr("Next time", "La prochaine fois")}</h4> })}
                                {hints.into_iter().map(|h| view! { <p>{h}</p> }).collect_view()}
                                {move || mags.get().then(|| view! {
                                    <ul class="mags">{advice.iter().map(|a| view! { <li>{a.clone()}</li> }).collect_view()}</ul>
                                })}
                            </section>
                        }
                    })}
                    {move || consolation.get().map(|n| {
                        let shown = count_up(n);
                        let per = campaign::CONSOLATION_PER_PRIZE;
                        let taken = (n / per).saturating_sub(1);
                        view! {
                        <div class="reward" role="status">
                            <span class="gem" aria-hidden="true"></span>
                            <p><b>{counted(shown, facets_gain)}</b><span>{match (taken, fr()) {
                                (0, false) => "For playing it out to the end.".to_string(),
                                (0, true) => "Pour avoir joué jusqu'au bout.".to_string(),
                                (1, false) => format!("{per} for playing it out, and {per} for the prize you took."),
                                (1, true) => format!("{per} pour avoir joué jusqu'au bout, et {per} pour la Récompense prise."),
                                (t, false) => format!("{per} for playing it out, and {per} for each of the {t} prizes you took."),
                                (t, true) => format!("{per} pour avoir joué jusqu'au bout, et {per} pour chacune des {t} Récompenses prises."),
                            }}</span></p>
                        </div>
                    }                    })}
                    {quoted.filter(|_| won).map(|(id, name, lines)| view! {
                        <figure class="rival-quote">
                            <crate::campaign::Portrait id=id name=name />
                            <blockquote>
                                <p>{lines.defeat.get()}</p>
                                <footer>{name}</footer>
                            </blockquote>
                        </figure>
                    })}
                    {move || reward.get().map(|n| {
                        let before = progress.with_untracked(|p| p.coins()).saturating_sub(n);
                        let shown = count_up(n);
                        view! {
                        <div class="reward" role="status">
                            <span class="gem" aria-hidden="true"></span>
                            <p><b>{counted(shown, facets_gain)}</b>
                                <span>{counted(shown, move |s| { let coins = before + s; tr(
                                    format!("You have ⬡ {coins}. Spend Facets on packs at the duel hall."),
                                    format!("Vous avez ⬡ {coins}. Dépensez vos Facettes en boosters à la salle des duels."),
                                )})}</span></p>
                        </div>
                    }})}
                    {move || campaign_reward.get().zip(rival).map(|(rw, r)| {
                        let seals = progress.with_untracked(campaign::seals);
                        let (b, n) = rw.packs;
                        view! {
                            <div class="reward campaign-reward" role="status">
                                {if rw.seal {
                                    view! { <crate::campaign::SealFill r=r /> }.into_any()
                                } else if !rw.won && ctl.seal().is_some() {
                                    // The seal (or the champion's crest, in brass) not won: its outline, empty, never
                                    // a pack that wasn't given (#155).
                                    view! { <span class="seal-empty" class:grand=!r.seal><crate::campaign::Seal r=r earned=false /></span> }.into_any()
                                } else if let Some(c) = rw.promo {
                                    // The Warden's promo: show the card itself.
                                    view! { <span class="reward-card" aria-hidden="true"><crate::cards::CardFace id=c /></span> }.into_any()
                                } else {
                                    view! { <span class="pack-mini"><crate::packs::PackArt b=b /></span> }.into_any()
                                }}
                                <p>
                                    {match (rw.won, rw.seal, rw.first) {
                                        (true, true, _) => view! {
                                            <b>{tr(format!("{}'s seal!", r.name), format!("Le sceau de {} !", r.name))}</b>
                                            <span>{tr(
                                                format!("{seals} of {} seals.", campaign::SEALS),
                                                format!("{seals} sceau{} sur {}.", if seals > 1 { "x" } else { "" }, campaign::SEALS),
                                            )}</span>
                                        }.into_any(),
                                        (true, false, true) => view! {
                                            <b>{tr("You beat the Hex Warden!", "Vous avez battu la Gardienne des Six !")}</b>
                                            <span>{tr("Every seal, and the champion's title.", "Tous les sceaux, et le titre de Champion de Sixfold.")}</span>
                                        }.into_any(),
                                        (true, ..) => view! { <b>{tr("Rematch won", "Revanche gagnée")}</b> }.into_any(),
                                        // A seal duel lost (#153): the challenge stands, and so does the threshold.
                                        // A seal (or the title, #154) not won: the headline said so; this says what
                                        // follows, and the keeper says the rest in their own voice back in the world (#155).
                                        _ if ctl.seal().is_some() => view! {
                                            <b>{tr("The challenge stands", "Le défi tient toujours")}</b>
                                            <span>{tr(format!("{} will sit down again.", r.name), format!("{} se rassiéra face à vous.", r.name))}</span>
                                        }.into_any(),
                                        _ => view! {
                                            <b>{if r.seal { tr("No seal this time", "Pas de sceau cette fois") } else { tr("Not this time", "Pas cette fois") }}</b>
                                            <span>{tr(format!("Talk to {} again for a rematch.", r.name), format!("Reparlez à {} pour une revanche.", r.name))}</span>
                                        }.into_any(),
                                    }}
                                    {(n > 0).then(|| view! { <span>{format!("+{}", crate::campaign::packs_label(b, n))}</span> })}
                                    {(rw.facets > 0).then(|| { let shown = count_up(rw.facets); view! { <span>{counted(shown, facets_gain)}</span> } })}
                                    {rw.promo.map(|c| view! { <span>{tr(
                                        format!("+ the promo card {}, now in your collection", card(c).label()),
                                        format!("+ la carte promo {}, ajoutée à votre collection", card(c).label()),
                                    )}</span> })}
                                </p>
                            </div>
                        }
                    })}
                    {move || duelist_reward.get().zip(duelist).map(|(rw, t)| {
                        let before = progress.with_untracked(|p| p.coins()).saturating_sub(rw.facets);
                        let shown = count_up(rw.facets);
                        let again = another_go(t);
                        view! {
                            <div class="reward" role="status">
                                {(rw.facets > 0).then(|| view! { <span class="gem" aria-hidden="true"></span> })}
                                <p>{if rw.facets > 0 {
                                    view! {
                                        <b>{counted(shown, facets_gain)}</b>
                                        <span>{counted(shown, move |s| { let coins = before + s; tr(
                                            format!("{}'s purse. You have ⬡ {coins}.", t.name),
                                            format!("La bourse de {}. Vous avez ⬡ {coins}.", t.name),
                                        )})}</span>
                                    }.into_any()
                                } else if rw.won {
                                    view! {
                                        <b>{tr("Won again", "Encore gagné")}</b>
                                        <span>{tr(format!("{} pays a purse only once.", t.name), format!("{} ne paie sa bourse qu'une fois.", t.name))}</span>
                                    }.into_any()
                                } else if t.story() && !progress.with(|p| p.has_flag("sable_door")) {
                                    // Rook's story goes on whatever the result (not his hall rematch).
                                    view! {
                                        <b>{tr("The story goes on", "L'histoire continue")}</b>
                                        <span>{tr(format!("{} will remember this one.", t.name), format!("{} s'en souviendra.", t.name))}</span>
                                    }.into_any()
                                } else {
                                    view! {
                                        <b>{tr("No purse this time", "Pas de bourse cette fois")}</b>
                                        <span>{tr(again.0, again.1)}</span>
                                    }.into_any()
                                }}</p>
                            </div>
                        }
                    })}
                    {move || rung_result.get().map(|rr| {
                        let (b, n) = rr.packs;
                        view! {
                            <div class="reward" role="status">
                                <p>
                                    {match (rr.won, rr.cleared) {
                                        (true, true) => view! {
                                            <b>{if rr.ladder == 1 {
                                                tr("Gauntlet II cleared!", "Épreuve II réussie\u{a0}!")
                                            } else {
                                                tr("Gauntlet cleared!", "Épreuve réussie !")
                                            }}</b>
                                            <span>{tr(
                                                format!("All {} rivals in a row. +{CLEAR_PACKS} Wild Packs.", GAUNTLET.len()),
                                                format!("Les {} rivaux d'affilée. +{CLEAR_PACKS} Boosters Sauvages.", GAUNTLET.len()),
                                            )}</span>
                                        }.into_any(),
                                        (true, false) => view! { <b>{tr(
                                            format!("Rung {} of {} cleared", rr.beaten, GAUNTLET.len()),
                                            format!("Palier {} sur {} franchi", rr.beaten, GAUNTLET.len()),
                                        )}</b> }.into_any(),
                                        _ => view! {
                                            <b>{tr("The run ends here", "La série s'arrête ici")}</b>
                                            <span>{if rr.ladder == 1 {
                                                tr("Start a new Gauntlet II from the ladder.", "Relancez l'Épreuve II depuis le tableau de la Gardienne.")
                                            } else {
                                                tr("Start a new Gauntlet from the ladder.", "Relancez l'Épreuve depuis le tableau de la Gardienne.")
                                            }}</span>
                                        }.into_any(),
                                    }}
                                    {(n > 0).then(|| view! { <span>{format!("+{}", crate::campaign::packs_label(b, n))}</span> })}
                                </p>
                            </div>
                        }
                    })}
                    {(post.is_some_and(|p| matches!(p, Post::Daily(_))) && won).then(|| view! {
                        <div class="reward" role="status">
                            <p>{move || match daily_pack.get() {
                                Some(b) => view! {
                                    <b>{tr("Daily duel won", "Duel du jour gagné")}</b>
                                    <span>{tr(
                                        format!("+{}. A new duel comes at midnight.", crate::campaign::packs_label(b, 1)),
                                        format!("+{}. Un nouveau duel arrive à minuit.", crate::campaign::packs_label(b, 1)),
                                    )}</span>
                                }.into_any(),
                                None => view! {
                                    <b>{tr("Daily duel won", "Duel du jour gagné")}</b>
                                    <span>{tr("Today's pack was already claimed.", "Le booster du jour a déjà été réclamé.")}</span>
                                }.into_any(),
                            }}</p>
                        </div>
                    })}
                    {match (opponent, post) {
                        (Some(_), _) => view! {
                            <div class="dialog-foot">
                                // The Warden's first win goes on in the world: the finale (#67).
                                <button class="btn primary" autofocus on:click=move |_| { crate::go_with(Screen::World, move || ctl.stop()) }>{tr("Back to the world", "Retour au monde")}</button>
                                {open_now}
                            </div>
                        }.into_any(),
                        (None, Some(p)) => view! {
                            <div class="dialog-foot">
                                // A rung won with more to climb: the next one is what the player wants, so it leads.
                                {move || (p == Post::Gauntlet && rung_result.get().is_some_and(|r| r.won && !r.cleared)).then(|| view! {
                                    <button class="btn primary" autofocus on:click=next_rung>{tr("Next rung", "Palier suivant")}</button>
                                })}
                                {matches!(p, Post::Daily(_)).then(|| view! {
                                    <button class="btn" on:click=rematch>{tr("Play it again", "Rejouer")}</button>
                                })}
                                {move || {
                                    let climbing = p == Post::Gauntlet && rung_result.get().is_some_and(|r| r.won && !r.cleared);
                                    view! {
                                        <button class="btn" class:primary=!climbing autofocus=!climbing on:click=move |_| { crate::go_with(back, move || ctl.stop()) }>{tr("Back", "Retour")}</button>
                                    }
                                }}
                                {open_now}
                            </div>
                        }.into_any(),
                        (None, None) => view! {
                    <div class="dialog-foot">
                        <button class="btn primary" on:click=rematch autofocus>{tr("Rematch", "Revanche")}</button>
                        {won.then(|| view! {
                            <button class="btn" on:click=move |_| { crate::go_with(Screen::Packs, move || ctl.stop()) }>{tr("Open packs", "Ouvrir des boosters")}</button>
                        })}
                        <button class="btn ghost" on:click=move |_| { crate::go_with(Screen::Duel, move || ctl.stop()) }>{tr("Change decks", "Changer de deck")}</button>
                    </div>
                        }.into_any(),
                    }}
                    <div class="result-extra">
                        {(!won && !lesson.1.is_empty()).then(|| view! {
                            <button class="btn" aria-expanded=move || mags.get().to_string() on:click=move |_| mags.update(|m| *m = !*m)>
                                {tr("Ask Mags, the deck doctor", "Demander conseil à Mags")}
                            </button>
                        })}
                        <button class="btn ghost" on:click=move |_| peek.set(true)>{tr("Look at the board", "Revoir le plateau")}</button>
                    </div>
                </div>
            </div>
        }.into_any())
    }
}

/// What a lost duel teaches: the opponent's weakness and your deck's main
/// problem, from the deck doctor (Mags). (hints, Mags's full reading)
fn loss_lesson(ctl: Ctl) -> (Vec<String>, Vec<String>) {
    use sixfold_engine::Color;
    let Some(setup) = ctl.setup.get_value() else {
        return (vec![], vec![]);
    };
    if setup.post == Some(Post::Tutorial) {
        return (vec![], vec![]);
    }
    let mut hints = vec![];
    let mut weak: Vec<(Color, usize)> = vec![];
    for &id in &setup.decks[1] {
        if let Some(w) = card(id).creature().and_then(|c| c.weakness) {
            match weak.iter_mut().find(|(c, _)| *c == w) {
                Some(e) => e.1 += 1,
                None => weak.push((w, 1)),
            }
        }
    }
    weak.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    if let Some(&(w, _)) = weak.first() {
        let mine = setup.decks[0]
            .iter()
            .filter(|&&id| card(id).creature().is_some_and(|c| c.color == w))
            .count();
        // "Marlo", not "Marlo, Tide Reader": a possessive can't carry the title (#155).
        let opp = setup.names[1]
            .split(", ")
            .next()
            .unwrap_or_default()
            .to_string();
        let all = setup.decks[0]
            .iter()
            .filter(|&&id| card(id).creature().is_some())
            .count();
        hints.extend(weakness_hint(&opp, &w.to_string(), mine, all));
    }
    let owned = expect_context::<RwSignal<sixfold_meta::profile::Profile>>()
        .with_untracked(|p| p.collection.clone());
    let advice = sixfold_meta::doctor::diagnose(&setup.decks[0], &owned);
    let reading: Vec<String> = advice
        .iter()
        .filter(|a| a.issue != sixfold_meta::doctor::Issue::Healthy)
        .map(|a| match &a.swap {
            Some(sw) => format!("{} {}", a.text(), sw.text()),
            None => a.text(),
        })
        .collect();
    match reading.first() {
        Some(first) => hints.push(tr(format!("Mags: {first}"), format!("Mags\u{a0}: {first}"))),
        // Only when nothing else explains it: never "nothing wrong" after a named weakness.
        None if hints.is_empty() => hints.push(tr(
            "Mags, the deck doctor, finds nothing wrong with your deck: the draw went against you this time.",
            "Mags, la docteure des decks, ne trouve rien à redire à votre deck\u{a0}: la pioche vous a desservi cette fois.",
        ).into()),
        None => {}
    }
    (hints, reading)
}

/// The rival's face in the duel header, and the speech bubble their lines
/// come in (see `Ctl::say`): it goes after a few seconds or on a tap, and a
/// polite live region reads it out. For rivals (world and post-game) and
/// route duelists.
#[component]
pub fn RivalFace(
    /// Only the speech bubble: the duel table shows the portrait in the
    /// rival's station.
    #[prop(optional)]
    bubble_only: bool,
) -> impl IntoView {
    let ctl = expect_context::<Ctl>();
    let Some(id) = ctl.setup.with_value(|s| s.as_ref().and_then(|s| s.face())) else {
        return ().into_any();
    };
    let name = campaign::opponent(id).map_or(id, |o| o.name);
    Effect::new(move |_| {
        if let Some(s) = ctl.said.get() {
            // Long enough to read: 3 s plus a little per character.
            let ms = 3000 + 45 * s.text.chars().count() as u64;
            set_timeout(
                move || {
                    if ctl.said.get_untracked().is_some_and(|n| n.key == s.key) {
                        ctl.said.set(None);
                    }
                },
                std::time::Duration::from_millis(ms.min(9000)),
            );
        }
    });
    let ko = move || ctl.said.with(|s| s.is_some_and(|s| s.ko));
    view! {
        <span class="opp-face" class:shake=ko class:bubble-only=bubble_only>
            {(!bubble_only).then(|| view! { <crate::campaign::Portrait id=id name=name /> })}
            <span class="rival-say-live" aria-live="polite">
                {move || ctl.said.get().map(|s| view! {
                    <button type="button" class="rival-say" on:click=move |_| ctl.said.set(None)
                        title=tr("Dismiss", "Masquer")>
                        <b>{name}</b>" "{s.text}
                    </button>
                })}
            </span>
        </span>
    }
    .into_any()
}

/// The `t-<tone>` class a seal duel wears: its keeper's first colour. Written
/// out (not `t-{color_key}`) because a class that changes name in place must
/// be a `&'static str`.
pub fn seal_tone(s: &SealDuel) -> &'static str {
    // The champion's duel wears brass, not her deck's first colour (#155: it carried t-water).
    if s.grand {
        return "t-brass";
    }
    match s.rival.colors.first() {
        Some(Color::Grass) => "t-grass",
        Some(Color::Fire) => "t-fire",
        Some(Color::Water) => "t-water",
        Some(Color::Lightning) => "t-lightning",
        Some(Color::Fighting) => "t-fighting",
        Some(Color::Psychic) => "t-psychic",
        _ => "t-colorless",
    }
}

/// The region's own material, drawn faintly behind the seal on its title card
/// (#177): the Saltreach's tide, the Galewold's wind, the Emberlands' sparks,
/// the Hushlands' still pool, the Deepgrove's leaves, the Stonebacks' strata.
/// `(path, filled)` in a 400×200 box; None for the Warden (her six seals).
fn region_motif(keeper: &str) -> Option<(&'static str, bool)> {
    Some(match keeper {
        "marlo" => ("M0 112q25-14 50 0t50 0t50 0t50 0t50 0t50 0t50 0t50 0M0 136q25-14 50 0t50 0t50 0t50 0t50 0t50 0t50 0t50 0M0 160q25-14 50 0t50 0t50 0t50 0t50 0t50 0t50 0t50 0", false),
        "quill" => ("M0 70c40-16 90-16 130 4M20 100c40-12 70-12 110 2M10 130c30-10 70-8 100 4M270 64c40-18 80-14 130 2M280 98c40-12 70-10 110 4M290 132c30-10 60-8 100 2", false),
        "cinza" => ("M48 150l6-10 6 10-6 10zM92 118l4-7 4 7-4 7zM30 92l4-7 4 7-4 7zM120 160l5-8 5 8-5 8zM74 64l3-6 3 6-3 6zM340 150l6-10 6 10-6 10zM300 118l4-7 4 7-4 7zM364 92l4-7 4 7-4 7zM272 160l5-8 5 8-5 8zM324 64l3-6 3 6-3 6z", true),
        "lumen" => ("M80 168a120 22 0 1 0 240 0a120 22 0 1 0-240 0M40 168a160 30 0 1 0 320 0a160 30 0 1 0-320 0M4 168a196 28 0 1 0 392 0", false),
        "bramble" => ("M0 160C50 132 100 126 150 104M400 160C350 132 300 126 250 104M40 140q8-18 26-16q-6 16-26 16zM84 126q10-16 26-12q-8 14-26 12zM120 112q8-16 22-12q-6 12-22 12zM360 140q-8-18-26-16q6 16 26 16zM316 126q-10-16-26-12q8 14 26 12zM280 112q-8-16-22-12q6 12 22 12z", false),
        "orla" => ("M0 120L60 112L120 122L160 116M240 116L290 110L340 122L400 114M0 146L70 138L130 148L160 142M240 142L300 136L360 148L400 140M0 172L50 164L110 174L160 168M240 168L280 162L340 172L400 166", false),
        _ => return None,
    })
}

/// A seal duel's title card: the seal at stake over the keeper's face, name,
/// title and colours. It holds 2.2 s; the champion's (`grand`, #154) holds
/// 3 s and shows the six seals that opened the Warden's door in place of her
/// colours. Enter, Space, Escape, a click or a tap ends it at once. A held key's repeats don't, so a fast-forward can't skip
/// it unseen. Then it fades and `on_done` lets the duel begin.
#[component]
pub fn SealCard(
    seal: SealDuel,
    on_done: impl Fn() + Copy + Send + Sync + 'static,
) -> impl IntoView {
    use std::time::Duration;
    let r = seal.rival;
    let leaving = RwSignal::new(false);
    // Timers may outlive the card: `try_` once it is gone.
    let done = move || {
        if leaving.try_get_untracked() == Some(false) {
            leaving.set(true);
            // Only while this card is still up: a later duel's card is not ours to end.
            set_timeout(
                move || {
                    if leaving.try_get_untracked().is_some() {
                        on_done()
                    }
                },
                Duration::from_millis(180),
            );
        }
    };
    // Its own time starts once the wipe into the duel (--dur-screen, 380 ms) has covered the screen.
    let hold = if seal.grand { 3380 } else { 2580 };
    set_timeout(done, Duration::from_millis(hold));
    // The press that accepted the challenge can still be on its way to the
    // window when the card mounts (a cut, under reduced motion): not ours.
    let born = window().performance().map_or(0.0, |p| p.now());
    let keys = window_event_listener(leptos::ev::keydown, move |e| {
        if e.time_stamp() > born
            && !e.repeat()
            && matches!(e.key().as_str(), "Enter" | " " | "Escape")
        {
            e.prevent_default();
            done();
        }
    });
    on_cleanup(move || keys.remove());
    let root = NodeRef::<leptos::html::Div>::new();
    // Focus comes to the card; once it is gone, the duel's own lost-focus
    // landing (main.rs) puts a key player on the hand.
    Effect::new(move |_| {
        if let Some(el) = root.get() {
            _ = el.focus();
        }
    });
    view! {
        <div node_ref=root class=format!("seal-card {}", seal_tone(&seal)) class:grand=seal.grand
            class:leaving=move || leaving.get() style=format!("--hold:{hold}ms") role="dialog" aria-modal="true"
            aria-labelledby="seal-card-h" tabindex="-1" on:click=move |_| done()>
            <div class="seal-card-stage">
                <div class="seal-card-hex" aria-hidden="true">
                    {region_motif(r.id).filter(|_| !seal.grand).map(|(d, filled)| view! {
                        <svg class="seal-card-motif" class:filled=filled viewBox="0 0 400 200" preserveAspectRatio="xMidYMid meet">
                            <path d=d />
                        </svg>
                    })}
                    <i></i>
                    <crate::campaign::Portrait id=r.id name=r.name />
                </div>
                <h2 id="seal-card-h">{seal.heading().get()}</h2>
                <p class="seal-card-who"><b>{r.name}</b><span>{r.title.get()}</span></p>
                {if seal.grand {
                    view! {
                        <p class="seal-card-seals" role="img" aria-label=tr("Your six seals", "Vos six sceaux")>
                            {campaign::RIVALS.iter().filter(|k| k.seal).enumerate().map(|(i, k)| view! {
                                <i style=format!("--i:{i}")><crate::campaign::Seal r=k earned=true /></i>
                            }).collect_view()}
                        </p>
                        // The stakes, as Marlo's card says his (#155).
                        <p class="seal-card-stakes">{tr(
                            format!("{} to take, and the title is yours", crate::campaign::prizes(r.prizes)),
                            format!("{} à prendre, et le titre est à vous", crate::campaign::prizes(r.prizes)),
                        )}</p>
                    }.into_any()
                } else {
                    // What is at stake, under the name (#155): the region's colours and the prizes to take.
                    view! {
                        <p class="seal-card-pips">
                            {r.colors.iter().map(|&c| view! { <Pip color=c /> }).collect_view()}
                        </p>
                        <p class="seal-card-stakes">{tr(
                            format!("{} to take, and the seal is yours", crate::campaign::prizes(r.prizes)),
                            format!("{} à prendre, et le sceau est à vous", crate::campaign::prizes(r.prizes)),
                        )}</p>
                    }.into_any()
                }}
            </div>
            <span class="seal-card-hold" aria-hidden="true"></span>
        </div>
    }
}

/// The first-time rule tip, beside the Hexon it concerns (pinned under the
/// history strip on a phone). It never blocks play; "Got it" or Escape dismisses it.
#[component]
pub fn RuleTip() -> impl IntoView {
    let ctl = expect_context::<Ctl>();
    let style = RwSignal::new(String::new());
    Effect::new(move |_| {
        let Some((tip, player)) = ctl.tip.get() else {
            return;
        };
        // On a phone the strip lies over the opponent's side: it folds away on its own.
        if window()
            .inner_width()
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(1024.0)
            <= 640.0
        {
            set_timeout(
                move || {
                    if ctl.tip.get_untracked().is_some_and(|(t, _)| t == tip) {
                        ctl.tip.set(None);
                    }
                },
                std::time::Duration::from_secs(8),
            );
        }
        request_animation_frame(move || {
            let w = window()
                .inner_width()
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(1024.0);
            let sel = match player {
                HUMAN => Some(".half.me .zone .hexon-card"),
                1 => Some(".half.opp .zone .hexon-card"),
                _ => None,
            };
            let rect = sel
                .and_then(|s| document().query_selector(s).ok().flatten())
                .map(|e| e.get_bounding_client_rect());
            style.set(match rect {
                _ if w >= 1180.0 => String::new(),
                Some(_) if w <= 640.0 => {
                    "left:6px;right:6px;top:calc(62px + env(safe-area-inset-top))".into()
                }
                Some(r) if r.right() + 330.0 < w => {
                    format!("left:{}px;top:{}px", r.right() + 18.0, r.top() + 4.0)
                }
                Some(r) => format!(
                    "left:{}px;top:{}px",
                    (r.left() - 318.0).max(8.0),
                    r.top() + 4.0
                ),
                None => "left:50%;top:40%;transform:translateX(-50%)".into(),
            });
        });
    });
    move || {
        let over = ctl
            .shown
            .with(|g| g.as_ref().is_some_and(|g| g.winner().is_some()));
        ctl.tip.get().filter(|_| !over).map(|(tip, _)| view! {
            <aside class="rule-tip" role="note" aria-labelledby="tip-title" style=move || style.get()
                on:keydown=move |e| { if e.key() == "Escape" { ctl.tip.set(None) } }>
                <h3 id="tip-title">{tip.title()}</h3>
                <p>{tip.text()}</p>
                <div>
                    <span>{tr("Rule tip. The duel menu shows them again.", "Astuce. Le menu du duel les remontre.")}</span>
                    <button on:click=move |_| ctl.tip.set(None)>{tr("Got it", "Compris")}</button>
                </div>
            </aside>
        })
    }
}

/// The duel menu: sound, the opponent's speed, tips, shortcuts, the duel's
/// details (its seed) and conceding.
#[component]
pub fn DuelMenu(
    open: RwSignal<bool>,
    #[prop(into)] on_leave: Callback<()>,
    leave_label: &'static str,
) -> impl IntoView {
    let ctl = expect_context::<Ctl>();
    let tips_reset = RwSignal::new(false);
    let copied = RwSignal::new(false);
    let close = NodeRef::<leptos::html::Button>::new();
    Effect::new(move |_| {
        if open.get() {
            if let Some(b) = close.get() {
                let _ = b.focus();
            }
        }
    });
    let tutorial = ctl.tutorial();
    move || {
        open.get().then(|| {
            let seed = ctl.seed.get_untracked();
            let prizes = ctl.setup.with_value(|s| s.as_ref().map_or(6, |s| s.prizes));
            view! {
                <div class="sheet-scrim" on:click=move |_| open.set(false)></div>
                <section class="drawer" role="dialog" aria-modal="true" aria-labelledby="menu-title"
                    on:keydown=move |e| { if e.key() == "Escape" { open.set(false) } }>
                    <header>
                        <h2 id="menu-title">{tr("Duel menu", "Menu du duel")}</h2>
                        <button class="icon-btn" node_ref=close aria-label=tr("Close", "Fermer") on:click=move |_| open.set(false)>
                            <svg class="ic" viewBox="0 0 24 24" aria-hidden="true"><path d="M6 6l12 12M18 6 6 18"/></svg>
                        </button>
                    </header>
                    <crate::audio::AudioSettings />
                    <fieldset class="seg">
                        <legend>{tr("Opponent's speed", "Vitesse de l'adversaire")}</legend>
                        <div class="seg-tray">
                        <label><input type="radio" name="speed" prop:checked=move || !ctl.fast.get()
                            on:change=move |_| { ctl.fast.set(false); crate::store::set_fast_opponent(false); } />{tr("Normal", "Normale")}</label>
                        <label><input type="radio" name="speed" prop:checked=move || ctl.fast.get()
                            on:change=move |_| { ctl.fast.set(true); crate::store::set_fast_opponent(true); } />{tr("Fast", "Rapide")}</label>
                        </div>
                    </fieldset>
                    <p class="fine">{tr("Only the pace changes. During their turn, hold the fast-forward button for even quicker play; every move stays in the history.",
                        "Seul le rythme change. Pendant leur tour, maintenez le bouton d'accélération\u{202f}; chaque coup reste dans l'historique.")}</p>
                    <button class="btn" on:click=move |_| { crate::tips::reset(); tips_reset.set(true) }>
                        {move || if tips_reset.get() { tr("Rule tips will show again", "Les astuces reviendront") } else { tr("Show rule tips again", "Remontrer les astuces") }}
                    </button>
                    // With a pad the duel is played by focus: say how (#69).
                    {move || crate::input::pad().then(|| {
                        use crate::input::{prompt, Ctrl};
                        view! {
                            <details>
                                <summary>{tr("Gamepad", "Manette")}</summary>
                                <dl class="keys">
                                    <dt><kbd>{prompt(Ctrl::Walk)}</kbd></dt><dd>{tr("Move between cards and buttons", "Passer d'une carte ou d'un bouton à l'autre")}</dd>
                                    <dt><kbd>{prompt(Ctrl::Act)}</kbd></dt><dd>{tr("Pick, play, confirm", "Choisir, jouer, valider")}</dd>
                                    <dt><kbd>{prompt(Ctrl::Cancel)}</kbd></dt><dd>{tr("Put the card back, close a panel", "Reposer la carte, fermer un panneau")}</dd>
                                    <dt><kbd>{prompt(Ctrl::Menu)}</kbd></dt><dd>{tr("This menu", "Ce menu")}</dd>
                                </dl>
                            </details>
                        }
                    })}
                    <details>
                        <summary>{tr("Keyboard shortcuts", "Raccourcis clavier")}</summary>
                        <dl class="keys">
                            <dt><kbd>"1"</kbd>" – "<kbd>"4"</kbd></dt><dd>{tr("Attack", "Attaquer")}</dd>
                            <dt><kbd>"P"</kbd></dt><dd>{tr("Use your Active's Power", "Pouvoir de votre Actif")}</dd>
                            <dt><kbd>"R"</kbd></dt><dd>{tr("Retreat", "Retraite")}</dd>
                            <dt><kbd>"E"</kbd></dt><dd>{tr("End turn (twice if you can still attack)", "Fin du tour (deux fois si vous pouvez encore attaquer)")}</dd>
                            <dt><kbd>"H"</kbd></dt><dd>{tr("Go to your hand", "Aller à votre main")}</dd>
                            <dt><kbd>"0"</kbd>" – "<kbd>"5"</kbd></dt><dd>{tr("With a card held: the Active (0) or a Bench place (1–5, from the left)", "Carte en main\u{a0}: l'Actif (0) ou une place du Banc (1–5, depuis la gauche)")}</dd>
                            <dt><kbd>"L"</kbd></dt><dd>{tr("The duel log", "Le journal du duel")}</dd>
                            <dt><kbd>"I"</kbd></dt><dd>{tr("Read the card", "Lire la carte")}</dd>
                            <dt><kbd>"M"</kbd></dt><dd>{tr("This menu", "Ce menu")}</dd>
                            <dt><kbd>"Esc"</kbd></dt><dd>{tr("Put the card back, close a panel", "Reposer la carte, fermer un panneau")}</dd>
                        </dl>
                    </details>
                    {(!tutorial).then(|| view! {
                        <details>
                            <summary>{tr("Duel details", "Détails du duel")}</summary>
                            <dl class="details">
                                <dt>{tr("Seed", "Graine")}</dt>
                                <dd><code>{seed}</code>
                                    <button class="btn ghost" on:click=move |_| {
                                        let _ = window().navigator().clipboard().write_text(&seed.to_string());
                                        copied.set(true);
                                    }>{move || if copied.get() { tr("Copied", "Copiée") } else { tr("Copy", "Copier") }}</button>
                                </dd>
                                <dt>{tr("Prizes", "Récompenses")}</dt><dd>{prizes}</dd>
                            </dl>
                            <p class="fine">{tr("The seed replays this exact shuffle. Add it to a bug report.", "La graine rejoue ce mélange exact. Joignez-la à un signalement de bug.")}</p>
                        </details>
                    })}
                    <div class="drawer-foot">
                        <button class="btn danger" on:click=move |_| { open.set(false); on_leave.run(()) }>{leave_label}</button>
                    </div>
                </section>
            }
        })
    }
}

/// A seal won, said with its name: "Seal of the Tide" becomes "The Tide's seal
/// is yours", « Sceau de la Marée » « Le sceau de la Marée est à vous ».
fn won_heading(h: sixfold_engine::T) -> String {
    let en = h.en.strip_prefix("Seal of the ").unwrap_or(h.en);
    tr(
        format!("The {en}'s seal is yours"),
        format!("Le s{} est à vous", h.fr.strip_prefix('S').unwrap_or(h.fr)),
    )
}

/// The result's line for a prize-out loss, from the duel's own prize count
/// (#155: it said "six" whatever the duel played to).
fn prized_out(n: usize) -> String {
    match n {
        1 => tr(
            "Your opponent took their one prize.".to_string(),
            "Votre adversaire a pris son unique Récompense.".to_string(),
        ),
        n => tr(
            format!("Your opponent took all {n} of their prizes."),
            format!("Votre adversaire a pris ses {n} Récompenses."),
        ),
    }
}

/// The type-weakness hint after a loss: `mine` of the player's `all` Hexons
/// are of the colour the opponent is weak to. None when the whole deck is
/// that colour already (#155): there is nothing to lead with instead.
fn weakness_hint(opp: &str, w: &str, mine: usize, all: usize) -> Option<String> {
    if mine == 0 {
        return Some(tr(
            format!("Most of {opp}'s Hexons are weak to {w}, and your deck has none: one {w} Hexon would double your damage."),
            format!("La plupart des Hexons de {opp} sont faibles face à {w}, et votre deck n'en a aucun\u{a0}: un Hexon {w} doublerait vos dégâts."),
        ));
    }
    (mine < all).then(|| tr(
        format!("Most of {opp}'s Hexons are weak to {w}: lead with your {w} Hexons ({mine} in your deck)."),
        format!("La plupart des Hexons de {opp} sont faibles face à {w}\u{a0}: menez avec vos Hexons {w} ({mine} dans votre deck)."),
    ))
}

/// After a lost duel, where the next one is (EN, FR). A Sleeper has no one to
/// talk to: it is challenged at its region's seal stone, by night.
fn another_go(t: &Duelist) -> (String, String) {
    let Some(keeper) = t.sleeper_keeper() else {
        return (
            format!("Talk to {} for another go.", t.name),
            format!("Reparlez à {} pour retenter votre chance.", t.name),
        );
    };
    (
        format!(
            "Come back by night to the seal stone of {}.",
            keeper.region.en
        ),
        format!(
            "Revenez de nuit à la pierre de sceau {}.",
            keeper.region_de()
        ),
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_lost_sleeper_duel_points_to_its_seal_stone_by_night() {
        use super::another_go;
        use sixfold_meta::duelists::{duelist, SLEEPERS};
        let lines: Vec<_> = SLEEPERS.iter().map(another_go).collect();
        assert_eq!(
            lines[0].0,
            "Come back by night to the seal stone of the Emberlands."
        );
        assert_eq!(
            lines[0].1,
            "Revenez de nuit à la pierre de sceau des Braisières."
        );
        assert_eq!(
            lines[1].1,
            "Revenez de nuit à la pierre de sceau de la Côte Salée."
        );
        assert_eq!(
            lines[2].1,
            "Revenez de nuit à la pierre de sceau du Bois-Profond."
        );
        let regions = [
            "the Emberlands",
            "the Saltreach",
            "the Deepgrove",
            "the Galewold",
            "the Stonebacks",
            "the Hushlands",
        ];
        for ((en, _), region) in lines.iter().zip(regions) {
            assert!(en.ends_with(&format!("of {region}.")), "{en}");
        }
        assert!(lines
            .iter()
            .all(|(en, fr)| !en.contains("Talk") && !fr.contains("Reparlez")));
        let route = duelist("t_finch").expect("a route duelist");
        assert_eq!(
            another_go(route).0,
            format!("Talk to {} for another go.", route.name)
        );
    }

    use super::{prized_out, weakness_hint, won_heading};
    use sixfold_engine::T;

    #[test]
    fn a_seal_won_is_said_with_a_verb() {
        assert_eq!(
            won_heading(T::new("Seal of the Tide", "Sceau de la Marée")),
            "The Tide's seal is yours"
        );
        sixfold_engine::set_lang(sixfold_engine::Lang::Fr);
        let fr = won_heading(T::new("Seal of the Tide", "Sceau de la Marée"));
        sixfold_engine::set_lang(sixfold_engine::Lang::En);
        assert_eq!(fr, "Le sceau de la Marée est à vous");
    }

    #[test]
    fn a_prize_out_loss_counts_the_duels_own_prizes() {
        assert_eq!(prized_out(3), "Your opponent took all 3 of their prizes.");
        assert_eq!(prized_out(6), "Your opponent took all 6 of their prizes.");
        assert_eq!(prized_out(1), "Your opponent took their one prize.");
    }

    #[test]
    fn a_whole_deck_of_the_colour_gets_no_lead_with_hint() {
        assert_eq!(weakness_hint("Marlo", "Storm", 20, 20), None);
        assert!(weakness_hint("Marlo", "Storm", 4, 20)
            .is_some_and(|h| h.contains("lead with your Storm Hexons (4")));
        assert!(weakness_hint("Marlo", "Storm", 0, 20).is_some_and(|h| h.contains("has none")));
    }
}
