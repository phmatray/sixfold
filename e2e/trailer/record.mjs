// Records the trailer's takes (menus #376, world #379) from a release build, reproducibly.
//
//   cd e2e && npm ci && node trailer/record.mjs [url] [take ...]
//
// `url` defaults to the live site; pass http://127.0.0.1:4409/ after `node serve.mjs 4409` for a local
// release build. With take names it records only those (see takes.mjs). Writes e2e/clips/trailer/<take>.mp4
// (git-ignored): 3840x2160 at SCALE=2 (the default), H.264, 60 fps; needs ffmpeg on PATH. It drives the
// installed Google Chrome headless, one screenshot per step of page time (capture.mjs), so a take runs far
// slower than it plays. Each take gets a fresh context, so no take sees another's save. The cursor is
// hidden; the UI is not.
import { chromium } from "@playwright/test";
import { mkdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { installFrameClock, recordFrames } from "../capture.mjs";
import { CHROME, CHROME_SELECTORS, TAKES } from "./takes.mjs";

const args = process.argv.slice(2);
const URL_ = args.find((a) => a.startsWith("http")) ?? "https://phmatray.github.io/sixfold/";
const only = args.filter((a) => !a.startsWith("http"));
const SCALE = Number(process.env.SCALE ?? 2);
const OUT = fileURLToPath(new URL("../clips/trailer/", import.meta.url)); // not .pathname: it keeps %20
mkdirSync(OUT, { recursive: true });

const unknown = only.filter((n) => !(n in TAKES));
if (unknown.length) {
  console.error(`unknown take(s): ${unknown.join(", ")}; known: ${Object.keys(TAKES).join(", ")}`);
  process.exit(2);
}

// Headless Chrome needs Metal named on macOS to draw the world on the GPU.
const gpu = process.platform === "darwin" ? ["--use-angle=metal"] : [];
const browser = await chromium.launch({ channel: "chrome", headless: true, args: ["--hide-scrollbars", ...gpu] });
for (const [name, take] of Object.entries(TAKES)) {
  if (only.length && !only.includes(name)) continue;
  const ctx = await browser.newContext({ viewport: { width: 1920, height: 1080 }, deviceScaleFactor: SCALE, locale: "en-US", reducedMotion: "no-preference", serviceWorkers: "block" });
  try {
    const page = await ctx.newPage();
    await installFrameClock(page);
    await page.addInitScript(() => sessionStorage.setItem("sixfold.splashed", "1"));
    await page.goto(URL_);
    await page.addStyleTag({ content: "*{cursor:none!important}" });
    await take.setup(page);
    // The one place every take hides its chrome: from here on the take records, and the chrome must not be drawn.
    await page.addStyleTag({ content: CHROME });
    for (const sel of CHROME_SELECTORS) {
      const shown = await page.locator(sel).evaluateAll((els) => els.filter((e) => e.getClientRects().length).length);
      if (shown) throw new Error(`${name}: ${sel} is still drawn while recording`);
    }
    const summary = await recordFrames(page, take.play.bind(take), take.seconds, OUT + name + ".mp4", { width: 1920 * SCALE, height: 1080 * SCALE });
    console.log(`ok   ${name} ${summary}`);
  } catch (e) {
    console.log(`FAIL ${name} ${String(e.message ?? e).split("\n")[0]}`);
    process.exitCode = 1;
  } finally {
    await ctx.close();
  }
}
await browser.close();
