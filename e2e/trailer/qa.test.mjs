import { test } from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { flashes, parseEbur128, parseYavg } from "./qa-core.mjs";

const rep = (v, n) => Array(n).fill(v);

test("flashes: 5 a second is more than 3, steady and a fade are 0", () => {
  const strobe = Array.from({ length: 120 }, (_, i) => (Math.floor(i / 6) % 2 ? 200 : 20));
  assert.ok(flashes(strobe, 60) > 3);
  assert.equal(flashes(rep(128, 120), 60), 0);
  assert.equal(flashes(Array.from({ length: 31 }, (_, i) => 20 + (180 * i) / 30), 60), 0);
});

test("flashes: three flashes in a second is allowed", () => {
  const y = [...rep(20, 5), ...rep(200, 5), ...rep(20, 5), ...rep(200, 5), ...rep(20, 5), ...rep(200, 5), ...rep(20, 5), ...rep(20, 60)];
  assert.equal(flashes(y, 60), 3);
});

test("parseEbur128 reads the summary", () => {
  const err = `[Parsed_ebur128_0 @ 0x1] t: 1  M: -20 S: -20  I: -30.0 LUFS\n[Parsed_ebur128_0 @ 0x1] Summary:\n\n  Integrated loudness:\n    I:         -14.2 LUFS\n    Threshold: -24.2 LUFS\n\n  Loudness range:\n    LRA:         0.1 LU\n\n  True peak:\n    Peak:       -1.6 dBFS\n`;
  assert.deepEqual(parseEbur128(err), { I: -14.2, peak: -1.6 });
});

test("parseYavg reads the per-frame luma", () => {
  assert.deepEqual(parseYavg("frame:0 pts:0\nlavfi.signalstats.YAVG=16.5\nframe:1\nlavfi.signalstats.YAVG=235\n"), [16.5, 235]);
});

const hasFfmpeg = spawnSync("ffmpeg", ["-version"]).status === 0;
const skip = hasFfmpeg ? false : "ffmpeg is not on PATH";
const ff = (args) => assert.equal(spawnSync("ffmpeg", ["-v", "error", "-y", ...args]).status, 0);
const qa = (...a) => spawnSync("node", [new URL("./qa.mjs", import.meta.url).pathname, ...a], { encoding: "utf8" });

test("qa.mjs passes a good 1080p render with six ok lines", { skip }, () => {
  const dir = mkdtempSync(join(tmpdir(), "qa-"));
  try {
    const f = join(dir, "good-1080p.mp4");
    ff(["-f", "lavfi", "-i", "testsrc2=size=1920x1080:rate=60", "-f", "lavfi", "-i", "sine=frequency=440:sample_rate=48000", "-t", "60", "-af", "loudnorm=I=-14:TP=-2", "-c:v", "libx264", "-preset", "ultrafast", "-c:a", "aac", "-pix_fmt", "yuv420p", f]);
    const r = qa("--expect", "1080p", f);
    assert.equal(r.status, 0, r.stdout);
    assert.equal(r.stdout.split("\n").filter((l) => l.startsWith("ok")).length, 6, r.stdout);
  } finally { rmSync(dir, { recursive: true, force: true }); }
});

test("qa.mjs fails a flashing 2 s clip on flashes and duration", { skip }, () => {
  const dir = mkdtempSync(join(tmpdir(), "qa-"));
  try {
    const f = join(dir, "flash-1080p.mp4");
    ff(["-f", "lavfi", "-i", "color=gray:size=1920x1080:rate=60", "-f", "lavfi", "-i", "sine=frequency=440:sample_rate=48000", "-t", "2", "-vf", "geq=lum='if(lt(mod(N,12),6),16,235)':cb=128:cr=128", "-c:v", "libx264", "-preset", "ultrafast", "-c:a", "aac", "-pix_fmt", "yuv420p", f]);
    const r = qa(f);
    assert.equal(r.status, 1);
    assert.match(r.stdout, /FAIL .* flashes/);
    assert.match(r.stdout, /FAIL .* duration/);
  } finally { rmSync(dir, { recursive: true, force: true }); }
});
