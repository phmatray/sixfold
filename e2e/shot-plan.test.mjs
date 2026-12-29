// The spots e2e/world-shots.mjs warps to, checked against the real maps: a map's terrain re-blocked under a spot
// fails here instead of as a warp that never lands at screenshot time (#350). Props aren't checked.
import { test } from "node:test";
import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { REGIONS, pick, outPath, defaultOut } from "./shot-plan.mjs";

const mapUrl = (map) => new URL(`../web/world/maps/${map}.json`, import.meta.url);

test("every region has spots and both hours", () => {
  assert.deepEqual(Object.keys(REGIONS), ["hub", "ember", "grove", "stone", "storm", "tide", "dream"]);
  for (const r of Object.values(REGIONS)) {
    assert.ok(r.spots.length);
    assert.deepEqual(Object.keys(r.hours).sort(), ["day", "night"]);
  }
  assert.deepEqual(Object.keys(REGIONS.dream.hours), ["night", "day"]); // Dream is awake at night
});

test("every spot stands on open ground of an outdoor map", () => {
  for (const s of pick("all")) {
    const where = `${s.region} ${s.map} [${s.at}]`;
    assert.ok(existsSync(mapUrl(s.map)), `${where}: no such map`);
    const map = JSON.parse(readFileSync(mapUrl(s.map), "utf8"));
    assert.ok(!map.light?.indoor, `${where}: indoor map`);
    const tile = map.tiles[s.at[1]]?.[s.at[0]];
    assert.ok(tile !== undefined, `${where}: out of bounds`);
    // Props aren't counted: the same first cut as meta/tests/save_fixtures.rs's open_ground.
    assert.ok(!"~#fWV".includes(tile), `${where}: on a '${tile}' tile`);
  }
});

test("pick keeps each spot's number in a retake", () => {
  assert.deepEqual(pick("dream", "lanternmere").map((s) => s.i), [3, 4]);
  assert.deepEqual(pick("dream", "hushlane,moonwell").map((s) => s.i), [0, 1, 2, 5, 6]);
  assert.deepEqual([...new Set(pick("all").map((s) => s.region))], Object.keys(REGIONS));
  assert.throws(() => pick("nowhere"), /unknown region "nowhere".*hub.*dream/);
});

test("shots land inside the out-dir, with or without a trailing slash", () => {
  const spot = { map: "a", i: 1 };
  assert.equal(outPath("/tmp/x", spot, "day", "phone"), join("/tmp/x", "a-1-day-phone.jpg"));
  assert.equal(outPath("/tmp/x/", spot, "day", "phone"), join("/tmp/x", "a-1-day-phone.jpg"));
  assert.ok(!defaultOut().includes("%"));
});
