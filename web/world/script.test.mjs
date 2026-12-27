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
