// The trailer's music and sound effects, recorded from the game's own synth (#377). Nothing is licensed or
// sampled: web/audio/audio.js builds every note with WebAudio, so we record that.
//
//   cd e2e && npm ci && node trailer/audio.mjs [url]
//
// `url` defaults to https://phmatray.github.io/sixfold/; pass http://127.0.0.1:4409/ after `node serve.mjs 4409`
// for a local release build. Writes e2e/clips/trailer/audio/music-<track>.wav (60 s) and sfx-<name>.wav (3 s),
// 48 kHz stereo, one per distinct cue in storyboard.json (git-ignored). Needs ffmpeg on PATH. Loudness is not
// normalised: the cut mixes, and QA measures the master.
// Headless Chromium plays WebAudio fine and needs no speakers. An init script mirrors every connection to the
// context's destination into a MediaStreamAudioDestinationNode (the game's mix, after its compressor), and
// MediaRecorder records that stream, so the game itself is untouched.
import { chromium } from "@playwright/test";
import { execFileSync, spawnSync } from "node:child_process";
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { cues } from "./audio-cues.mjs";

const URL_ = process.argv.slice(2).find((a) => a.startsWith("http")) ?? "https://phmatray.github.io/sixfold/";
const OUT = fileURLToPath(new URL("../clips/trailer/audio/", import.meta.url));
const MUSIC_MS = 60_000;
const SFX_MS = 3_000;
mkdirSync(OUT, { recursive: true });

const storyboard = JSON.parse(readFileSync(new URL("./storyboard.json", import.meta.url), "utf8"));
const want = cues(storyboard);

// Runs before any game code. The first connect to a context's destination also feeds the tap.
const TAP = () => {
  const connect = AudioNode.prototype.connect;
  AudioNode.prototype.connect = function (target, ...rest) {
    if (target && target === this.context.destination && (!globalThis.__tap || globalThis.__tap.context === this.context)) {
      globalThis.__tap ??= this.context.createMediaStreamDestination();
      connect.call(this, globalThis.__tap);
    }
    return connect.call(this, target, ...rest);
  };
  globalThis.__rec = (ms) =>
    new Promise((resolve) => {
      const rec = new MediaRecorder(globalThis.__tap.stream, { mimeType: "audio/webm;codecs=opus", audioBitsPerSecond: 256_000 });
      const chunks = [];
      rec.ondataavailable = (e) => chunks.push(e.data);
      rec.onstop = async () => {
        const bytes = new Uint8Array(await new Blob(chunks).arrayBuffer());
        let s = "";
        for (let i = 0; i < bytes.length; i += 0x8000) s += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
        resolve(btoa(s));
      };
      rec.start();
      setTimeout(() => rec.stop(), ms);
    });
};

const browser = await chromium.launch({ args: ["--autoplay-policy=no-user-gesture-required"] });
const context = await browser.newContext({ locale: "en-US", serviceWorkers: "block" });
await context.addInitScript(TAP);
await context.addInitScript(() => sessionStorage.setItem("sixfold.splashed", "1"));
const page = await context.newPage();
await page.goto(URL_);
await page.waitForFunction(() => globalThis.sixfoldAudio, null, { timeout: 120_000 });
await page.mouse.click(5, 5); // the game's gesture unlock creates its AudioContext
await page.waitForFunction(() => globalThis.__tap, null, { timeout: 10_000 });

// Silence the game's own beds, then wait for the previous sound to fade (2.5 s).
const hush = async () => {
  await page.evaluate(() => { sixfoldAudio.music(""); sixfoldAudio.ambience?.(""); });
  await page.waitForTimeout(3000);
};

const save = (name, b64) => {
  const webm = `${OUT}${name}.webm`;
  const wav = `${OUT}${name}.wav`;
  writeFileSync(webm, Buffer.from(b64, "base64"));
  execFileSync("ffmpeg", ["-v", "error", "-y", "-i", webm, "-ar", "48000", "-ac", "2", "-c:a", "pcm_s16le", wav]);
  rmSync(webm);
  const vol = spawnSync("ffmpeg", ["-i", wav, "-af", "volumedetect", "-f", "null", "-"], { encoding: "utf8" }).stderr; // ffmpeg logs to stderr
  const mean = Number(/mean_volume: (-?[\d.]+) dB/.exec(vol)?.[1]);
  // Silent means the peak never leaves -60 dB: `flip` is a 60 ms tick whose 3 s mean sits near -66 dB.
  const peak = Number(/max_volume: (-?[\d.]+) dB/.exec(vol)?.[1]);
  const silent = !(peak >= -60);
  console.log(`${silent ? "FAIL" : "ok  "} ${name}.wav ${silent ? "silent" : `${mean} dB`}`);
  return !silent;
};

let failed = 0;
for (const track of want.music) {
  await hush();
  await page.evaluate((t) => sixfoldAudio.music(t), track);
  failed += save(`music-${track}`, await page.evaluate((ms) => __rec(ms), MUSIC_MS)) ? 0 : 1;
}
for (const name of want.sfx) {
  await hush();
  const rec = page.evaluate((ms) => __rec(ms), SFX_MS);
  await page.waitForTimeout(100);
  await page.evaluate((n) => sixfoldAudio.sfx(n), name);
  failed += save(`sfx-${name}`, await rec) ? 0 : 1;
}
await browser.close();
process.exit(failed ? 1 : 0);
