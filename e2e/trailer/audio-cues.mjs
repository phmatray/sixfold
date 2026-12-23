// The distinct music tracks and sound effects the storyboard asks for, in first-cue order. No imports, so CI
// loads it without Playwright (audio.mjs records one WAV per name).
const distinct = (cues, key) => [...new Set([...cues].sort((a, b) => a.at - b.at).map((c) => c[key]))];

export const cues = (sb) => ({ music: distinct(sb.music ?? [], "track"), sfx: distinct(sb.sfx ?? [], "name") });
