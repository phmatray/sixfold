// Whole-world phone night frame time (#358): the six busiest maps, one command, one verdict per map.
// 390 x 844, the CPU slowed 4x, 22:00, one warp per map. Modeled on perf-night-tide-storm.mjs.
//
//   cd web && trunk build --release
//   cd ../e2e && npm ci && node perf-night-world.mjs [url] [--maps a,b] [--runs 3] [--throttle 4] [--ms 8000] [--budget 16.7]
//
// Without `url` it serves ../web/dist itself (on PW_PORT, default 4403). It drives the installed Google Chrome in a
// visible window; HEADLESS=1 uses headless Chromium on SwiftShader (numbers from that run are not worth reading
// against the budget, but the script runs on a machine with no GPU). One row per map:
//   map | rAF p50 | rAF p95 | busy p50 | busy p95 | calls | lights | verdict
// busy is the main thread's busy time per frame (CDP TaskDuration over each run's window, divided by its frames).
// Its p50/p95 are taken over the --runs values, so with the default 3 runs p95 is the slowest run: a ceiling, not a
// per-frame percentile. lights is the live point lamps from el.sixfoldStats().lights (the largest seen in the runs).
// Exit 1 when any map's busy p95 is over --budget, or it has more than 6 live point lights. Otherwise 0.
import { chromium } from "@playwright/test";
import { spawn } from "node:child_process";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const args = process.argv.slice(2);
const opt = (name, def) => (args.includes(name) ? args[args.indexOf(name) + 1] : def);
const RUNS = +opt("--runs", 3), THROTTLE = +opt("--throttle", 4), MS = +opt("--ms", 8000), BUDGET = +opt("--budget", 16.7);
const PORT = +(process.env.PW_PORT ?? 4403), LIGHT_LIMIT = 6;
// The six busiest maps of the whole-world playtest (docs/LEVEL_DESIGN.md §9).
const MAPS = opt("--maps", "downs,rootholm,square,gullhaven,cinderwick,lanternmere").split(",");
if (!(RUNS >= 1 && THROTTLE >= 1 && MS >= 500)) throw new Error("--runs and --throttle take a number, at least 1; --ms at least 500");
const given = args.find((a) => /^https?:/.test(a));
const URL_ = given ?? `http://127.0.0.1:${PORT}/`;
// The spot each map is sampled from: its spawn, where a player arrives. ponytail: spawn, not the longest-stood spot; add a SPOTS table when a map's spawn misses its busiest stretch.
const spawnOf = (m) => JSON.parse(readFileSync(new URL(`../web/world/maps/${m}.json`, import.meta.url))).spawn;
const q = (xs, p) => [...xs].sort((a, b) => a - b)[Math.min(xs.length - 1, Math.floor(p * xs.length))];
const f1 = (x) => x.toFixed(1);

let server = null;
if (!given) {
  server = spawn(process.execPath, [fileURLToPath(new URL("serve.mjs", import.meta.url)), String(PORT)], { stdio: "ignore" });
  for (let i = 0; ; i++) {
    if (await fetch(URL_ + "index.html").then((r) => r.ok, () => false)) break;
    if (i > 50) throw new Error(`serve.mjs did not start on ${PORT} (built web/dist?)`);
    await new Promise((r) => setTimeout(r, 200));
  }
}
process.on("exit", () => server?.kill()); // a throw mid-run must not leave serve.mjs holding PW_PORT
const browser = await chromium.launch(process.env.HEADLESS ? { headless: true, args: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"] } : { channel: "chrome", headless: false });
const ctx = await browser.newContext({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 3, isMobile: true, hasTouch: true, locale: "en-US", serviceWorkers: "block" });
const page = await ctx.newPage();
await page.addInitScript(() => sessionStorage.setItem("sixfold.splashed", "1"));
await page.goto(URL_);
await page.getByRole("navigation", { name: "Main menu" }).getByRole("button", { name: /^Explore the world/ }).click({ timeout: 120_000 });
await page.getByRole("button", { name: "Menu", exact: true }).waitFor({ timeout: 120_000 });
const skip = page.getByRole("button", { name: /^Skip/ });
for (let i = 0; i < 8 && (await skip.isVisible().catch(() => false)); i++) await skip.click().catch(() => {}), await page.waitForTimeout(1500);
await page.waitForFunction(() => document.querySelector(".world-host")?.sixfoldWarp, null, { timeout: 120_000 });
const host = (f, ...a) => page.evaluate(([f, a]) => document.querySelector(".world-host")[f](...a), [f, a]);
const cdp = await ctx.newCDPSession(page);
await cdp.send("Performance.enable");
const busy = async () => (await cdp.send("Performance.getMetrics")).metrics.find((m) => m.name === "TaskDuration").value * 1000;
const frames = (ms) => page.evaluate((ms) => new Promise((done) => {
  const out = [], end = performance.now() + ms;
  let last = performance.now();
  const frame = (now) => { out.push(now - last); last = now; now > end ? done(out) : requestAnimationFrame(frame); };
  requestAnimationFrame(frame);
}), ms);

const rows = [];
let failed = 0;
console.log("map          | rAF p50 | rAF p95 | busy p50 | busy p95 | calls | lights | verdict");
for (const map of MAPS) {
  const s = spawnOf(map), deltas = [], busies = [];
  let lights = 0, calls = 0, graphics = "";
  await cdp.send("Emulation.setCPUThrottlingRate", { rate: 1 }); // the warp's load and shader compile are not the sample
  for (let t = 0; (await host("sixfoldStats")).area !== map; t++) {
    if (t > 40) throw new Error("never reached " + map);
    if (await skip.isVisible().catch(() => false)) await skip.click().catch(() => {});
    await host("sixfoldWarp", map, s.x, s.z, s.facing ?? "s");
    await page.waitForTimeout(1500);
  }
  for (let t = 0; t < 6 && (await skip.isVisible().catch(() => false)); t++) await skip.click().catch(() => {}), await page.waitForTimeout(1200);
  await host("sixfoldClock", 22 * 60);
  await page.waitForTimeout(3000);
  await cdp.send("Emulation.setCPUThrottlingRate", { rate: THROTTLE });
  await page.waitForTimeout(2000); // the first throttled frames (JIT, shader recompile) are not the sample
  for (let r = 0; r < RUNS; r++) {
    const b0 = await busy(), d = await frames(MS), b1 = await busy();
    deltas.push(...d);
    busies.push((b1 - b0) / d.length);
    const st = await host("sixfoldStats");
    lights = Math.max(lights, st.lights ?? 0);
    calls = st.calls;
    graphics = st.graphics;
  }
  const busyP95 = q(busies, 0.95), over = busyP95 > BUDGET, tooMany = lights > LIGHT_LIMIT;
  if (over || tooMany) failed++;
  const verdict = over && tooMany ? "OVER budget, OVER lights" : over ? "OVER budget" : tooMany ? "OVER lights" : "ok";
  rows.push(`${map.padEnd(12)} | ${f1(q(deltas, 0.5))} ms | ${f1(q(deltas, 0.95))} ms | ${f1(q(busies, 0.5))} ms | ${f1(busyP95)} ms | ${calls} | ${lights} | ${verdict}  (graphics ${graphics})`);
  console.log(rows.at(-1));
}
console.log(`\nbudget ${BUDGET} ms busy p95 · lights <= ${LIGHT_LIMIT} · ${failed} of ${MAPS.length} maps over`);
await browser.close();
server?.kill();
process.exit(failed ? 1 : 0);
