// node --test web/world/shot-slot.test.mjs — a released debug hold hands the camera back like a shot's end (#401).
import test from "node:test";
import assert from "node:assert/strict";
import { shotSlot } from "./shot-slot.js";

const pose = { tx: 1, ty: 2, tz: 3 };
const scene = () => ({ pose: () => pose });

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
  s.play({ pose: () => loaded });
  assert.equal(s.isLive(), false);
  loaded = pose;
  assert.equal(s.isLive(), true);
});
