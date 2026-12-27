// Holds the trailer's take recipes (takes.mjs) to the storyboard: every by: "trailer" take has one, and no other.
import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { CHROME, CHROME_SELECTORS, TAKES } from "./takes.mjs";

// Each hidden class must exist in the game's source, so a renamed class fails here rather than hiding nothing.
test("the recording hides every Skip button, the Saved note and every toast, by a class the game draws", () => {
  const src = ["../../web/src/world.rs", "../../web/src/world/sheets.rs", "../../web/src/packs.rs", "../../web/src/saves.rs", "../../web/src/achievements.rs", "../../web/index.html"]
    .map((p) => readFileSync(new URL(p, import.meta.url), "utf8")).join("\n");
  for (const sel of CHROME_SELECTORS) {
    assert.ok(src.includes(sel.slice(1)), `no game source draws ${sel}`);
  }
  assert.ok(CHROME.endsWith("{display:none!important}"));
});

const storyboard = JSON.parse(readFileSync(new URL("./storyboard.json", import.meta.url), "utf8"));
const trailerTakes = new Set(storyboard.takes.filter((t) => t.by === "trailer").map((t) => t.name));

test("every by: \"trailer\" take of the storyboard has a recipe, and no other", () => {
  assert.deepEqual(Object.keys(TAKES).sort(), [...trailerTakes].sort());
});

for (const name of ["title-menu", "duel", "booster-reveal", "binder", "meadow-routines", "inn-upstairs", "keeper-entrance", "warden-entrance"]) {
  test(`${name} is a recipe`, () => assert.ok(name in TAKES, `TAKES lacks "${name}"`));
}

for (const [name, take] of Object.entries(TAKES)) {
  test(`${name} is a take the storyboard declares with by: "trailer"`, () => {
    assert.ok(trailerTakes.has(name), `"${name}" is not a by: "trailer" take of storyboard.json`);
  });
  test(`${name} has a length and both steps`, () => {
    assert.ok(take.seconds > 0, `${name}: seconds must be positive`);
    assert.equal(typeof take.setup, "function", `${name}: setup`);
    assert.equal(typeof take.play, "function", `${name}: play`);
  });
}
