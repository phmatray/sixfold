// The two recorders: record(), the CDP screencast behind life-clips.mjs, and recordFrames(), the frame-by-frame
// capture behind the trailer's takes (#434).
//
// record()'s frames stream to a temp folder as Chrome draws them, so a long take never holds its JPEGs in memory. The
// frames carry timestamps, so ffmpeg rebuilds a steady 60 fps clip from whatever the machine really drew.
// Imports only node:* modules, so `node --test` loads it on CI without Playwright installed.
import { execFileSync, spawn } from "node:child_process";
import { mkdtempSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

// The ffmpeg concat-demuxer text for frames at `stamps` (seconds, ascending) named `names`.
export function concatList(stamps, names) {
  if (stamps.length < 2) throw new Error("the screencast drew no frames");
  const list = names.map((name, i) => {
    const next = stamps[i + 1] ?? stamps[i] + 1 / 60;
    return `file '${name}'\nduration ${(next - stamps[i]).toFixed(5)}`;
  });
  list.push(`file '${names.at(-1)}'`); // concat ignores the last duration without a repeat
  return list.join("\n");
}

// The default ffmpeg runner; a test passes its own through `run`.
const ffmpeg = (args) => execFileSync("ffmpeg", args);

// Records `seconds` of `page` into `out` (an .mp4) and returns the achieved-fps summary line. The clip is
// exactly width x height: headed Chrome's screencast never draws above the viewport's CSS size whatever the
// context's deviceScaleFactor, so a larger size is an upscale of the same frames.
export async function record(ctx, page, seconds, out, { width = 1920, height = 1080, crf = 17, run = ffmpeg, exit = process.exit } = {}) {
  const cdp = await ctx.newCDPSession(page);
  let dir;
  const stamps = [];
  let stopped = false;
  const t0 = Date.now() / 1000;
  // Ctrl-C skips the finally below, so the handler removes the frames itself before exiting.
  const onInt = () => {
    if (dir) rmSync(dir, { recursive: true, force: true });
    exit(130);
  };
  process.once("SIGINT", onInt);
  try {
    dir = mkdtempSync(join(tmpdir(), "screencast-"));
    cdp.on("Page.screencastFrame", (f) => {
      if (!stopped) {
        // A frame that fails to write is skipped, stamp and all, so the concat list matches the disk.
        try {
          writeFileSync(join(dir, stamps.length + ".jpg"), Buffer.from(f.data, "base64"));
          stamps.push(f.metadata.timestamp);
        } catch {}
      }
      cdp.send("Page.screencastFrameAck", { sessionId: f.sessionId }).catch(() => {});
    });
    try {
      await cdp.send("Page.startScreencast", { format: "jpeg", quality: 92, maxWidth: width, maxHeight: height, everyNthFrame: 1 });
      await page.waitForTimeout(seconds * 1000);
    } finally {
      stopped = true;
      await cdp.send("Page.stopScreencast").catch(() => {});
      await cdp.detach().catch(() => {});
    }
    // The first frame can be one Chrome drew before the screencast began, stamped with that earlier time.
    if (stamps[1] > t0 && stamps[0] < t0) stamps[0] = t0;
    const names = stamps.map((_, i) => i + ".jpg");
    writeFileSync(join(dir, "list.txt"), concatList(stamps, names));
    // Chrome sends no frame while the page is still, so a calm tail is held by tpad: the clip is `seconds` long.
    const hold = Math.max(0, seconds - (stamps.at(-1) - stamps[0]) - 1 / 60).toFixed(3);
    try {
      run(["-y", "-loglevel", "error", "-f", "concat", "-safe", "0", "-i", join(dir, "list.txt"), "-vf", `scale=${width}:${height}:flags=lanczos,fps=60,tpad=stop_mode=clone:stop_duration=${hold},format=yuv420p`, "-c:v", "libx264", "-crf", String(crf), "-preset", "medium", "-r", "60", "-movflags", "+faststart", out]);
    } catch (e) {
      rmSync(out, { force: true }); // a truncated clip must not pass for a finished one
      throw e;
    }
    const span = stamps.at(-1) - stamps[0];
    if (span <= 0) return `${stamps.length} real frames over a zero span (fps not measurable)`;
    return `${stamps.length} real frames over ${span.toFixed(1)} s = ${(stamps.length / span).toFixed(0)} fps drawn`;
  } finally {
    process.off("SIGINT", onInt);
    await cdp.detach().catch(() => {}); // when mkdtemp throws, the inner finally above never ran
    if (dir) rmSync(dir, { recursive: true, force: true });
  }
}

// recordFrames: the screencast never draws above the viewport's CSS size, a screenshot draws at the device
// scale factor. A screenshot takes ~150 ms at 4K, so page time is faked and stepped one frame at a time.

// Runs in the page before its scripts, after page.clock.install(): once window.__takeFrame has been called,
// animation frames queue up for the next call, and CSS animations and transitions follow the page clock.
export function frameShim() {
  const native = window.requestAnimationFrame.bind(window);
  const nativeCancel = window.cancelAnimationFrame.bind(window);
  let queue = null;
  let frame = null; // the callbacks being run
  let id = 0;
  let last;
  const times = new WeakMap(); // each animation's own time
  window.requestAnimationFrame = (cb) => (queue ? (queue.set(--id, cb), id) : native(cb));
  window.cancelAnimationFrame = (n) => {
    if (n >= 0) return nativeCancel(n);
    queue.delete(n);
    frame?.delete(n);
  };
  window.__takeFrame = () => {
    const now = performance.now();
    const first = !queue;
    const step = first ? 0 : now - last;
    last = now;
    frame = queue ?? new Map();
    queue = new Map();
    for (const cb of frame.values()) cb(now);
    for (const a of document.getAnimations()) {
      let at = times.get(a);
      if (at === undefined) {
        if (a.playState === "paused" && !a.animationName) continue; // paused by a script
        // One that starts while recording begins at 0: it has only run while the screenshot was taken.
        at = first ? (a.currentTime ?? 0) : 0;
        a.pause();
      } else if (!a.animationName || !getComputedStyle(a.effect.target, a.effect.pseudoElement).animationPlayState.includes("paused")) {
        at += step; // pause() cut it from animation-play-state, so the game's own pause (hit-stop) is read here
      }
      times.set(a, at);
      if (at < a.effect.getComputedTiming().endTime) a.currentTime = at;
      else if (a.playState !== "finished") a.finish(); // fires animationend / transitionend
    }
  };
}

// Call on a new page, before goto. Page time runs as usual until recordFrames stops it.
export async function installFrameClock(page) {
  await page.clock.install();
  await page.addInitScript(frameShim);
}

// The pixel size in a JPEG's start-of-frame marker.
export function jpegSize(buf) {
  for (let i = 2; i + 8 < buf.length; i += 2 + buf.readUInt16BE(i + 2)) {
    if (buf[i + 1] >= 0xc0 && buf[i + 1] <= 0xc3) return { width: buf.readUInt16BE(i + 7), height: buf.readUInt16BE(i + 5) };
  }
  throw new Error("not a JPEG frame");
}

// The default encoder: JPEG frames piped to ffmpeg, so no frame lands on disk. The clip is renamed into place
// only when it is whole.
function ffmpegPipe(out, fps, crf) {
  const part = out + ".part.mp4";
  const child = spawn("ffmpeg", ["-y", "-loglevel", "error", "-f", "image2pipe", "-c:v", "mjpeg", "-framerate", String(fps), "-i", "-", "-vf", "format=yuv420p", "-c:v", "libx264", "-crf", String(crf), "-preset", "medium", "-movflags", "+faststart", part], { stdio: ["pipe", "ignore", "inherit"] });
  const closed = new Promise((resolve, reject) => {
    child.on("error", reject);
    child.on("close", (code) => (code === 0 ? resolve() : reject(new Error(`ffmpeg exited ${code}`))));
  });
  closed.catch(() => {}); // reported by write() or end()
  child.stdin.on("error", () => {}); // a dead ffmpeg is reported by its exit code
  const abort = () => {
    process.off("SIGINT", onInt);
    child.kill("SIGKILL");
    rmSync(part, { force: true });
  };
  const onInt = () => {
    abort();
    process.exit(130);
  };
  process.once("SIGINT", onInt);
  return {
    async write(buf) {
      if (!child.stdin.write(buf)) await Promise.race([new Promise((r) => child.stdin.once("drain", r)), closed]);
    },
    async end() {
      child.stdin.end();
      await closed;
      renameSync(part, out);
      process.off("SIGINT", onInt);
    },
    abort,
  };
}

// Records `seconds` of `page` into `out` at `fps`, one screenshot per step of page time, while play(page, wait)
// drives it. wait(ms) waits in page time (page.waitForTimeout would count the screenshots too) and returns
// false when the clip ends first. Every frame is width x height as drawn: another size throws, never scaled.
export async function recordFrames(page, play, seconds, out, { width = 3840, height = 2160, fps = 60, crf = 17, encoder = ffmpegPipe } = {}) {
  const frames = Math.round(seconds * fps);
  const stamp = (i) => Math.round((i * 1000) / fps);
  const waiters = [];
  let now = 0;
  let ended = false;
  const wake = (all) => {
    for (const w of waiters.splice(0)) {
      if (w.at <= now) w.resolve(true);
      else if (all) w.resolve(false);
      else waiters.push(w);
    }
  };
  const wait = (ms) => new Promise((resolve) => (ended ? resolve(false) : waiters.push({ at: now + ms, resolve })));

  await page.clock.pauseAt((await page.evaluate(() => Date.now())) + 500);
  const enc = encoder(out, fps, crf);
  const started = Date.now();
  let failed;
  let playing;
  try {
    await page.evaluate(() => window.__takeFrame());
    playing = play(page, wait);
    let done = false;
    playing.then(() => (done = true), (e) => (failed = e));
    for (let i = 0; i < frames; i++) {
      now = stamp(i);
      wake(false);
      if (i) await page.clock.runFor(stamp(i) - stamp(i - 1));
      await page.evaluate(() => window.__takeFrame());
      const shot = await page.screenshot({ type: "jpeg", quality: 95 });
      if (!i) {
        const size = jpegSize(shot);
        if (size.width !== width || size.height !== height) throw new Error(`frames are ${size.width}x${size.height}, want ${width}x${height}`);
      }
      await enc.write(shot);
      if (failed) throw failed;
    }
    now = seconds * 1000;
    ended = true;
    wake(true);
    let timer;
    await Promise.race([playing, new Promise((r) => (timer = setTimeout(r, 5000)))]).finally(() => clearTimeout(timer));
    if (!done) throw new Error("the take ended before its play did");
    await enc.end();
  } catch (e) {
    ended = true;
    wake(true);
    playing?.catch(() => {});
    enc.abort();
    throw e;
  }
  return `${frames} frames at ${width}x${height} in ${((Date.now() - started) / 1000).toFixed(0)} s (${((Date.now() - started) / frames).toFixed(0)} ms each)`;
}
