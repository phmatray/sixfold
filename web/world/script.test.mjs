import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { pickEnterScript } from "./enter.js";

const map = JSON.parse(readFileSync(new URL("./maps/elder_ring.json", import.meta.url)));
const hero = { x: 22, z: 32 };
const holds = (flags) => (c) => !c.startsWith("beat:") ? !c.startsWith("won:") && !c.startsWith("lost:") : flags.includes(c);

test("the reveal plays while the keeper is unbeaten", () => {
  assert.equal(pickEnterScript(map, hero, holds([]))?.id, "reveal_elder_ring");
});

test("no reveal once the keeper is beaten", () => {
  assert.equal(pickEnterScript(map, hero, holds(["beat:bramble"])), undefined);
});

// #389: a `walk_in` script waits for a walk off a neighbour's edge; a load or a warp onto the same tile plays nothing.
test("a walk_in script plays on a walk-in only", () => {
  const meadow = JSON.parse(readFileSync(new URL("./maps/overworld.json", import.meta.url)));
  const road = { x: 26, z: 35 };
  const met = (c) => c !== "beat:x"; // flag:intro, not yet revealed
  assert.equal(pickEnterScript(meadow, road, met, true)?.id, "reveal_overworld");
  assert.equal(pickEnterScript(meadow, road, met), undefined);
});
