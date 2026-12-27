// node --test web/world/shot-slot.test.mjs — a released debug hold hands the camera back like a shot's end (#401).
import test from "node:test";
import assert from "node:assert/strict";
import { shotSlot } from "./shot-slot.js";

const pose = { tx: 1, ty: 2, tz: 3 };
const scene = () => ({ pose: () => pose, done: new Promise(() => {}) });
const tick = () => new Promise((r) => setImmediate(r));
/** Whether `play`'s promise has resolved, after everything queued has run. */
const goesOn = (p) => {
  let on = false;
  p.then(() => (on = true));
  return async () => (await tick(), on);
};

test("releasing a drawn hold hands back from its last pose", () => {
  const seen = [], s = shotSlot((p) => seen.push(p));
  s.hold(pose), s.drawn(pose);
  s.hold(null);
  assert.deepEqual(seen, [pose]);
  assert.equal(s.isLive(), false);
});

test("releasing a hold never clears a scene shot that is playing", () => {
  const seen = [], s = shotSlot((p) => seen.push(p));
  s.play(scene()), s.drawn(pose);
  s.hold(null);
  assert.equal(s.isLive(), true);
  assert.deepEqual(seen, []);
});

test("a superseded shot's end is ignored", () => {
  const seen = [], s = shotSlot((p) => seen.push(p));
  const a = scene();
  s.play(a), s.play(scene()), s.drawn(pose);
  s.over(a);
  assert.equal(s.isLive(), true);
  assert.deepEqual(seen, []);
});

test("a shot is live only once its pose exists", () => {
  const s = shotSlot(() => {});
  let loaded = null;
  s.play({ pose: () => loaded, done: new Promise(() => {}) });
  assert.equal(s.isLive(), false);
  loaded = pose;
  assert.equal(s.isLive(), true);
});

test("a shot that ends before any frame drew it stays up until one does", async () => {
  const s = shotSlot(() => {});
  const on = goesOn(s.play({ pose: () => pose, done: Promise.resolve() }));
  assert.equal(await on(), false);
  s.drawn(pose);
  assert.equal(await on(), true);
});

test("a shot that failed to load is not waited for", async () => {
  const s = shotSlot(() => {});
  assert.equal(await goesOn(s.play({ pose: () => null, done: Promise.resolve() }))(), true);
});

test("an undrawn shot that is skipped or replaced by a hold is not waited for", async () => {
  for (const leave of [(s, a) => s.over(a), (s) => s.hold(pose)]) {
    const s = shotSlot(() => {});
    const a = { pose: () => pose, done: Promise.resolve() };
    const on = goesOn(s.play(a));
    leave(s, a);
    assert.equal(await on(), true);
  }
});
