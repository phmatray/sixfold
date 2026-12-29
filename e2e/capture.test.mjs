import { test } from "node:test";
import assert from "node:assert/strict";
import { EventEmitter } from "node:events";
import { chmodSync, existsSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { concatList, frameShim, jpegSize, record, recordFrames } from "./capture.mjs";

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
  assert.match(vf, /^scale=640:360:flags=lanczos,fps=60,tpad=stop_mode=clone:stop_duration=4\.8\d\d,/);
});

// A JPEG cut down to what jpegSize reads: SOI, one APP0 segment, the start-of-frame marker.
const frame = (width, height) =>
  Buffer.from([0xff, 0xd8, 0xff, 0xe0, 0, 4, 0, 0, 0xff, 0xc0, 0, 11, 8, height >> 8, height & 255, width >> 8, width & 255, 1, 1, 0x11, 0]);

// A stand-in page and encoder for recordFrames: it records the page time stepped and the frames encoded.
function fakeTake(size = [3840, 2160]) {
  const seen = { stepped: 0, frames: 0, ended: false, aborted: false };
  const page = {
    clock: { pauseAt: async () => {}, runFor: async (ms) => void (seen.stepped += ms) },
    evaluate: async () => 0,
    screenshot: async () => frame(...size),
  };
  const encoder = () => ({ write: async () => void seen.frames++, end: async () => void (seen.ended = true), abort: () => void (seen.aborted = true) });
  return { page, encoder, seen };
}

test("jpegSize reads the start-of-frame marker", () => {
  assert.deepEqual(jpegSize(frame(3840, 2160)), { width: 3840, height: 2160 });
  assert.throws(() => jpegSize(Buffer.from("nope")), /not a JPEG/);
});

test("recordFrames takes one frame per step of page time, and wait() counts that time", async () => {
  const { page, encoder, seen } = fakeTake();
  const at = [];
  await recordFrames(page, async (_, wait) => {
    at.push(await wait(500), seen.stepped);
    at.push(await wait(500), seen.stepped); // ends exactly with the clip
    at.push(await wait(1));
  }, 1, "unused.mp4", { encoder });
  assert.equal(seen.frames, 60);
  assert.equal(seen.ended, true);
  assert.equal(at[0], true);
  assert.ok(at[1] >= 500 && at[1] < 540, `first wait ended at ${at[1]} ms`);
  assert.deepEqual([at[2], at[4]], [true, false]);
});

test("recordFrames refuses a frame that is not the asked size, never scaling it", async () => {
  const { page, encoder, seen } = fakeTake([1920, 1080]);
  await assert.rejects(recordFrames(page, async () => {}, 1, "unused.mp4", { encoder }), /frames are 1920x1080, want 3840x2160/);
  assert.equal(seen.aborted, true);
  assert.equal(seen.ended, false);
});

test("recordFrames throws what play throws, and keeps no clip", async () => {
  const { page, encoder, seen } = fakeTake();
  await assert.rejects(recordFrames(page, async () => { throw new Error("no way to walk"); }, 1, "unused.mp4", { encoder }), /no way to walk/);
  assert.equal(seen.aborted, true);
});

test("recordFrames fails a take whose play has not finished when its clip does", { timeout: 20_000 }, async () => {
  const { page, encoder, seen } = fakeTake();
  await assert.rejects(recordFrames(page, () => new Promise(() => {}), 0.1, "unused.mp4", { encoder }), /ended before its play/);
  assert.deepEqual([seen.aborted, seen.ended], [true, false]);
});

test("the frame shim runs queued callbacks once a frame and steps animations by page time", (t) => {
  let now = 0;
  let playState = "running";
  const animation = { animationName: "a", currentTime: 5, playState: "running", finished: false, effect: { target: {}, getComputedTiming: () => ({ endTime: 40 }) }, pause() {}, finish() { this.finished = true; } };
  const saved = { window: globalThis.window, document: globalThis.document, getComputedStyle: globalThis.getComputedStyle };
  t.after(() => Object.assign(globalThis, saved));
  t.mock.method(performance, "now", () => now);
  globalThis.window = { requestAnimationFrame: () => 1, cancelAnimationFrame: () => {} };
  globalThis.document = { getAnimations: () => [animation] };
  globalThis.getComputedStyle = () => ({ animationPlayState: playState });
  frameShim();
  const step = () => ((now += 16), window.__takeFrame());
  step();
  assert.equal(animation.currentTime, 5);
  const ran = [];
  let second;
  window.requestAnimationFrame(() => (ran.push(1), window.cancelAnimationFrame(second)));
  second = window.requestAnimationFrame(() => ran.push(2));
  step();
  step();
  assert.deepEqual(ran, [1]); // once, and the callback cancelled by the first never runs
  assert.equal(animation.currentTime, 37);
  playState = "paused"; // the game's hit-stop
  step();
  assert.equal(animation.currentTime, 37);
  playState = "running";
  step();
  assert.equal(animation.finished, true);
});

// A stand-in ffmpeg on PATH: it writes its last argument (the part file), drains stdin and exits with `code`.
async function withFfmpeg(code, run) {
  const dir = mkdtempSync(join(tmpdir(), "ffmpeg-stub-"));
  writeFileSync(join(dir, "ffmpeg"), `#!/bin/sh\nfor a; do out=$a; done\necho clip > "$out"\ncat > /dev/null\nexit ${code}\n`);
  chmodSync(join(dir, "ffmpeg"), 0o755);
  const path = process.env.PATH;
  process.env.PATH = `${dir}:${path}`;
  try {
    await run(join(dir, "clip.mp4"));
  } finally {
    process.env.PATH = path;
    rmSync(dir, { recursive: true, force: true });
  }
}

test("the default encoder renames a whole clip into place, and keeps nothing when ffmpeg fails", async () => {
  const play = async () => {};
  await withFfmpeg(0, async (out) => {
    await recordFrames(fakeTake().page, play, 0.1, out);
    assert.equal(existsSync(out), true);
  });
  await withFfmpeg(1, async (out) => {
    await assert.rejects(recordFrames(fakeTake().page, play, 0.1, out), /ffmpeg exited 1/);
    assert.deepEqual([existsSync(out), existsSync(out + ".part.mp4")], [false, false]);
  });
});
