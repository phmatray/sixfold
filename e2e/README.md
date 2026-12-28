# Browser tests

Playwright drives Chromium through the main journeys (new game and the guided duel, a duel to
the end, packs, deck editing, the world, the finale after the Warden, keyboard-only runs of each,
axe-core on every screen, one journey at phone size) against
a release build. Assertions read what the player sees (roles, labels, live regions) and what the
game saved (`sixfold.save.<n>` in localStorage). The journeys tagged `@webkit` also run in WebKit (on macOS its Tab reaches only text fields, so `moveTo` presses Option+Tab there, as Safari does),
the engine Safari and the macOS app draw with.

Specs import from `./helpers` only, never `@playwright/test` (CI checks): every journey then fails when
the page throws or logs an error (a Rust panic included), and the report notes its longest frame.

```bash
cd web && trunk build --release        # the suite serves web/dist
cd ../e2e && npm ci && npx playwright install chromium webkit --only-shell
npx playwright test                    # all journeys: desktop, phone and the @webkit ones
npx playwright test world --headed     # one spec, in a visible browser
PW_WEBKIT_ALL=1 npx playwright test --project webkit   # every journey in WebKit, before a release
PW_STALL_MS=1000 npx playwright test   # also fail on a frame held over 1 s (a GPU machine only)
npx playwright show-report             # after a CI failure: download the e2e-report artifact first
```

`node screens.mjs [url] [--out <dir>] [--only <scene,…>] [--lang en|fr|both] [--device desktop|phone|both]` (#365)
captures every screen and the world in English (`en-US`) and French (`fr-FR`), on desktop (1440×900) and phone
(390×844, touch). `url` defaults to `http://127.0.0.1:4173/` (`node serve.mjs 4173` on a fresh `web/dist`). Each
picture is `<out>/<lang>-<device>-<scene>.jpg`, `out` defaulting to `<tmpdir>/sixfold-screens`; none is committed.
The 14 scenes: `title`, `how-to-play`, `duel`, `decks`, `packs`, `collection`, `records`, `campaign`, `language` (the Settings
sheet; the EN/FR switch is in the title footer behind it), `world-day` (12:00), `world-night` (22:00), `world-map`,
`game-menu`, `credits` (from a champion's save): 56 pictures in all, about 8 minutes in a visible Chrome.
It exits 1 at the first scene whose landmark never shows, naming it, and 2 on an unknown scene or argument.

`node long-session.mjs [url] [--minutes 60] [--growth 20] [--slow 25] [--throttle 1]` (after the release build, #368)
asks whether the JS heap or the frame time creeps up over a long evening. Without `url` it serves `web/dist` on
`PW_PORT` (default 4404) and opens installed Chrome in a visible window. One new player, every map seen and every
waymark lit, warps once round the 21 outdoor maps of `web/world/atlas.json` as warm-up (about 2 minutes, on top of
`--minutes`), then hops every 20 s, every fifth hop by the world map's Waymarks. Every 5 minutes (twice in all under
10 minutes) it returns to Sixfold Meadow at 12:00 and records the JS heap after a forced GC and the median frame of
10 s; `buffers MB` (wasm memory and typed arrays) and the draw calls are printed only. It exits 0 when the last
window's heap is within `--growth` percent and its frame within `--slow` percent of the first window's, 1 when one
is over (`long-session: heap +X% > Y%`), the page logs an error, fast travel never arrives or three hops in a row
fail, and 2 on a bad argument. The frame is vsync-capped, so only a slowdown past 16.7 ms shows: `--throttle 4`
(a CPU N times slower) brings it closer to a phone. `caffeinate -dis node long-session.mjs` keeps a Mac awake.

`node perf-walkers.mjs` (after the release build) measures the frame with six people walking their
routines in Brightwell Square at night, on the phone viewport with the CPU slowed 4×, against the same
scene with nobody walking (#187). It opens installed Chrome in a visible window and only prints;
`--webkit` adds a WebKit run, `--runs N` and `--throttle N` change the defaults (5, 4), and
`--graphics off|low|high` saves that graphics tier first (#225; else Auto). Each run prints the tier
actually in force, since the world's frame-time probe may step High down to Low.

`node perf-night.mjs [url]` measures the same phone night frame on the Hub and Grove maps (`--ms`, `--graphics off|low|high`) (#259).
`node perf-night-ember-stone.mjs [--maps a,b] [--runs N]` (after the release build) reports the frame time at night (22:00) on the phone viewport with the CPU slowed 4x on the busiest map of a region (default `kilnmouth`, `anvilstead`; #264), and exits 1 when the main thread is busy over 16.7 ms a frame.
`node perf-night-tide-storm.mjs [url]` (after the release build) measures the phone night frame (390x844, CPU slowed 4x, 22:00) on the
Tide and Storm maps, one after the other, and exits 1 when a map's median main-thread time per frame is over 16.7 ms
(`--maps a,b`, `--runs N`, `--throttle N`, `--budget ms`; `PW_PORT` picks the port, so use a free one) (#268).
`node perf-night-world.mjs [url] [--maps a,b] [--runs 3] [--throttle 4] [--ms 8000] [--budget 16.7]` (after the release build, #358) measures the same phone night frame on the six busiest maps (`downs`, `rootholm`, `square`, `gullhaven`, `cinderwick`, `lanternmere`) and prints one row per map with the live point lights; it exits 1 when a map's busy p95 is over `--budget` or it has more than 6 live lights. `HEADLESS=1` runs it on SwiftShader, where the numbers are not worth reading against the budget

`node world-ld-pass.mjs [url] [out-dir] [--maps a,b]` (#366) runs the level-design overlays over every outdoor map in a **debug build** (`cd web && trunk build --dist dist-debug`; without `url` it serves `web/dist-debug` on `PW_PORT`, default 4404). At each map's arrivals (the spawn and the landing tile of every exit, from `ld-pass-plan.mjs`), by day (12:00) and by night (22:00), at 1440x900 and 390x844, it takes an overlay capture (`visibility`, `pois`, `links`, `lights`) and a clean one into git-ignored `e2e/ld-pass/`, and writes `report.json` with each layer's count and `lit`, the live point lights. It exits 1 when a warp never lands, a night stop has more than 6 lit lights, or the `links` count differs from the map's exits + warps. `HEADLESS=1` runs on SwiftShader.

`node life-clips.mjs [url]` records an ~8 s, 1920x1080, 60 fps MP4 of each region's ambient life (#190: critters,
perching birds, leaves, embers, Gullhaven's docking boat, the seal-site calm) by day with the HUD hidden, into
git-ignored `e2e/clips/`. Visible Chrome and ffmpeg needed; raw footage for AC7 of #115 and the beta trailer.
