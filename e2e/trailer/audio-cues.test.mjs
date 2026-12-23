import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { cues } from "./audio-cues.mjs";

test("the committed storyboard asks for these tracks and effects", () => {
  const sb = JSON.parse(readFileSync(new URL("./storyboard.json", import.meta.url), "utf8"));
  assert.deepEqual(cues(sb), { music: ["title", "duel"], sfx: ["ko", "fly", "flip", "rare", "seal", "sting"] });
});

test("a repeated track is listed once, in first-cue order", () => {
  const sb = { music: [{ track: "duel", at: 0 }, { track: "title", at: 5 }, { track: "duel", at: 9 }], sfx: [] };
  assert.deepEqual(cues(sb), { music: ["duel", "title"], sfx: [] });
});
