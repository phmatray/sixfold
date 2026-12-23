// Trailer QA: is a render fit to publish, on everything a machine can measure (#375, part of #209).
//
//   node e2e/trailer/qa.mjs [--expect 2160p|1080p] <file ...>
//
// Prints `ok   <file> <check> <measured>` or `FAIL <file> <check> <measured> (want <rule>)` per check and
// exits 1 if any fails. Needs ffmpeg and ffprobe on PATH. Without --expect the size comes from the file
// name (*2160p* or *1080p*).
//
//   duration  60.0 s +-0.05                    size    the expected size        fps    60/1
//   codec     video h264, audio aac            loudness  -14 LUFS +-1, true peak <= -1 dBTP
//   flashes   <= 3 in any 1 s (whole-frame luma, the stricter side of WCAG 2.3.1)
//
// Stays a by-eye check: on-screen text for leaks or legal problems, red flashes, the cut itself.
import { spawnSync } from "node:child_process";
import { flashes, parseEbur128, parseYavg } from "./qa-core.mjs";

// Delivery targets (YouTube and Steam): retarget here.
const DURATION = 60, DURATION_TOL = 0.05;
const SIZES = { "2160p": [3840, 2160], "1080p": [1920, 1080] };
const FPS = "60/1";
const LUFS = -14, LUFS_TOL = 1, MAX_PEAK = -1.0;
const MAX_FLASHES = 3;

const run = (cmd, args) => spawnSync(cmd, args, { encoding: "utf8", maxBuffer: 1 << 28 });

function probe(file) {
  const r = run("ffprobe", ["-v", "error", "-show_entries", "format=duration:stream=codec_type,codec_name,width,height,r_frame_rate", "-of", "json", file]);
  if (r.status !== 0) return { error: (r.stderr || String(r.error)).split("\n")[0] || "ffprobe failed" };
  const j = JSON.parse(r.stdout);
  return { duration: Number(j.format?.duration), video: j.streams?.find((s) => s.codec_type === "video"), audio: j.streams?.find((s) => s.codec_type === "audio") };
}

function checkFile(file, expect) {
  const out = [];
  const add = (check, ok, measured, want) => out.push(`${ok ? "ok  " : "FAIL"} ${file} ${check} ${measured}${ok ? "" : ` (want ${want})`}`);
  const p = probe(file);
  const names = ["duration", "size", "fps", "codec", "loudness", "flashes"];
  if (p.error) { for (const n of names) add(n, false, p.error, "a readable file"); return out; }
  const size = SIZES[expect ?? Object.keys(SIZES).find((k) => file.includes(k))];
  const v = p.video;
  add("duration", Math.abs(p.duration - DURATION) <= DURATION_TOL, `${p.duration.toFixed(2)} s`, `${DURATION} s +-${DURATION_TOL}`);
  const got = v ? `${v.width}x${v.height}` : "no video stream";
  add("size", !!size && !!v && v.width === size[0] && v.height === size[1], got, size ? size.join("x") : "--expect or 2160p/1080p in the name");
  add("fps", v?.r_frame_rate === FPS, v?.r_frame_rate ?? "no video stream", FPS);
  const codecs = `${v?.codec_name ?? "no video"}/${p.audio?.codec_name ?? "no audio"}`;
  add("codec", v?.codec_name === "h264" && p.audio?.codec_name === "aac", codecs, "h264/aac");
  if (!p.audio) add("loudness", false, "no audio stream", "an audio stream");
  else {
    const { I, peak } = parseEbur128(run("ffmpeg", ["-nostats", "-i", file, "-vn", "-af", "ebur128=peak=true", "-f", "null", "-"]).stderr);
    add("loudness", Math.abs(I - LUFS) <= LUFS_TOL && peak <= MAX_PEAK, `${I} LUFS, ${peak} dBTP`, `${LUFS} LUFS +-${LUFS_TOL}, peak <= ${MAX_PEAK}`);
  }
  const y = parseYavg(run("ffmpeg", ["-nostats", "-i", file, "-an", "-vf", "signalstats,metadata=print:key=lavfi.signalstats.YAVG:file=-", "-f", "null", "-"]).stdout);
  const fl = flashes(y, 60);
  add("flashes", y.length > 0 && fl <= MAX_FLASHES, `${fl} in 1 s`, `<= ${MAX_FLASHES} in any 1 s`);
  return out;
}

const args = process.argv.slice(2);
const ei = args.indexOf("--expect");
const expect = ei >= 0 ? args.splice(ei, 2)[1] : undefined;
if (!args.length) { console.error("usage: node qa.mjs [--expect 2160p|1080p] <file ...>"); process.exit(2); }
const lines = args.flatMap((f) => checkFile(f, expect));
console.log(lines.join("\n"));
process.exit(lines.some((l) => l.startsWith("FAIL")) ? 1 : 0);
