// Photographs every keyframe of every reveal shot, held still, on a desktop and a phone (#382).
//
//   cd web && trunk serve &   cd e2e && HEADLESS=1 node reveal-shots.mjs http://127.0.0.1:8080/ [out-dir] [map…]
//
// A reveal shot is the `shot:` cue of a map's `reveal_` script (web/world/maps/*.json), played in its file
// web/world/shots/<name>.json. This needs a debug build (`?debug`): `el.sixfoldShotFrame(name, i)` holds keyframe
// i, `el.sixfoldWarp` puts the hero on the map and `el.sixfoldClock` sets the hour, so each still is repeatable.
// Each held pose is checked: the pitch the frame loop draws (`sixfoldStats().camera.pitch`) must be the one its
// keyframe implies, within 1 degree, or the script prints `MISMATCH` and exits 1. `out-dir` defaults to e2e/shots/.
// Like the other *-shots.mjs scripts it drives the installed Chrome in a window: headless draws the world blank,
// unless HEADLESS=1 (SwiftShader).
import { chromium } from "@playwright/test";
import { mkdirSync, readdirSync, readFileSync } from "node:fs";

const URL_ = new URL(process.argv[2] ?? "http://127.0.0.1:8080/");
URL_.searchParams.set("debug", "");
const OUT = (process.argv[3] ?? new URL("./shots/", import.meta.url).pathname).replace(/\/?$/, "/");
const ONLY = new Set(process.argv.slice(4));
mkdirSync(OUT, { recursive: true });

const WORLD = new URL("../web/world/", import.meta.url).pathname;
const DEVICES = {
  desktop: { viewport: { width: 1440, height: 900 } },
  phone: { viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, isMobile: true, hasTouch: true },
};
const HIDE = ".world-top,.world-prompt,.world-controls,.world-legend,.world-pad,.world-run,.scene-caption,.coach-hint,.debug-panel{visibility:hidden!important}";
const MINUTE_NOON = 12 * 60;
const TOLERANCE = 1; // degrees

// Every reveal: its map, its spawn, and the shot it plays (a `reveal_` script whose `do` holds a `shot:` cue).
const reveals = [];
for (const f of readdirSync(WORLD + "maps").filter((f) => f.endsWith(".json")).sort()) {
  const map = JSON.parse(readFileSync(WORLD + "maps/" + f, "utf8"));
  const name = f.replace(/\.json$/, "");
  if (ONLY.size && !ONLY.has(name)) continue;
  for (const script of map.scripts ?? []) {
    if (!script.id?.startsWith("reveal_")) continue;
    for (const step of script.steps ?? [])
      for (const cue of step.do ?? []) {
        const m = /^shot:(.+)$/.exec(cue);
        if (m) reveals.push({ map: name, spawn: map.spawn, shot: m[1] });
      }
  }
}
const keyframesOf = (shot) => {
  const st = JSON.parse(readFileSync(WORLD + "shots/" + shot + ".json", "utf8"));
  const cam = st.sheetsById[shot].sequence.tracksByObject.camera;
  return cam.trackData[Object.values(cam.trackIdByPropPath)[0]].keyframes.length;
};
// The pitch (degrees) a keyframe's pose implies: the camera looks down at its target from x, y, z.
const pitchOf = (p) => (Math.atan2(p.y - p.ty, Math.hypot(p.x - p.tx, p.z - p.tz)) * 180) / Math.PI;

const browser = await chromium.launch(process.env.HEADLESS ? { headless: true, args: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"] } : { channel: "chrome", headless: false });
let failed = 0;
for (const [device, opts] of Object.entries(DEVICES)) {
  const ctx = await browser.newContext({ ...opts, locale: "en-US", serviceWorkers: "block" });
  const page = await ctx.newPage();
  await page.addInitScript(() => sessionStorage.setItem("sixfold.splashed", "1"));
  await page.goto(URL_.href);
  await page.getByRole("navigation", { name: "Main menu" }).getByRole("button", { name: /^Explore the world/ }).click({ timeout: 120_000 });
  await page.getByRole("button", { name: "Menu", exact: true }).waitFor({ timeout: 120_000 });
  const skip = page.getByRole("button", { name: /^Skip/ });
  await page.waitForFunction(() => document.querySelector(".world-host")?.sixfoldShotFrame, null, { timeout: 120_000 });
  await page.addStyleTag({ content: HIDE });
  const host = (f, ...a) => page.evaluate(([f, a]) => document.querySelector(".world-host")[f](...a), [f, a]);
  for (const r of reveals) {
    try {
      // Asked again until it lands: a warp asked during a scene or another warp's fade is ignored. The reveal's own
      // scene plays on arrival: skipped, so the held frames are the only camera.
      const { x, z, facing } = r.spawn;
      for (let t = 0; (await host("sixfoldStats")).area !== r.map; t++) {
        if (t > 40) throw new Error("never reached " + r.map);
        if (await skip.isVisible().catch(() => false)) await skip.click().catch(() => {});
        await host("sixfoldWarp", r.map, x, z, facing);
        await page.waitForTimeout(1500);
      }
      await host("sixfoldClock", MINUTE_NOON);
      for (let t = 0; t < 6 && (await skip.isVisible().catch(() => false)); t++) await skip.click().catch(() => {}), await page.waitForTimeout(1200);
      await host("sixfoldClock", MINUTE_NOON);
      for (let i = 0; i < keyframesOf(r.shot); i++) {
        const pose = await host("sixfoldShotFrame", r.shot, i);
        const want = pitchOf(pose);
        // Wait on the state, not on time: the drawn pitch is polled until it is within tolerance of the keyframe and
        // two reads in a row agree (software GL eases into a held keyframe, and a stale frame can read the same value
        // twice). Bounded: a keyframe that really is off never converges, so it still prints MISMATCH after the timeout.
        const pitchNow = () => host("sixfoldStats").then((s) => s.camera.pitch);
        let drawn = await pitchNow();
        let prev = NaN;
        for (let t = 0; t < 60; t++) {
          if (Math.abs(drawn - want) < TOLERANCE && Math.abs(drawn - prev) < 0.01) break;
          await page.waitForTimeout(100);
          prev = drawn;
          drawn = await pitchNow();
        }
        if (Math.abs(drawn - want) >= TOLERANCE) {
          failed++;
          console.log("MISMATCH", "reveal_" + r.map, "k" + i, device, `drawn ${drawn.toFixed(1)} want ${want.toFixed(1)}`);
        }
        const file = `${OUT}reveal_${r.map}-k${i}-${device}.png`;
        await page.screenshot({ path: file });
        console.log("ok  ", "reveal_" + r.map, "k" + i, device);
      }
    } catch (e) {
      failed++;
      console.log("FAIL", r.map, device, e.message.split("\n")[0]);
    } finally {
      await host("sixfoldShotFrame", null);
    }
  }
  await ctx.close();
}
await browser.close();
process.exitCode = failed ? 1 : 0;
