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

1. **Takes**: `by: "trailer"` takes are recorded by `e2e/trailer/record.mjs` (a later step); `by: "life-clips"` takes by `e2e/life-clips.mjs`.
2. **Audio**: the music and sound-effect cues in the storyboard are mixed onto the takes.
3. **Remotion**: the cut is assembled from the storyboard.
4. **QA**: the storyboard test and the output's length and caption checks.
5. **By-eye review**: a person watches the cut and tunes the `from` offsets.

### Takes (to fill in)

### Audio (to fill in)

### Remotion cut (to fill in)

### QA (to fill in)

### By-eye review (to fill in)
