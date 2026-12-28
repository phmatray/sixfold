// A long session (#368): does the JS heap or the frame time creep up over an evening of region changes?
//
//   cd web && trunk build --release
//   cd ../e2e && npm ci && node long-session.mjs [url] [--minutes 60] [--growth 20] [--slow 25] [--throttle 1]
//
// Without `url` it serves ../web/dist itself (on PW_PORT, default 4404). Like perf-night.mjs it drives the
// installed Google Chrome in a visible window (headless has no GPU here and draws the world blank). It exits 0 when
// the heap and the median frame stayed within --growth and --slow percent of the first window, 1 when one did not
// (or three hops in a row failed), and 2 on a bad argument.
import { chromium } from "@playwright/test";
import { spawn } from "node:child_process";
import { fileURLToPath } from "node:url";

const usage = (msg) => {
  console.error(`long-session: ${msg}`);
  process.exit(2);
};
const args = process.argv.slice(2);
const opts = { "--minutes": 60, "--growth": 20, "--slow": 25, "--throttle": 1 };
let given;
for (let i = 0; i < args.length; i++) {
  if (Object.hasOwn(opts, args[i])) {
    const v = args[++i];
    opts[args[i - 1]] = v?.trim() && Number.isFinite(+v) ? +v : usage(`${args[i - 1]} takes a number`);
  } else if (/^https?:/.test(args[i])) given = args[i];
  else usage(`unknown argument ${args[i]}`);
}
const { "--minutes": MINUTES, "--growth": GROWTH, "--slow": SLOW, "--throttle": THROTTLE } = opts;
if (MINUTES < 1 || THROTTLE < 1) usage("--minutes and --throttle are at least 1");
const PORT = +(process.env.PW_PORT ?? 4404);
const URL_ = given ?? `http://127.0.0.1:${PORT}/`;

const HOP_MS = 20_000, SAMPLE_MS = 15_000; // a window ends with 5 s to settle and 10 s of frames
// A window every 5 minutes; a smoke run under 10 minutes has two, to have something to compare.
const WINDOWS = MINUTES < 10 ? 2 : Math.floor(MINUTES / 5);
const WINDOW_MS = (MINUTES * 60_000) / WINDOWS;

const median = (xs) => [...xs].sort((a, b) => a - b)[xs.length >> 1];
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const pct = (first, last) => ((last - first) / first) * 100;
const signed = (x) => `${x < 0 ? "" : "+"}${x.toFixed(1)}%`;

const errors = []; // a wasm panic leaves the world's JS loop warping: without this it would pass
async function session() {
  const browser = await chromium.launch({
    channel: "chrome",
    headless: false,
    // An hour-long run gets covered by other windows: keep its frames coming.
    args: ["--disable-backgrounding-occluded-windows", "--disable-background-timer-throttling", "--disable-renderer-backgrounding"],
  });
  const ctx = await browser.newContext({ viewport: { width: 1280, height: 720 }, locale: "en-US", serviceWorkers: "block" });
  const page = await ctx.newPage();
  page.setDefaultTimeout(120_000);
  page.on("dialog", (d) => d.accept()); // "Skip the lesson?"
  await page.addInitScript(() => sessionStorage.setItem("sixfold.splashed", "1"));
  await page.goto(URL_);

  // e2e/shots.spec.ts's intoWorld, with every map seen and every waymark lit so the world map can travel.
  const menu = (name) => page.getByRole("navigation", { name: "Main menu" }).getByRole("button", { name }).click();
  await menu(/^Learn to play/);
  await page.getByRole("button", { name: "Skip the lesson" }).click();
  await page.getByRole("navigation", { name: "Main menu" }).waitFor();
  const atlas = await (await fetch(new URL("world/atlas.json", URL_))).json();
  // The save is rewritten as e2e/helpers.ts's editSave does (`sixfold-save;1;<fnv1a of the sections>`).
  await page.evaluate((flags) => {
    const secs = {};
    let cur = [];
    for (const l of localStorage.getItem("sixfold.save.1").split("\n").slice(1)) {
      const m = /^\[([a-z0-9_]+)\]$/.exec(l);
      if (m) secs[m[1]] = cur = [];
      else cur.push(l);
    }
    secs.progress = [[secs.progress?.[0], ...flags].filter(Boolean).join()];
    const body = Object.entries(secs).flatMap(([k, v]) => [`[${k}]`, ...v]).join("\n");
    let h = 0x811c9dc5;
    for (const b of new TextEncoder().encode(body)) h = Math.imul(h ^ b, 0x01000193) >>> 0;
    localStorage.setItem("sixfold.save.1", `sixfold-save;1;${h.toString(16).padStart(8, "0")}\n${body}`);
    localStorage.removeItem("sixfold.save.1.prev");
  }, [...atlas.maps.map((m) => `f:seen_${m.id}`), ...atlas.waymarks.map((w) => `f:way_${w.id}`)]);
  await page.reload();
  // From here on: the reload above cuts the title's world loads short, which the dying page logs.
  page.on("pageerror", (e) => errors.push(e.message));
  page.on("console", (m) => m.type() === "error" && errors.push(m.text()));
  await menu(/^Continue/);
  await page.getByRole("button", { name: "Menu", exact: true }).waitFor();
  await page.waitForFunction(() => document.querySelector(".world-host")?.sixfoldWarp);

  // Every outdoor map, on its waymark tile, else on its spawn (8 maps have no waymark).
  const ring = await Promise.all(atlas.maps.map(async ({ id }) => {
    const at = atlas.waymarks.find((w) => w.map === id) ?? (await (await fetch(new URL(`world/maps/${id}.json`, URL_))).json()).spawn;
    return { map: id, x: at.x, z: at.z };
  }));

  const stats = () => page.evaluate(() => document.querySelector(".world-host").sixfoldStats());
  const warp = (d) => page.evaluate((d) => document.querySelector(".world-host").sixfoldWarp(d.map, d.x, d.z, "n"), d);
  // A cutscene or a talk left open would block the world map and hold the frame on a sheet.
  async function clear() {
    for (let i = 0; i < 4; i++) {
      const open = page.getByRole("button", { name: /^Skip scene/ }).or(page.getByRole("dialog"));
      if (!(await open.first().isVisible())) return;
      await page.waitForTimeout(450); // a scene ignores a skip in its first 400 ms
      await page.keyboard.press("Escape");
    }
  }

  const visited = new Set();
  let failed = 0, missed = 0, travels = 0, attempts = 0, hops = 0, next = 0, post = 0;
  const calls = []; // draw calls summed over each lap of the ring
  let lapCalls = 0, lapMaps = 0;
  async function arrive(map) {
    const ok = await page.waitForFunction((m) => document.querySelector(".world-host").sixfoldStats().area === m, map, { timeout: 10_000 }).then(() => true, () => false);
    failed = ok ? 0 : failed + 1;
    if (ok) visited.add(map);
    else missed++;
    if (failed >= 3) throw new Error(`3 hops in a row never arrived, the last one to ${map}`);
    await page.waitForTimeout(2000); // the fade gone, the map drawn
    await clear();
    return ok;
  }
  async function hopRing() {
    const d = ring[next++ % ring.length];
    await clear();
    await warp(d);
    if (await arrive(d.map)) lapCalls += (await stats()).calls, lapMaps++;
    if (next % ring.length === 0) {
      if (lapMaps === ring.length) calls.push(lapCalls); // a lap with a failed hop doesn't compare
      lapCalls = lapMaps = 0;
    }
  }
  async function travel() {
    await clear();
    const { area } = await stats();
    let i = post++ % atlas.waymarks.length;
    if (atlas.waymarks[i].map === area) i = post++ % atlas.waymarks.length;
    attempts++; // "You are here" can't be travelled to
    await page.keyboard.press("m");
    const target = page.getByRole("group", { name: "Waymarks" }).locator(`[data-way="${i}"]`);
    // The first click picks a post, the second travels (one is enough on the post already picked).
    await target.click({ timeout: 10_000 }).catch(() => {});
    if (await target.isVisible()) await target.click({ timeout: 10_000 }).catch(() => {});
    if (await arrive(atlas.waymarks[i].map)) travels++;
    if (await target.isVisible()) await page.keyboard.press("Escape");
  }

  console.log(`${URL_} · ${MINUTES} min · CPU ${THROTTLE}× slower · a warm-up lap of ${ring.length} maps first`);
  while (next < ring.length) await hopRing();

  const cdp = await ctx.newCDPSession(page);
  await cdp.send("Emulation.setCPUThrottlingRate", { rate: THROTTLE });
  // Every window is measured on the same spot at the same hour, so the first and the last compare.
  const ref = ring.find((d) => d.map === "overworld");
  async function window_() {
    await clear();
    await warp(ref);
    if (!(await arrive(ref.map))) throw new Error(`a window's warp back to ${ref.map} never arrived`);
    if (await page.getByRole("dialog").isVisible()) throw new Error("a sheet stayed open over the window's measure");
    await page.evaluate(() => document.querySelector(".world-host").sixfoldClock(12 * 60));
    await page.waitForTimeout(3000);
    const deltas = await page.evaluate(() => new Promise((done) => {
      const out = [], end = performance.now() + 10_000;
      let last = performance.now();
      const frame = (now) => {
        out.push(now - last);
        last = now;
        if (now > end) return done(out);
        requestAnimationFrame(frame);
      };
      requestAnimationFrame(frame);
    }));
    await cdp.send("HeapProfiler.collectGarbage");
    const heap = await cdp.send("Runtime.getHeapUsage");
    return { heapMB: heap.usedSize / 2 ** 20, buffersMB: heap.backingStorageSize / 2 ** 20, frameMs: median(deltas), calls: (await stats()).calls, hops };
  }

  console.log("\nwindow  minute  hops  heap MB  buffers MB  frame ms  draw calls");
  const rows = [], start = Date.now();
  let timed = 0; // hops since the warm-up
  for (let w = 0; w < WINDOWS; w++) {
    const end = start + (w + 1) * WINDOW_MS - SAMPLE_MS;
    hops = 0;
    while (Date.now() < end - 1000) {
      const slot = Date.now() + HOP_MS;
      await (++timed % 5 === 0 ? travel() : hopRing());
      hops++;
      await sleep(Math.max(0, Math.min(slot, end) - Date.now()));
    }
    const r = await window_();
    rows.push(r);
    console.log([String(w + 1).padStart(6), ((Date.now() - start) / 60_000).toFixed(1).padStart(6), String(r.hops).padStart(4), r.heapMB.toFixed(1).padStart(7), (r.buffersMB ?? NaN).toFixed(1).padStart(10), r.frameMs.toFixed(1).padStart(8), String(r.calls).padStart(10)].join("  "));
  }
  await browser.close();
  console.log(`\nmaps visited: ${visited.size}/${ring.length}: ${[...visited].join(", ")}`);
  console.log(`fast travels: ${travels}/${attempts} · hops that never arrived: ${missed}`);
  console.log(`draw calls, summed over a lap's maps: ${calls.join(", ")}`);
  if (attempts && !travels) throw new Error("fast travel never arrived");
  return rows;
}

let server = null;
if (!given) {
  server = spawn(process.execPath, [fileURLToPath(new URL("serve.mjs", import.meta.url)), String(PORT)], { stdio: "ignore" });
  for (let i = 0; ; i++) {
    if (await fetch(URL_ + "index.html").then((r) => r.ok, () => false)) break;
    if (i > 50) throw new Error(`serve.mjs did not start on ${PORT} (built web/dist?)`);
    await sleep(200);
  }
  await sleep(300); // a port already taken answers the probe with someone else's build: our server is then dead
  if (server.exitCode !== null) throw new Error(`serve.mjs did not start on ${PORT} (port taken?)`);
}
try {
  const rows = await session();
  const first = rows[0], last = rows.at(-1);
  const heap = pct(first.heapMB, last.heapMB), frame = pct(first.frameMs, last.frameMs);
  const over = [
    heap > GROWTH && `heap ${signed(heap)} > ${GROWTH}%`,
    frame > SLOW && `frame ${signed(frame)} > ${SLOW}%`,
    errors.length && `the page logged ${errors.length} errors`,
  ].filter(Boolean);
  for (const o of over) console.log(`long-session: ${o}`);
  if (!over.length) console.log(`long-session: ok, heap ${signed(heap)} (limit ${GROWTH}%), frame ${signed(frame)} (limit ${SLOW}%)`);
  process.exitCode = over.length ? 1 : 0;
} catch (e) {
  console.error(`long-session: ${e.message}`);
  process.exitCode = 1;
} finally {
  if (errors.length) console.log(`page errors: ${errors.length}, the first: ${errors[0]}`);
  server?.kill();
}
process.exit();
