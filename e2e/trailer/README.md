# Trailer

`storyboard.json` is the source of truth for the 60-second trailer: which takes exist, how long each
shot runs, what each caption says and where each sound lands. `storyboard.mjs` checks it against the
rules (60 seconds exactly, captions of 32 characters or fewer, real music and sound-effect names from
`web/audio/audio.js`, real clip names from `e2e/life-clips.mjs`), and `storyboard.test.mjs` runs those
checks on CI's `node --test` line.

## Sections

| Section | What it shows |
|---------|---------------|
| `hook` | The world is alive: meadow, coast, embers |
| `core` | A duel, from the first card to the last prize |
| `collection` | Boosters and the binder |
| `journey` | The inn, the keepers, the Warden |
| `close` | The title menu, then the end card |

Shots run in that section order. The end card is `close` in the storyboard, not a shot.

## Pipeline

1. **Takes**: `by: "trailer"` takes are recorded by `e2e/trailer/record.mjs` (`node trailer/record.mjs`); `by: "life-clips"` takes by `e2e/life-clips.mjs`.
2. **Audio**: the music and sound-effect cues in the storyboard are mixed onto the takes.
3. **Remotion**: the cut is assembled from the storyboard.
4. **QA**: the storyboard test and the output's length and caption checks.
5. **By-eye review**: a person watches the cut and tunes the `from` offsets.

### Takes

```
cd web && trunk build --release          # a release build: no autoplay or debug mode
cd e2e && node serve.mjs 4409 &
node trailer/record.mjs http://127.0.0.1:4409/ [take ...]   # all eight, or the named ones
```

Needs Google Chrome (run headless, on the GPU) and ffmpeg. `takes.mjs` holds one recipe per
take (`setup`, `play`, `seconds`); `takes.test.mjs` keeps them to the storyboard on CI. Clips land in
`e2e/clips/trailer/<take>.mp4` (git-ignored), 3840x2160 at 60 fps, `seconds` long. `SCALE` (default 2) sets
the device scale factor, 2 for 3840x2160: the layout stays 1920x1080 CSS pixels and every frame is drawn at
the full size, never scaled (the run fails on a frame of another size). The title screen's 3D backdrop is the
one exception: the game itself caps its pixel ratio at 1.5 (`web/world/title.js`).

The capture is one screenshot per frame (`recordFrames` in `e2e/capture.mjs`), because the screencast tops out
at the viewport's CSS size. Page time is faked (`page.clock`) and stepped 1/60 s per frame, with animation
frames and CSS animations stepped along, so no motion is skipped however slow the machine is. It costs about
130 ms a frame on an M1 Max (PNG screenshots cost 1.9 s, so frames are JPEG 95): a second of clip takes about
8 s, all eight takes about a quarter of an hour. A take's `play(page, wait)` waits with `wait(ms)`, which counts
page time; a take whose `play` has not finished when its clip does fails.

| Take | Seconds |
|------|---------|
| `title-menu` | 8 |
| `duel` | 60 (the seed-59 duel ends near 34 s, then holds on the result) |
| `booster-reveal` | 10 |
| `binder` | 6 |
| `meadow-routines` | 8 (Pip's and Wren's loops under the main path, midday) |
| `inn-upstairs` | 6 (Rootholm's inn: from the bed toward the west window) |
| `keeper-entrance` | 10 (Marlo's entrance on the Bellflats; his first line waits on screen) |
| `warden-entrance` | 12 (the sealed door's six bells, Sable through it, then her room) |

Each run prints what its takes cost; the fps under *Review* are from the
earlier screencast takes.

The `duel` seed holds: two runs' frames at 4 s match (SSIM 0.997). The four world takes start from a new save
edited to the right flags and tile, with the HUD hidden by CSS (`HIDE`). Talk boxes, their `Skip scene` button and
the `Saved` note are not in that list and can show. `qa.mjs` checks a finished render, not a take: check a take
with `ffprobe`.

### Audio

```
cd e2e && node serve.mjs 4409 &
node trailer/audio.mjs http://127.0.0.1:4409/    # the live site if no url is given
```

Only the game's own synthesis: `web/audio/audio.js` builds every note with WebAudio. An init script mirrors each
connection to the context's speakers into a `MediaStreamAudioDestinationNode`, so the game's mix (after its
compressor) is recorded by `MediaRecorder` in headless Chromium, with no change to the game. ffmpeg decodes each
recording to a 48 kHz stereo WAV in `e2e/clips/trailer/audio/` (git-ignored): `music-<track>.wav` (60 s) and
`sfx-<name>.wav` (3 s), one per distinct cue in `storyboard.json` (`audio-cues.mjs`, tested on CI). Needs
Chromium (`npx playwright install chromium`) and ffmpeg. Loudness is not normalised; a file whose peak never
passes -60 dB is reported `FAIL` (`flip` is a 60 ms tick, so its 3 s mean is low and a mean check would reject it).

| File | Mean volume on the last local run |
|------|-----------------------------------|
| `music-title` | -38.9 dB |
| `music-duel` | -38.8 dB |
| `sfx-ko` | -31.7 dB |
| `sfx-fly` | -53.0 dB |
| `sfx-flip` | -66.5 dB (peak -32 dB) |
| `sfx-rare` | -41.3 dB |
| `sfx-seal` | -29.7 dB |
| `sfx-sting` | -29.9 dB |

Both music files' RMS changes second to second (not one tone). Checked by numbers, not by ear.

### Remotion cut

`src/` is a [Remotion](https://www.remotion.dev) project with its own `package.json` and lockfile (nothing is added to
the web build or the e2e install). `src/timeline.mjs` turns `storyboard.json` into frames (tested on CI);
the React components only lay them out. Two compositions, `Trailer` (3840×2160) and `Trailer1080` (1920×1080),
both 60 fps and 3600 frames.

```sh
cd e2e/trailer && npm ci
npm run studio     # preview in the browser
npm run still      # out/still.png, frame 1530
npm run render     # out/trailer-2160p.mp4 and out/trailer-1080p.mp4, from the footage, then `master`
```

- **Placeholders** (default props, `studio` and `still`): a slate per shot with the take's name, no sound.
- **Footage** (`--props='{"footage":true}'`, what `render` passes): the takes and WAVs in `e2e/clips/`.
- **Stand-ins**, to check the footage mode with no take recorded:
  `npm run standins && TRAILER_CLIPS=out/standins npm run render`. Each take is a test pattern, with its name if your
  ffmpeg has `drawtext` (Homebrew's often does not; then only the hue tells takes apart).

`npm run master` (the last step of `render`) writes `out/trailer-*.mp4` from the `out/raw-*.mp4` renders, raising each mix by 20.5 dB and limits its peaks, video untouched,
the game's own mix comes out near -33 LUFS and volume alone cannot reach -14 without clipping.

Remotion is free for individuals and companies of up to three people; a bigger company needs a
[licence](https://www.remotion.pro/license).

## Review

First masters, rendered 2026-12-28 (#380). The build filmed is `9d11cb8`, a release build served by
`node serve.mjs 4409`. The owner signed the by-eye checklist off on 2026-12-28 (PR #498), title menu's
"Version 1.13.0" included.

| Take | Frames drawn | fps |
|------|--------------|-----|
| `fernhollow-rabbits-leaves` | 479 over 8.0 s | 60 |
| `gullhaven-boat-docking` | 479 over 8.0 s | 60 |
| `cinderwick-lizards-embers` | 479 over 8.0 s | 60 |
| `meadow-routines` | 460 over 7.9 s | 58 |
| `inn-upstairs` | 359 over 6.0 s | 60 |
| `keeper-entrance` | 549 over 10.0 s | 55 |
| `warden-entrance` | 667 over 12.0 s | 56 |
| `title-menu` | 479 over 8.0 s | 60 |
| `duel` | 1191 over 35.5 s | 34 |
| `booster-reveal` | 541 over 10.0 s | 54 |
| `binder` | 26 over 0.5 s (the page is still, the last frame is held) | 53 |

`node qa.mjs out/trailer-2160p.mp4 out/trailer-1080p.mp4`:

```
ok   out/trailer-2160p.mp4 duration 60.01 s
ok   out/trailer-2160p.mp4 size 3840x2160
ok   out/trailer-2160p.mp4 fps 60/1
ok   out/trailer-2160p.mp4 codec h264/aac
ok   out/trailer-2160p.mp4 loudness -14.3 LUFS, -2 dBTP
ok   out/trailer-2160p.mp4 flashes 0 in 1 s
ok   out/trailer-1080p.mp4 duration 60.01 s
ok   out/trailer-1080p.mp4 size 1920x1080
ok   out/trailer-1080p.mp4 fps 60/1
ok   out/trailer-1080p.mp4 codec h264/aac
ok   out/trailer-1080p.mp4 loudness -14.3 LUFS, -2 dBTP
ok   out/trailer-1080p.mp4 flashes 0 in 1 s
```

Two steps of the pipeline failed on that machine and were worked around without changing the scripts (#499):
`gullhaven-boat-docking` was recorded from a temporary copy of `life-clips.mjs` waiting for `boats.length >= 1`,
and Remotion was run with `--chrome-mode=chrome-for-testing`.
Both are fixed since: the clip waits for `boats.length >= 1`, and `remotion.config.ts` sets that Chrome mode
(Remotion downloads Chrome for Testing on first use).
