// The CDP screencast recorder shared by life-clips.mjs and the trailer's take runner (#209).
//
// Frames stream to a temp folder as Chrome draws them, so a long take never holds its JPEGs in memory. The
// frames carry timestamps, so ffmpeg rebuilds a steady 60 fps clip from whatever the machine really drew.
// Imports only node:* modules, so `node --test` loads it on CI without Playwright installed.
import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

// The ffmpeg concat-demuxer text for frames at `stamps` (seconds, ascending) named `names`.
export function concatList(stamps, names) {
  if (stamps.length < 2) throw new Error("the screencast drew no frames");
  const list = names.map((name, i) => {
    const next = stamps[i + 1] ?? stamps[i] + 1 / 60;
    return `file '${name}'\nduration ${(next - stamps[i]).toFixed(5)}`;
  });
  list.push(`file '${names.at(-1)}'`); // concat ignores the last duration without a repeat
  return list.join("\n");
}
