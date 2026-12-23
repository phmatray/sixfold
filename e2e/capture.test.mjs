import { test } from "node:test";
import assert from "node:assert/strict";
import { EventEmitter } from "node:events";
import { existsSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { concatList, record } from "./capture.mjs";

// The frame folders below are counted in the shared tmpdir, where a concurrent run's folders would skew the count.
// os.tmpdir() reads TMPDIR on each call, so this file's frames land in a folder of its own.
const scratch = mkdtempSync(join(tmpdir(), "capture-test-"));
process.env.TMPDIR = scratch;
process.on("exit", () => rmSync(scratch, { recursive: true, force: true }));

// A stand-in for the browser: `frames` ({ data, t }) are emitted while the page waits, then `onWait` runs.
// `onStop(cdp)` runs inside Page.stopScreencast, so a test can emit a frame that arrives after the stop.
function fakeCapture(frames, { onWait, onStop } = {}) {
  const cdp = new EventEmitter();
  cdp.send = async (method) => {
    if (method === "Page.stopScreencast" && onStop) await onStop(cdp);
  };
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

// A stand-in for the ffmpeg runner: it reads the concat list the recorder wrote and keeps its text.
function listRun() {
  const lists = [];
  const run = (args) => lists.push(readFileSync(args[args.indexOf("-i") + 1], "utf8"));
  return { run, lists };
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

test("record skips a frame whose write throws, and its stamp with it", async () => {
  let list = null;
  let framesOnDisk = 0;
  const run = (args) => {
    list = readFileSync(args[args.indexOf("-i") + 1], "utf8");
    framesOnDisk = readdirSync(dirname(args[args.indexOf("-i") + 1])).filter((n) => n.endsWith(".jpg")).length;
  };
  const frames = [{ data: jpg, t: 0 }, { data: undefined, t: 0.5 }, { data: jpg, t: 1 }];
  const { ctx, page } = fakeCapture(frames);
  await record(ctx, page, 1, "unused.mp4", { run });
  assert.match(list, /file '0\.jpg'/);
  assert.match(list, /file '1\.jpg'/);
  assert.doesNotMatch(list, /2\.jpg/);
  assert.equal(framesOnDisk, 2);
});

test("record leaves no output file when ffmpeg fails", async () => {
  const dir = mkdtempSync(join(tmpdir(), "capture-out-"));
  const out = join(dir, "clip.mp4");
  try {
    const run = () => {
      writeFileSync(out, "truncated");
      throw new Error("ffmpeg died");
    };
    const { ctx, page } = fakeCapture([{ data: jpg, t: 0 }, { data: jpg, t: 1 }]);
    await assert.rejects(record(ctx, page, 1, out, { run }), /ffmpeg died/);
    assert.equal(existsSync(out), false);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("record removes its frame folder on SIGINT, and exits 130", async () => {
  const before = screencastDirs().length;
  const sigintListeners = process.listenerCount("SIGINT");
  let code = null;
  let duringExit = null;
  const frames = [{ data: jpg, t: 0 }, { data: jpg, t: 1 }];
  // process.exit never returns; the stub records the state at exit time and unwinds the same way.
  const exit = (c) => {
    code = c;
    duringExit = screencastDirs().length;
    throw new Error("exited");
  };
  const { ctx, page } = fakeCapture(frames, { onWait: () => process.emit("SIGINT") });
  await assert.rejects(record(ctx, page, 1, "unused.mp4", { run: () => {}, exit }), /exited/);
  assert.equal(duringExit, before);
  assert.equal(code, 130);
  assert.equal(process.listenerCount("SIGINT"), sigintListeners);
});

test("record reports no Infinity for a zero-span capture", async () => {
  const { ctx, page } = fakeCapture([{ data: jpg, t: 5 }, { data: jpg, t: 5 }]);
  const summary = await record(ctx, page, 1, "unused.mp4", { run: () => {} });
  assert.doesNotMatch(summary, /Infinity/);
});

test("record leaves no SIGINT listener behind when nothing interrupts it", async () => {
  const sigintListeners = process.listenerCount("SIGINT");
  const { ctx, page } = fakeCapture([{ data: jpg, t: 0 }, { data: jpg, t: 1 }]);
  await record(ctx, page, 1, "unused.mp4", { run: () => {} });
  assert.equal(process.listenerCount("SIGINT"), sigintListeners);
});

test("fakeCapture runs onStop when the screencast stops", async () => {
  let stopped = false;
  const { ctx, page } = fakeCapture([{ data: jpg, t: 0 }, { data: jpg, t: 1 }], { onStop: () => { stopped = true; } });
  await record(ctx, page, 1, "unused.mp4", { run: () => {} });
  assert.equal(stopped, true);
});

test("record ignores frames that arrive after the stop", async () => {
  const { run, lists } = listRun();
  const lateFrame = (cdp) => cdp.emit("Page.screencastFrame", { data: jpg, metadata: { timestamp: 2 }, sessionId: 1 });
  const { ctx, page } = fakeCapture([{ data: jpg, t: 0 }, { data: jpg, t: 1 }], { onStop: lateFrame });
  await record(ctx, page, 1, "unused.mp4", { run });
  assert.match(lists[0], /file '0\.jpg'/);
  assert.match(lists[0], /file '1\.jpg'/);
  assert.doesNotMatch(lists[0], /2\.jpg/);
});

test("record removes its frame folder after a normal stop", async () => {
  const before = screencastDirs().length;
  const { run } = listRun();
  const { ctx, page } = fakeCapture([{ data: jpg, t: 0 }, { data: jpg, t: 1 }]);
  await record(ctx, page, 1, "unused.mp4", { run });
  assert.equal(screencastDirs().length, before);
});

test("record scales to the asked size and holds the last frame to the take's length", async () => {
  const now = Date.now() / 1000;
  const { ctx, page } = fakeCapture([{ data: jpg, t: now + 0.1 }, { data: jpg, t: now + 0.2 }]);
  let vf;
  await record(ctx, page, 5, "unused.mp4", { width: 640, height: 360, run: (a) => (vf = a[a.indexOf("-vf") + 1]) });
  assert.match(vf, /^scale=640:360:flags=lanczos,fps=60,tpad=stop_mode=clone:stop_duration=4\.[67]\d\d,/);
});
