import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { timeline } from "./src/timeline.mjs";

const real = JSON.parse(readFileSync(new URL("./storyboard.json", import.meta.url), "utf8"));
const sh = (seconds) => ({ take: "a", from: 0, seconds, section: "hook" });
const mini = { fps: 60, seconds: 3, shots: [sh(1.5), sh(0.25), sh(0.25)], close: { title: "T", seconds: 1 }, music: [{ track: "x", at: 0 }, { track: "y", at: 1 }], sfx: [{ name: "s", at: 0.5 }] };

test("the committed storyboard fills 3600 frames", () => {
  const t = timeline(real);
  assert.equal(t.durationInFrames, 3600);
  assert.equal(t.shots.length, 14);
  assert.equal(t.shots[0].startFrame, 0);
  assert.equal(t.shots[0].durationInFrames, 240);
  assert.equal(t.close.startFrame, 3060);
  assert.equal(t.close.durationInFrames, 540);
});

test("a small storyboard has start frames 0, 90, 105 and the close at 120", () => {
  const t = timeline(mini);
  assert.deepEqual(t.shots.map((s) => s.startFrame), [0, 90, 105]);
  assert.equal(t.close.startFrame, 120);
  assert.deepEqual(t.music.map((m) => [m.startFrame, m.durationInFrames]), [[0, 60], [60, 120]]);
  assert.deepEqual(t.sfx, [{ name: "s", startFrame: 30 }]);
});

test("frames that do not add up throw", () => {
  const short = { ...real, shots: real.shots.slice(0, -1).map((s, i) => (i === 0 ? { ...s, seconds: s.seconds - 1 } : s)) };
  assert.throws(() => timeline(short), /3600/);
});
