import { test } from "node:test";
import assert from "node:assert/strict";
import { concatList } from "./capture.mjs";

test("concatList writes each frame's duration to the next stamp, and repeats the last frame", () => {
  assert.equal(
    concatList([0, 0.02, 0.05], ["0.jpg", "1.jpg", "2.jpg"]),
    "file '0.jpg'\nduration 0.02000\nfile '1.jpg'\nduration 0.03000\nfile '2.jpg'\nduration 0.01667\nfile '2.jpg'",
  );
});

test("concatList refuses a screencast with fewer than two frames", () => {
  assert.throws(() => concatList([1], ["0.jpg"]), /the screencast drew no frames/);
});
