// Screenshots of the world's regions by day and by night, on a desktop and a phone (#350).
//
//   cd e2e && npm ci && node serve.mjs 4410 &   node world-shots.mjs <region|all> [url] [out-dir]
//
// Regions and their spots are in shot-plan.mjs. ONLY=<map,map> takes just those maps' shots (a retake).
// Warps the hero (`el.sixfoldWarp`) and sets the hour (`el.sixfoldClock`), so the shots are repeatable.
// `out-dir` defaults to e2e/shots/ (git-ignored). Like readme-shots.mjs it drives the installed Chrome in a
// visible window: headless draws the world blank. HEADLESS=1 runs headless on SwiftShader instead (CI, no display).
import { chromium } from "@playwright/test";
import { mkdirSync } from "node:fs";
import { REGIONS, pick, onSpot, outPath, defaultOut } from "./shot-plan.mjs";

if (!process.argv[2]) {
  console.error(`usage: node world-shots.mjs <all|${Object.keys(REGIONS).join("|")}> [url] [out-dir]`);
  process.exit(1);
}
const SPOTS = pick(process.argv[2], process.env.ONLY);
const URL_ = process.argv[3] ?? "http://127.0.0.1:4410/";
const OUT = process.argv[4] ?? defaultOut();
mkdirSync(OUT, { recursive: true });

const DEVICES = {
  desktop: { viewport: { width: 1440, height: 900 } },
  phone: { viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, isMobile: true, hasTouch: true },
};
const HIDE = ".world-top,.world-prompt,.world-controls,.world-legend,.world-pad,.world-run,.scene-caption,.coach-hint,.debug-panel{visibility:hidden!important}";

const browser = process.env.HEADLESS
  ? await chromium.launch({ headless: true, args: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"] })
  : await chromium.launch({ channel: "chrome", headless: false });
const SETTLE_MS = 120_000; // on SwiftShader a map takes a while to load, and a first visit plays its scene
let failed = 0;
for (const [device, opts] of Object.entries(DEVICES)) {
  const ctx = await browser.newContext({ ...opts, locale: "en-US", serviceWorkers: "block" });
  const page = await ctx.newPage();
  await page.addInitScript(() => sessionStorage.setItem("sixfold.splashed", "1"));
  await page.goto(URL_);
  await page.getByRole("navigation", { name: "Main menu" }).getByRole("button", { name: /^Explore the world/ }).click({ timeout: 120_000 });
  await page.getByRole("button", { name: "Menu", exact: true }).waitFor({ timeout: 120_000 });
  const skip = page.getByRole("button", { name: /^Skip/ });
  for (let i = 0; i < 8 && (await skip.isVisible().catch(() => false)); i++) await skip.click().catch(() => {}), await page.waitForTimeout(1500);
  await page.waitForFunction(() => document.querySelector(".world-host")?.sixfoldWarp, null, { timeout: 120_000 });
  await page.addStyleTag({ content: HIDE });
  const host = (f, ...a) => page.evaluate(([f, a]) => document.querySelector(".world-host")[f](...a), [f, a]);
  for (const s of SPOTS) {
    for (const [hour, minute] of Object.entries(REGIONS[s.region].hours)) {
      try {
        await host("sixfoldClock", minute);
        // The state itself is waited on (#581): on the spot, free and the camera still for six looks in a row, so
        // shaders are compiled and a scene's pan is over. sixfoldFacing is null while the world is busy (a fade, a
        // scene); no warp is sent then, which would be ignored during a fade and reload the map under a scene. The
        // camera eases back after a pan, slowly on a slow GPU: it is still once the hero's feet stay on the same
        // pixel over a drawn frame (two animation frames, so a stalled page doesn't pass for a still one).
        const deadline = Date.now() + SETTLE_MS;
        for (let calm = 0, last = null; calm < 6; ) {
          if (await skip.isVisible().catch(() => false)) await skip.click().catch(() => {});
          await page.evaluate(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))));
          const free = (await host("sixfoldFacing")) !== null;
          const stats = await host("sixfoldStats");
          const feet = await host("sixfoldFeet");
          const there = onSpot(stats, s);
          const still = !!feet && !!last && Math.hypot(feet[0] - last[0], feet[1] - last[1]) < 1;
          last = feet;
          calm = free && there && still ? calm + 1 : 0;
          if (calm === 0 && Date.now() > deadline) throw new Error(`never settled on [${s.at}] ${s.facing}: ${stats.area} [${stats.at}]`);
          if (free && !there) await host("sixfoldWarp", s.map, s.at[0], s.at[1], s.facing);
          await page.waitForTimeout(calm ? 500 : 1500);
        }
        await page.screenshot({ path: outPath(OUT, s, hour, device), type: "jpeg", quality: 80 });
        console.log("ok  ", s.map, s.i, hour, device);
      } catch (e) {
        failed++;
        console.log("FAIL", s.map, s.i, hour, device, e.message.split("\n")[0]);
      }
    }
  }
  await ctx.close();
}
await browser.close();
process.exitCode = failed ? 1 : 0;
