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
  assert.ok(problems.some((p) => p.includes("add up to 61 s")), problems.join("\n"));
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
  assert.ok(
    problems.some((p) => p.includes("no-such-clip") && p.includes("not a clip in e2e/life-clips.mjs")),
    problems.join("\n"),
  );
});

test("keysOf reads the sound and track names from audio.js", () => {
  const sfx = keysOf(audioSrc, "SFX");
  for (const k of ["ko", "flip", "rare", "fly", "seal", "sting"]) assert.ok(sfx.includes(k), k);
  const tracks = keysOf(audioSrc, "TRACKS");
  for (const k of ["title", "duel"]) assert.ok(tracks.includes(k), k);
});

// One copy-and-break per rule the Spec lists: each must be named by the checker.
const cases = [
  ["fps is not 60", (sb) => { sb.fps = 30; }, /fps is 30/],
  ["a music track not in TRACKS", (sb) => { sb.music[0].track = "boom"; }, /music track "boom"/],
  ["a music cue past the cut", (sb) => { sb.music[2].at = 60; }, /music "title" at 60 is outside/],
  ["a music cue before the cut", (sb) => { sb.music[0].at = -1; }, /music "title" at -1 is outside/],
  ["an sfx cue past the cut", (sb) => { sb.sfx[5].at = 60; }, /sfx "sting" at 60 is outside/],
  ["seconds is not 60", (sb) => { sb.seconds = 59; }, /seconds is 59, want 60/],
  ["a shot without seconds", (sb) => { delete sb.shots[0].seconds; }, /add up to NaN/],
  ["the words Game Freak", (sb) => { sb.shots[0].caption = "Game Freak"; }, /protected term: "Game Freak"/],
  ["the words Creatures Inc", (sb) => { sb.shots[0].caption = "Creatures Inc"; }, /protected term: "Creatures Inc"/],
  ["the word Nintendo", (sb) => { sb.shots[0].caption = "Nintendo"; }, /protected term: "Nintendo"/],
  ["the word Pokémon", (sb) => { sb.shots[0].caption = "Pokémon"; }, /protected term: "Pokémon"/],
  ["a close string with a non-ASCII letter", (sb) => { sb.close.title = "Café"; }, /outside printable ASCII/],
  ["music out of order", (sb) => { sb.music.reverse(); }, /not sorted/],
  ["an sfx cue outside the cut", (sb) => { sb.sfx[0].at = -1; }, /sfx "ko" at -1/],
  ["a shot out of section order", (sb) => { sb.shots[0].section = "close"; }, /after a later section/],
  ["an unknown section", (sb) => { sb.shots[0].section = "intro"; }, /has section "intro"/],
  ["a section with no shot", (sb) => { sb.shots = sb.shots.filter((s) => s.section !== "journey"); }, /no shot in section "journey"/],
  ["a take declared twice", (sb) => { sb.takes.push({ name: "duel", by: "trailer" }); }, /take "duel" is declared twice/],
  ["a take with an unknown by", (sb) => { sb.takes[0].by = "phone"; }, /has by "phone"/],
  ["a shot naming an undeclared take", (sb) => { sb.shots[0].take = "nope"; }, /take "nope", which is not in takes/],
  ["a take used by no shot", (sb) => { sb.takes.push({ name: "spare", by: "trailer" }); }, /take "spare" is used by no shot/],
  ["a caption with a non-ASCII letter", (sb) => { sb.shots[0].caption = "Café"; }, /outside printable ASCII/],
  ["a close string over 32 characters", (sb) => { sb.close.where = "x".repeat(33); }, /33 characters/],
  ["the studio changed", (sb) => { sb.close.studio = "Someone"; }, /close.studio is "Someone"/],
  ["the badge changed", (sb) => { sb.close.badge = "Alpha"; }, /close.badge is "Alpha"/],
];
test("the allowed · and — pass", () => {
  assert.deepEqual(run(copy((sb) => { sb.close.where = "a · b — c"; })), []);
});

test("a caption of exactly 32 characters passes", () => {
  assert.deepEqual(run(copy((sb) => { sb.shots[0].caption = "x".repeat(32); })), []);
});

for (const [name, edit, want] of cases) {
  test(`${name} is named`, () => {
    const problems = run(copy(edit));
    assert.ok(problems.some((p) => want.test(p)), problems.join("\n") || "no problem reported");
  });
}
