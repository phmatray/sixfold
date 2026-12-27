// A headless level-design overlay pass over every outdoor map (#366): each map's arrivals (the spawn and the landing
// tile of every exit), by day (12:00) and by night (22:00), at 1440x900 and 390x844. One overlay capture (visibility,
// pois, links, lights) and one clean capture per stop, and report.json with what each layer drew.
//
//   cd web && trunk build --dist dist-debug          # a DEBUG build: ?debug is honoured only there
//   cd ../e2e && npm ci && node world-ld-pass.mjs [url] [out-dir] [--maps a,b]
//
// Without `url` it serves ../web/dist-debug itself (on PW_PORT, default 4404). out-dir defaults to e2e/ld-pass/ (git-ignored).
// HEADLESS=1 runs headless Chromium on SwiftShader (no display); without it, the installed Chrome in a visible window.
// Exit 1 when a warp never lands, a night stop has more than 6 live point lights, or a stop's `links` count differs
// from the map's exits + warps (the overlay and the data disagree). The captures are evidence for the audit and the
// owner (docs/LEVEL_DESIGN.md §9), never committed.
import { chromium } from "@playwright/test";
import { spawn } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { plan } from "./ld-pass-plan.mjs";

const argv = process.argv.slice(2).flatMap((a) => (a.startsWith("--maps=") ? ["--maps", a.slice(7)] : [a])); // --maps a,b or --maps=a,b
const mi = argv.indexOf("--maps");
const only = mi >= 0 ? argv[mi + 1]?.split(",") : null;
if (mi >= 0 && !only?.[0]) throw new Error("--maps takes a comma-separated list of map ids");
const rest = argv.filter((a, i) => !a.startsWith("--") && i !== mi + 1);
const given = rest.find((a) => /^https?:/.test(a));
const OUT = rest.find((a) => a !== given) ?? fileURLToPath(new URL("./ld-pass/", import.meta.url));
const PORT = +(process.env.PW_PORT ?? 4404), LIGHT_LIMIT = 6;
const WORLD = fileURLToPath(new URL("../web/world/", import.meta.url));
const base = given ?? `http://127.0.0.1:${PORT}/`;
const URL_ = base + (base.includes("?") ? "&debug" : "?debug");
const stops = plan(WORLD).filter((s) => !only || only.includes(s.map));
if (!stops.length) throw new Error(`no stops for --maps ${only}`);
mkdirSync(OUT, { recursive: true });
const data = {};
const dataOf = (map) => (data[map] ??= JSON.parse(readFileSync(join(WORLD, "maps", `${map}.json`))));

let server = null;
if (!given) {
  const dist = fileURLToPath(new URL("../web/dist-debug/", import.meta.url));
  server = spawn(process.execPath, [fileURLToPath(new URL("serve.mjs", import.meta.url)), String(PORT)], { stdio: "ignore", env: { ...process.env, DIST: dist } });
  for (let i = 0; ; i++) {
    if (await fetch(base + "index.html").then((r) => r.ok, () => false)) break;
    if (i > 50) throw new Error(`serve.mjs did not start on ${PORT} (built web/dist-debug?)`);
    await new Promise((r) => setTimeout(r, 200));
  }
}
process.on("exit", () => server?.kill());

const DEVICES = {
  "1440x900": { viewport: { width: 1440, height: 900 } },
  "390x844": { viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, isMobile: true, hasTouch: true },
};
const HIDE = ".world-top,.world-prompt,.world-controls,.world-legend,.world-pad,.world-run,.scene-caption,.coach-hint,.debug-panel{visibility:hidden!important}";
const LAYERS = ["visibility", "pois", "links", "lights"];
const browser = await chromium.launch(process.env.HEADLESS
  ? { headless: true, args: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"] }
  : { channel: "chrome", headless: false });
const rows = [];
let failed = 0;
const fail = (row, why) => ((row.problems ??= []).push(why), failed++);
for (const [viewport, opts] of Object.entries(DEVICES)) {
  const mine = stops.filter((s) => s.viewport === viewport);
  if (!mine.length) continue;
  const ctx = await browser.newContext({ ...opts, locale: "en-US", serviceWorkers: "block" });
  const page = await ctx.newPage();
  await page.addInitScript(() => sessionStorage.setItem("sixfold.splashed", "1"));
  await page.goto(URL_);
  await page.getByRole("navigation", { name: "Main menu" }).getByRole("button", { name: /^Explore the world/ }).click({ timeout: 120_000 });
  await page.getByRole("button", { name: "Menu", exact: true }).waitFor({ timeout: 120_000 });
  const skip = page.getByRole("button", { name: /^Skip/ });
  for (let i = 0; i < 8 && (await skip.isVisible().catch(() => false)); i++) await skip.click().catch(() => {}), await page.waitForTimeout(1500);
  await page.waitForFunction(() => document.querySelector(".world-host")?.sixfoldDebug, null, { timeout: 120_000 }); // absent in a release build
  await page.addStyleTag({ content: HIDE });
  const host = (f, ...a) => page.evaluate(([f, a]) => document.querySelector(".world-host")[f](...a), [f, a]);
  for (const s of mine) {
    const row = { map: s.map, i: s.i, what: s.what, hour: s.hour, viewport, counts: null, lit: null };
    rows.push(row);
    try {
      // Asked again until it lands: a warp asked during a scene or another warp's fade is ignored.
      for (let t = 0; (await host("sixfoldStats")).area !== s.map; t++) {
        if (t > 40) throw new Error("never reached " + s.map);
        if (await skip.isVisible().catch(() => false)) await skip.click().catch(() => {});
        await host("sixfoldWarp", s.map, s.x, s.z, s.facing);
        await page.waitForTimeout(1500);
      }
      const minute = +s.hour.slice(0, 2) * 60 + +s.hour.slice(3);
      await host("sixfoldWarp", s.map, s.x, s.z, s.facing);
      await host("sixfoldClock", minute);
      for (let t = 0; t < 6 && (await skip.isVisible().catch(() => false)); t++) await skip.click().catch(() => {}), await page.waitForTimeout(1200); // the intro scene
      await host("sixfoldClock", minute);
      await page.waitForTimeout(3000); // shaders compiled, the fade gone, the lamps eased to the hour
      const ld = await host("sixfoldDebug", LAYERS);
      await page.waitForTimeout(500);
      await page.screenshot({ path: join(OUT, s.ld), type: "jpeg", quality: 80 });
      await host("sixfoldDebug", ["clean"]);
      await page.waitForTimeout(500);
      await page.screenshot({ path: join(OUT, s.clean), type: "jpeg", quality: 80 });
      row.counts = ld.counts;
      row.lit = ld.lit;
      const m = dataOf(s.map), links = (m.exits ?? []).length + (m.warps ?? []).length;
      if (ld.counts.links !== links) fail(row, `links ${ld.counts.links} != exits + warps ${links}`);
      if (s.hour === "22:00" && ld.lit > LIGHT_LIMIT) fail(row, `${ld.lit} live point lights, over ${LIGHT_LIMIT}`);
    } catch (e) {
      fail(row, e.message.split("\n")[0]);
    }
    console.log(row.problems ? "FAIL" : "ok  ", s.map, s.i, s.what, s.hour, viewport, row.problems?.join("; ") ?? `lit ${row.lit}`);
  }
  await ctx.close();
}
await browser.close();
writeFileSync(join(OUT, "report.json"), JSON.stringify(rows, null, 1));
const night = {};
for (const r of rows) if (r.hour === "22:00" && r.lit != null) night[r.map] = Math.max(night[r.map] ?? 0, r.lit);
console.log(`\n${rows.length} stops, ${failed} problems · max night lit per map: ${Object.entries(night).map(([k, v]) => `${k} ${v}`).join(", ")}`);
process.exit(failed ? 1 : 0);
