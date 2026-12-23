# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## What this is

A from-scratch, clean-room trading card game written in **Rust**, compiled to **WebAssembly** and run in the browser via **Leptos** (CSR), with a modern UI/UX.

## Legal scope (hard constraint)

Only the game's **rules and mechanics** are implemented here — those are not copyrightable. Do **not** add Nintendo / Game Freak / The Pokémon Company assets (card art, flavor text, official data tables) to the codebase or any shipped build. A reference `.gbc` ROM may sit in the repo root for local study only; it is git-ignored (`*.gbc`) and must never be committed. All card names/content in the app are original or placeholder.

## Commands

Toolchain is **rustup** (not Homebrew rust). CI installs the floating `stable` (`dtolnay/rust-toolchain@stable`),
which can be newer than the local one and bring new clippy lints. When CI's lint is red on code the PR didn't
touch, compare `rustc --version` with the CI log and run `cargo +<that version> clippy …` locally. rustup is keg-only at `/opt/homebrew/opt/rustup/bin`; if a shell can't find `cargo`/`rustc`, that path (plus `$HOME/.cargo/bin`) is missing from PATH — it's appended in `~/.zshrc`.

```bash
# Run the web app (first build is slow ~2min; serves on http://localhost:8080)
cd web && trunk serve

# Production build -> web/dist
cd web && trunk build --release

# Test the rules engine and the game around it (host-native, fast)
cargo test -p sixfold-engine -p sixfold-meta

# Run a single engine test by name
cargo test -p sixfold-engine draw_moves_card_from_deck_to_hand
```

## Architecture

Cargo workspace, four crates with one-way dependencies `web -> meta -> engine`, `web -> engine` and `desktop -> web/dist`:

- **`engine/`** (`sixfold-engine`) — the rules core: the duel, the card set, the prebuilt decks, the AI and the scripted tutorial duel. **Pure Rust with no WASM or UI dependencies**. This is the invariant that makes the game logic unit-testable on the host without a browser. Keep all game rules, state transitions, and card models here; never pull `leptos`, `wasm-bindgen`, or DOM concerns into this crate. Its `testkit` feature exposes the test cards and helpers to `meta`'s tests only (a dev-dependency), never to a shipped build.
- **`meta/`** (`sixfold-meta`) — the game around the duel: campaign, world progress (`overworld`), shop, boosters, collection and deck lists, deck builder and doctor, profile, stats and saves. Same rule: pure Rust, no WASM or UI dependencies. It uses the engine's public API only; never make `engine` depend on it.
- **`web/`** — the Leptos CSR app. Depends on `engine` and `meta` by path and renders their types. Built by Trunk, whose entry point is `web/index.html` (not `main.rs` directly) — the `data-trunk` link tags there pull in `style.css` and the wasm bundle.
- **`desktop/`** — the desktop app (Tauri v2): `web/dist` in a native window, no game code of its own. It needs a built `web/dist` (and WebKitGTK on Linux) to compile, so it is left out of `default-members` and of CI's workspace clippy; `.github/workflows/desktop.yml` builds and lints it. Run `cargo tauri dev` / `cargo tauri build` from the repo root.

When adding game logic, the model lives in `engine` (a duel rule) or `meta` (campaign, world, economy, saves) with a unit test; the UI in `web` consumes it. A change that needs a browser to verify belongs in `web`; a change you can assert with plain Rust belongs in `engine` or `meta`.

## Debug tooling

Reach for these before reading `world.js` to diagnose a world or duel bug, and extend them when a task needs more
(debug builds only, never in the release bundle). All but the last need a debug build: `cd web && trunk serve`.

- `?debug` — eight level-design overlays (`web/world/debug.js`, drawn from `ld.js`, the analysis `tools/check-maps.mjs`
  shares): keys 1–8, 0 for a clean capture; from the console or a test, `await el.sixfoldDebug(["visibility", "pois"])` (it returns `{ on, clean, counts, lit }`; `lit` is the live point lights).
- `?edit` — the in-game map editor (`web/world/editor.js`); `?edit&studio` authors camera shots with Theatre Studio
  (run `tools/theatre-dev.sh` first; see `docs/WORLD_DESIGN.md`, *Authoring a shot*).
- `?trials` — the field-puzzle hall (`docs/PUZZLES.md`).
- `?autoplay` — the Hard AI plays your seat too, to watch whole duels or reach the credits.
- `sixfoldAudio.debug().levels` — each audio group's level in dBFS.
- Placement: the `sixfold-placement` MCP server (`.mcp.json`, `tools/placement-mcp.mjs`) lists, explains, fixes and
  waives `tools/placement.rules` findings; `node tools/placement-review.mjs` is the same review in a browser
  (http://localhost:8095).

## Game design reference

The owner's design reference is Jesse Schell, **_The Art of Game Design: A Book of Lenses_**. Judge and explain design
work (puzzles, the world, the duel, rewards, progression) through its lenses, naming the ones you use (e.g. the Lens of
the Puzzle and its ten principles, Challenge, Flow, Curiosity, Reward, Visible Progress, Parallelism, the Pyramid).
Level-design rules of our own are in `docs/LEVEL_DESIGN.md`; the field-puzzle prototype's in `docs/PUZZLES.md`.

## Releases

Public repo `phmatray/sixfold`, deployed to https://phmatray.github.io/sixfold/ after CI passes on `main`.
Releases are cut by **release-please** from **Conventional Commits** (`feat:`, `fix:`, `docs:`, `ci:`, `chore:` …),
so commit messages and squash-merged PR titles must follow that form. A new minor version is cut after every **3 merged
`feat:`/`fix:` PRs** (`docs:`, `chore:`, `ci:` don't count); open every PR as a **draft** as soon as the branch has
work. The plan per version is in `docs/ROADMAP.md`. Renovate keeps dependencies current (`renovate.json`).
`scripts/check-no-game-data.sh` runs in CI and fails if a ROM, save, state, archive, `.blend` or any file over 2 MB is tracked.
