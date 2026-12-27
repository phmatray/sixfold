import { test } from "node:test";
import assert from "node:assert/strict";
import { startTile } from "./start.js";

// A corridor to a door at x=0; rubble at x=3 shuts the pocket x=4..5 in until its flag is set.
const world = (flag, { npc = null } = {}) => ({
  blocked: (x, z) => z !== 0 || x < 1 || x > 5 || (x === 3 && !flag),
  npcAt: (x) => x === npc,
  climb: () => true,
  drop: () => false,
  exitAt: () => null,
  warps: new Map([["0,0", {}]]),
});
const map = { spawn: { x: 1, z: 0, facing: "e" } };
const saved = { x: 5, z: 0, facing: "w" };

test("a saved tile in a sealed pocket falls back to the spawn", () => {
  assert.equal(startTile(world(false), saved, map), map.spawn);
});

test("the same tile with the rubble cleared is kept", () => {
  assert.equal(startTile(world(true), saved, map), saved);
});

test("a blocked tile, a person's tile and no saved tile give the spawn", () => {
  assert.equal(startTile(world(false), { x: 3, z: 0 }, map), map.spawn);
  assert.equal(startTile(world(true, { npc: 5 }), saved, map), map.spawn);
  assert.equal(startTile(world(true), undefined, map), map.spawn);
});

test("a way out of its own keeps a pocket: a lift", () => {
  assert.equal(startTile(world(false), saved, { ...map, lifts: [{ x: 6, z: 0 }] }), saved);
});

test("an edge exit, a rope, a person's warp and a drop are ways out too", () => {
  const pocket = world(false);
  assert.equal(startTile({ ...pocket, exitAt: (x) => (x === 6 ? {} : null) }, saved, map), saved);
  const talks = { x: 6, z: 0, dialogue: [{ do: ["warp:quarry:1:1:s"] }] };
  assert.equal(startTile(pocket, saved, { ...map, interactions: [talks] }), saved);
  assert.equal(startTile(pocket, saved, { ...map, npcs: [talks] }), saved);
  const ledge = { ...pocket, climb: (ax, az, bx) => ax !== 4 || bx !== 3, drop: () => false, blocked: (x, z) => z !== 0 || x < 1 || x > 5 };
  assert.equal(startTile(ledge, saved, map), map.spawn, "a ledge holds");
  assert.equal(startTile({ ...ledge, drop: (ax, az, bx) => ax === 4 && bx === 3 }, saved, map), saved, "a hop down gets out");
});
