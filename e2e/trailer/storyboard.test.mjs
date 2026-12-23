// Holds the trailer's storyboard.json to the rules in storyboard.mjs.
import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { check, keysOf } from "./storyboard.mjs";

const read = (path) => readFileSync(new URL(path, import.meta.url), "utf8");
const audioSrc = read("../../web/audio/audio.js");
const lifeClipsSrc = read("../life-clips.mjs");
const real = JSON.parse(read("./storyboard.json"));

const run = (sb) => check(sb, { audioSrc, lifeClipsSrc });
const copy = (edit) => {
  const sb = structuredClone(real);
  edit(sb);
  return sb;
};

test("the committed storyboard passes every rule", () => {
  assert.deepEqual(run(real), []);
});

test("a shot that moves the total off 60 seconds names the total", () => {
  const problems = run(copy((sb) => { sb.shots[0].seconds = 5; }));
  assert.ok(problems.some((p) => p.includes("61")), problems.join("\n"));
});

test("a caption of 33 characters is named", () => {
  const caption = "x".repeat(33);
  const problems = run(copy((sb) => { sb.shots[0].caption = caption; }));
  assert.ok(problems.some((p) => p.includes(caption)), problems.join("\n"));
});

test("an sfx that is not in audio.js is named", () => {
  const problems = run(copy((sb) => { sb.sfx[0].name = "boom"; }));
  assert.ok(problems.some((p) => p.includes("boom")), problems.join("\n"));
});

test("a protected name anywhere in the storyboard is named", () => {
  const problems = run(copy((sb) => { sb.shots[0].caption = "Pikachu"; }));
  assert.ok(problems.some((p) => p.includes("Pikachu")), problems.join("\n"));
});

test("a life-clips take that is not a clip in life-clips.mjs is named", () => {
  const problems = run(copy((sb) => { sb.takes.push({ name: "no-such-clip", by: "life-clips" }); }));
  assert.ok(problems.some((p) => p.includes("no-such-clip")), problems.join("\n"));
});

test("keysOf reads the sound and track names from audio.js", () => {
  const sfx = keysOf(audioSrc, "SFX");
  for (const k of ["ko", "flip", "rare", "fly", "seal", "sting"]) assert.ok(sfx.includes(k), k);
  const tracks = keysOf(audioSrc, "TRACKS");
  for (const k of ["title", "duel"]) assert.ok(tracks.includes(k), k);
});
