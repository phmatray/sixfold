# Rights record (2.0)

Everything Sixfold ships is original or licensed. One row per kind of shipped material. Sixfold's own
code is MIT (`LICENSE`). Only the rules and mechanics of the card game it is inspired by are implemented.

| Material | What ships | Licence or origin | Where it is checked |
|---|---|---|---|
| Rust crates | The crates compiled into the WebAssembly build | MIT, Apache-2.0, Zlib, BSL-1.0, CC0-1.0, Unicode-3.0 or Unlicense | The `LICENCES` table in `web/src/credits.rs`, against `cargo tree -p sixfold-web --target wasm32-unknown-unknown -e normal -f '{p} {l}'` |
| three.js and postprocessing | `web/vendor/`: three.js, postprocessing, N8AO and the Theatre.js core bundle | MIT (three.js), Zlib (postprocessing), CC0-1.0 (N8AO), Apache-2.0 (Theatre.js core, its error messages reworded) | `web/vendor/three/LICENSE` and the `LICENSE` beside each of the others, plus `web/vendor/theatre/NOTICE`; `tools/vendor-three.sh`, `tools/vendor-theatre.sh` |
| Fonts | Bricolage Grotesque, Atkinson Hyperlegible | SIL Open Font License 1.1 | `web/fonts/OFL-*.txt` |
| Models and props | The `.glb` models and ground textures of the world, the rivals' portraits | Original, built by script in Blender | `web/world/ASSETS.md`, `web/world/ASSETS_V13.md`, `tools/blender/` |
| Card art | `web/cards/` and the booster packs in `web/packs/` | Generated locally with FLUX 3 Image Klein from hand-written captions; its community licence allows the pictures in this free, non-commercial game (re-check before any commercial use) | `tools/art/README.md`, `tools/art/prompts.json`, `tools/art/packs.json` |
| Logo and icons | `web/brand/`, `web/icons/`, the favicons and `web/social-preview.png` | Original, made for Sixfold | those files |
| Music and sound | Every track and effect | Original and procedural: synthesised with WebAudio, nothing sampled | `web/audio/audio.js`, bound by `web/src/audio.rs` |
| Names | NPCs, places, Hexons, cards and dialogue | Original; no name on the deny-list in the Rust and JSON of `engine/src`, `meta/src`, `web/src`, nor in the `.js`, `.json`, `.html` and `.webmanifest` text of `web/world`, `web/audio`, `web/index.html` and `web/manifest.webmanifest` | `cargo test -p sixfold-meta --test denylist` (`tools/name-denylist.txt`) |
| Game data | No ROM, save, state, archive, `.blend` or file over 2 MB | Nothing from another game is in the repository | `scripts/check-no-game-data.sh`, run by CI |

**Theatre.js core bundle (`web/vendor/theatre/core.js`).** Besides `@theatre/core` and
`@theatre/dataverse` (both Apache-2.0), the bundle inlines these packages, as the upstream dist of
`@theatre/core` and `@theatre/dataverse` do: `lodash-es` (MIT), `immer` (MIT), `fast-deep-equal` (MIT),
`levenshtein-edit-distance` (MIT), `propose` (MIT) and `timing-function` (MIT). Their copyright and permission
notices must ship: MIT requires them in all copies or substantial portions of the software, and the game serves
that code to every player. `tools/vendor-theatre.sh` writes them to `web/vendor/theatre/NOTICE`, beside
`core.js`, from the versions whose sources equal those in the sourcemap of `@theatre/core` 0.7.2 (listed in
the script and in `NOTICE`). `core.js` itself is built with `--legal-comments=none`: the upstream dist carries
only a header comment for `lodash-es`, so keeping legal comments would not include the licences.

Taken on 2026-12-28 at commit `f65b3f0` of `main`, with the changes of #367.
