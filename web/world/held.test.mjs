import test from "node:test";
import assert from "node:assert/strict";
import { nextDirs } from "./held.js";

test("two crossing keys alternate, one step each", () => {
  const taken = [];
  for (let i = 0; i < 4; i++) taken.push(nextDirs(["n", "e"], taken.at(-1))[0]);
  assert.deepEqual(taken, ["e", "n", "e", "n"]);
});

test("the other way is offered when one is shut", () => {
  assert.deepEqual(nextDirs(["n", "e"], undefined), ["e", "n"]);
});

test("one key, or two on the same axis: the newest", () => {
  assert.deepEqual(nextDirs(["n"], "n"), ["n"]);
  assert.deepEqual(nextDirs(["n", "s"], "n"), ["s"]);
  assert.deepEqual(nextDirs([], "n"), []);
});
