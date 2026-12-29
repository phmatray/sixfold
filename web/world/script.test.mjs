import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { pickEnterScript } from "./enter.js";

const map = JSON.parse(readFileSync(new URL("./maps/elder_ring.json", import.meta.url)));
const hero = { x: 22, z: 32 };
// Each `&` term, `!` negating it: flags, wins and losses hold only if listed; anything else is met.
const holds = (listed) => (c) =>
  c.split("&").map((t) => t.trim()).every((t) => {
    const not = t.startsWith("!"), term = not ? t.slice(1) : t;
    return (/^(flag|beat|won|lost):/.test(term) ? listed.includes(term) : true) !== not;
  });

test("the reveal plays while the keeper is unbeaten", () => {
  assert.equal(pickEnterScript(map, hero, holds([]))?.id, "reveal_elder_ring");
});

test("no reveal once the keeper is beaten", () => {
  assert.equal(pickEnterScript(map, hero, holds(["beat:bramble"])), undefined);
});

// #311: a Sleeper's duel won and its copy not yet given.
test("the wake plays once the Sleeper is beaten, and not once it has given its copy", () => {
  const won = ["beat:bramble", "flag:sleeper_grove"];
  assert.equal(pickEnterScript(map, hero, holds(won))?.id, "wake_sleeper_grove");
  assert.equal(pickEnterScript(map, hero, holds([...won, "flag:woke_grove"])), undefined);
});

// #389: a `walk_in` script waits for a walk off a neighbour's edge; a load or a warp onto the same tile plays nothing.
test("a walk_in script plays on a walk-in only", () => {
  const meadow = JSON.parse(readFileSync(new URL("./maps/overworld.json", import.meta.url)));
  const road = { x: 26, z: 35 };
  const met = (c) => c !== "beat:x"; // flag:intro, not yet revealed
  assert.equal(pickEnterScript(meadow, road, met, true)?.id, "reveal_overworld");
  assert.equal(pickEnterScript(meadow, road, met), undefined);
});
