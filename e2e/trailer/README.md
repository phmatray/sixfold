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
node trailer/record.mjs http://127.0.0.1:4409/ [take ...]   # all four, or the named ones
```

Needs Google Chrome (headed: headless draws the world blank) and ffmpeg. `takes.mjs` holds one recipe per
take (`setup`, `play`, `seconds`); `takes.test.mjs` keeps them to the storyboard on CI. Clips land in
`e2e/clips/trailer/<take>.mp4` (git-ignored), 3840x2160 at 60 fps, `seconds` long. `SCALE` (default 2) sets
the output size over 1920x1080. Chrome's screencast draws at the viewport's CSS size whatever the device
scale factor, so a 4K clip is the 1080p frames upscaled; it is not extra detail.

| Take | Seconds | Drawn fps on the last local run |
|------|---------|---------------------------------|
| `title-menu` | 8 | 60 |
| `duel` | 60 (the seed-59 duel ends near 36 s, the last frame is held) | 33 |
| `booster-reveal` | 10 | 55 |
| `binder` | 6 | 44 (the page is still after the scroll, the last frame is held) |

The `duel` seed holds: two runs' frames at 4 s match (SSIM 0.997). The world takes are a sibling slice.

### Audio (to fill in)

### Remotion cut (to fill in)

### QA (to fill in)

### By-eye review (to fill in)
