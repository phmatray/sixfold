// The CDP screencast recorder behind life-clips.mjs; the trailer's takes will reuse it (#209).
//
// Frames stream to a temp folder as Chrome draws them, so a long take never holds its JPEGs in memory. The
// frames carry timestamps, so ffmpeg rebuilds a steady 60 fps clip from whatever the machine really drew.
// Imports only node:* modules, so `node --test` loads it on CI without Playwright installed.
import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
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
