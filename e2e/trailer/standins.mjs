// Test-pattern stand-ins in the layout the captures write, so the footage mode renders without a take:
//   npm run standins && TRAILER_CLIPS=out/standins npm run render
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { cues } from "./audio-cues.mjs";

const here = (p) => fileURLToPath(new URL(p, import.meta.url));
const sb = JSON.parse(readFileSync(here("./storyboard.json"), "utf8"));
const out = here("./out/standins/");
mkdirSync(`${out}trailer/audio`, { recursive: true });
const ffmpeg = (...args) => execFileSync("ffmpeg", ["-v", "error", "-y", ...args], { stdio: ["ignore", "inherit", "inherit"] });

// Homebrew's ffmpeg is often built without drawtext; then each take only gets its own hue.
const canWrite = execFileSync("ffmpeg", ["-hide_banner", "-filters"], { encoding: "utf8" }).includes(" drawtext ");
if (!canWrite) console.warn("this ffmpeg has no drawtext: stand-ins are told apart by hue, not by name");

sb.takes.forEach(({ name, by }, i) => {
  const seconds = Math.max(...sb.shots.filter((s) => s.take === name).map((s) => s.from + s.seconds)) + 0.2; // the 12 frames a shot stays on under the next section
  const mark = canWrite
    ? `drawtext=text='${name}':fontsize=96:fontcolor=white:box=1:boxcolor=black@0.6:x=(w-tw)/2:y=h/3`
    : `hue=h=${Math.round((i * 360) / sb.takes.length)}`;
  const file = `${out}${by === "trailer" ? "trailer/" : ""}${name}.mp4`;
  ffmpeg("-f", "lavfi", "-i", "testsrc2=size=1920x1080:rate=60", "-t", `${seconds}`, "-vf", mark, "-c:v", "libx264", "-preset", "veryfast", "-pix_fmt", "yuv420p", file);
});

const { music, sfx } = cues(sb);
for (const [kind, names, seconds] of [["music", music, 60], ["sfx", sfx, 3]]) {
  for (const n of names) ffmpeg("-f", "lavfi", "-i", `sine=frequency=440:duration=${seconds}`, `${out}trailer/audio/${kind}-${n}.wav`);
}
console.log(`${sb.takes.length} takes, ${music.length + sfx.length} cues in ${out}`);
