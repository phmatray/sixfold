import { test } from "node:test";
import assert from "node:assert/strict";
import { EventEmitter } from "node:events";
import { readdirSync } from "node:fs";
import { tmpdir } from "node:os";
import { concatList, record } from "./capture.mjs";

// A stand-in for the browser: `frames` ({ data, t }) are emitted while the page waits, then `onWait` runs.
function fakeCapture(frames, { onWait } = {}) {
  const cdp = new EventEmitter();
  cdp.send = async () => {};
  cdp.detach = async () => {};
  const ctx = { newCDPSession: async () => cdp };
  const page = {
    waitForTimeout: async () => {
      for (const f of frames) cdp.emit("Page.screencastFrame", { data: f.data, metadata: { timestamp: f.t }, sessionId: 1 });
      if (onWait) await onWait();
    },
  };
  return { ctx, page };
}

const jpg = Buffer.from("x").toString("base64");
const screencastDirs = () => readdirSync(tmpdir()).filter((n) => n.startsWith("screencast-"));

test("concatList writes each frame's duration to the next stamp, and repeats the last frame", () => {
  assert.equal(
    concatList([0, 0.02, 0.05], ["0.jpg", "1.jpg", "2.jpg"]),
    "file '0.jpg'\nduration 0.02000\nfile '1.jpg'\nduration 0.03000\nfile '2.jpg'\nduration 0.01667\nfile '2.jpg'",
  );
});

test("concatList refuses a screencast with fewer than two frames", () => {
  assert.throws(() => concatList([1], ["0.jpg"]), /the screencast drew no frames/);
});

test("record removes its frame folder when the capture throws", async () => {
  const before = screencastDirs().length;
  const { ctx, page } = fakeCapture([], { onWait: () => { throw new Error("boom"); } });
  await assert.rejects(record(ctx, page, 1, "unused.mp4", { run: () => {} }), /boom/);
  assert.equal(screencastDirs().length, before);
});
