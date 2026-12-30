// Every screen, in English and French, on desktop and phone (#365): the pictures the 2.0 read-through, design
// audit and press kit look at. Nothing it writes is committed.
//
//   cd web && trunk build --release
//   cd ../e2e && npm ci && node serve.mjs 4173 &
//   node screens.mjs [url] [--out <dir>] [--only <scene,…>] [--lang en|fr|both] [--device desktop|phone|both]
//
// Pictures are <out>/<lang>-<device>-<scene>.jpg (`out` defaults to <tmpdir>/sixfold-screens). Like
// readme-shots.mjs it drives the installed Google Chrome in a visible window (headless has no GPU here and draws
// the world blank), each scene in a fresh context. It exits 1 at the first scene whose landmark never shows, and
// 2 on an argument it does not know.
import { chromium } from "@playwright/test";
import { mkdirSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const DEVICES = {
  desktop: { viewport: { width: 1440, height: 900 } },
  phone: { viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, isMobile: true, hasTouch: true },
};
const LOCALES = { en: "en-US", fr: "fr-FR" };

/** The page's word for it: the `tr(en, fr)` pair at the call site in web/src. */
const t = (lang, en, fr) => (lang === "fr" ? fr : en);
const mainMenu = (page, lang) => page.getByRole("navigation", { name: t(lang, "Main menu", "Menu principal") });

/** Click a title-menu entry by its label in the page's language (each entry also carries a subtitle). */
const menu = (page, lang, en, fr) => mainMenu(page, lang).getByRole("button", { name: new RegExp(`^${t(lang, en, fr)}`) }).click();
const goTo = (en, fr) => (page, lang) => menu(page, lang, en, fr);
/** A screen's main landmark (the title's own `main` does not count). */
const screen = (page) => page.getByRole("main").and(page.locator(":not(.title)"));
const dialog = (name) => (page, lang) => page.getByRole("dialog", { name: t(lang, ...name) });

// Skip the guided duel a fresh player is offered: the title then has Continue and "How to play".
async function skipLesson(page, lang) {
  await menu(page, lang, "Learn to play", "Apprendre à jouer");
  await page.getByRole("button", { name: t(lang, "Skip the lesson", "Passer la leçon") }).click();
  await mainMenu(page, lang).waitFor();
}

const hand = (page, lang) => page.getByRole("list", { name: new RegExp(`^${t(lang, "Your hand", "Votre main")}`) });

// readme-shots.mjs's duel past setup: one Basic Active, and an energy attached on the first turn if the hand holds one.
async function duel(page, lang) {
  await menu(page, lang, "Play a duel", "Jouer un duel");
  await page.getByRole("button", { name: t(lang, "Start the duel", "Lancer le duel") }).click();
  await page.waitForTimeout(2500);
  const playable = (kind) => hand(page, lang).getByRole("button", { name: new RegExp(`${kind}, ${t(lang, "playable", "jouable")}$`) });
  await playable(t(lang, "HP Basic", "PV Base")).first().click();
  await page.getByRole("button", { name: new RegExp(`^${t(lang, "Empty Active spot", "Zone Active vide")}`) }).click();
  await page.getByRole("button", { name: new RegExp(`^${t(lang, "Done", "Terminé")}`) }).click();
  await page.waitForTimeout(25_000); // the AI's first turn
  const energy = playable(t(lang, "Basic energy", "Énergie de base"));
  if (await energy.count()) {
    await energy.first().click();
    await page.getByRole("button", { name: new RegExp(t(lang, "Your Active", "Votre Actif")) }).first().click().catch(() => {});
  }
  await page.keyboard.press("Escape");
  await page.mouse.move(1000, 400);
}

const loading = (page, lang) => page.getByRole("status").filter({ hasText: t(lang, "Loading the world", "Chargement du monde") });
const worldHost = (page) => page.locator(".world-host");

// e2e/shots.spec.ts's intoWorld: the lesson skipped, Continue, the world loaded, its opening scene skipped.
async function intoWorld(page, lang) {
  await skipLesson(page, lang);
  await menu(page, lang, "Continue", "Continuer");
  await page.getByRole("button", { name: "Menu", exact: true }).waitFor();
  await loading(page, lang).waitFor({ state: "hidden", timeout: 120_000 });
  const skip = page.getByRole("button", { name: new RegExp(`^${t(lang, "Skip scene", "Passer la scène")}`) });
  await skip.waitFor();
  await page.waitForTimeout(450); // a scene ignores a skip in its first 400 ms
  await page.keyboard.press("Escape");
  await skip.waitFor({ state: "hidden" });
}

/** The same spot of Sixfold Meadow at `minute` of the day, so the pictures compare. */
const meadowAt = (minute) => async (page, lang) => {
  await intoWorld(page, lang);
  await page.waitForFunction(() => document.querySelector(".world-host")?.sixfoldWarp);
  // Asked again until it lands: a warp asked during a scene or another warp's fade is ignored.
  await page.waitForFunction(() => {
    const h = document.querySelector(".world-host"), s = h.sixfoldStats();
    if (s.area === "overworld" && s.at?.[0] === 25 && s.at?.[1] === 20) return true;
    h.sixfoldWarp("overworld", 25, 20, "n");
  }, null, { polling: 2000 });
  await page.evaluate((m) => document.querySelector(".world-host").sixfoldClock(m), minute);
  await page.evaluate(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))); // drawn at that hour
  await page.waitForFunction(() => document.querySelector(".world-host").sixfoldStats().calls > 0); // the world, not a blank
};

// The champion of e2e/finale.spec.ts: every rival beaten and the finale seen, so Campaign offers the credits.
// The save is rewritten as e2e/helpers.ts's editSave does (`sixfold-save;1;<fnv1a of the sections>`).
async function credits(page, lang) {
  await skipLesson(page, lang);
  await page.evaluate(() => {
    const flags = ["bramble", "marlo", "cinza", "quill", "orla", "lumen", "warden"].map((r) => `f:beat_${r}`).concat("f:intro", "f:finale").join();
    const secs = {};
    let cur = [];
    for (const l of localStorage.getItem("sixfold.save.1").split("\n").slice(1)) {
      const m = /^\[([a-z0-9_]+)\]$/.exec(l);
      if (m) secs[m[1]] = cur = [];
      else cur.push(l);
    }
    secs.progress = [`${secs.progress?.[0] ?? ""},${flags}`];
    secs.world_at = ["overworld,25,13,s"];
    const body = Object.entries(secs).flatMap(([k, v]) => [`[${k}]`, ...v]).join("\n");
    let h = 0x811c9dc5;
    for (const b of new TextEncoder().encode(body)) h = Math.imul(h ^ b, 0x01000193) >>> 0;
    localStorage.setItem("sixfold.save.1", `sixfold-save;1;${h.toString(16).padStart(8, "0")}\n${body}`);
    localStorage.removeItem("sixfold.save.1.prev");
  });
  await page.reload();
  await menu(page, lang, "Campaign", "Campagne");
  await page.getByRole("button", { name: t(lang, "Watch the credits", "Voir le générique") }).click();
}

// `reach` starts on a fresh player's title screen; the picture is taken `settle` ms after `landmark` shows.
const SCENES = [
  { name: "title", reach: async () => {}, landmark: mainMenu, settle: 8000 }, // the world behind the menu
  {
    name: "how-to-play", // the entry replaces "Learn to play" once the lesson is done
    reach: async (page, lang) => (await skipLesson(page, lang), menu(page, lang, "How to play", "Comment jouer")),
    landmark: screen,
  },
  { name: "duel", reach: duel, landmark: hand },
  { name: "decks", reach: goTo("My decks", "Mes decks"), landmark: screen },
  { name: "packs", reach: goTo("Open packs", "Ouvrir des boosters"), landmark: screen },
  { name: "collection", reach: goTo("Collection", "Collection"), landmark: screen },
  { name: "records", reach: goTo("Records", "Palmarès"), landmark: screen },
  { name: "campaign", reach: goTo("Campaign", "Campagne"), landmark: screen },
  {
    name: "language", // no Language menu entry exists: the EN/FR switch is in the title footer, and Settings is its dialog
    reach: (page, lang) => page.locator("summary", { hasText: t(lang, "Settings", "Réglages") }).click(),
    landmark: dialog(["Settings", "Réglages"]),
  },
  { name: "world-day", reach: meadowAt(720), landmark: worldHost, settle: 5000 }, // the warp's fade gone
  { name: "world-night", reach: meadowAt(1320), landmark: worldHost, settle: 5000 },
  {
    name: "world-map",
    reach: async (page, lang) => (await intoWorld(page, lang), page.keyboard.press("m")),
    landmark: (page, lang) => page.getByRole("group", { name: t(lang, "Waymarks", "Bornes de voyage") }),
  },
  {
    name: "game-menu",
    reach: async (page, lang) => (await intoWorld(page, lang), page.keyboard.press("Escape")),
    landmark: dialog(["Menu", "Menu"]),
  },
  {
    name: "credits",
    reach: credits,
    landmark: (page, lang) => page.getByRole("main", { name: t(lang, "Credits", "Générique") }),
    settle: 4000,
  },
];

const args = process.argv.slice(2);
const usage = (msg) => {
  console.error(`screens: ${msg}`);
  process.exit(2);
};
const opts = { "--out": join(tmpdir(), "sixfold-screens"), "--only": null, "--lang": "both", "--device": "both" };
let url = "http://127.0.0.1:4173/";
for (let i = 0; i < args.length; i++) {
  if (Object.hasOwn(opts, args[i])) opts[args[i]] = args[++i] ?? usage(`${args[i - 1]} takes a value`);
  else if (/^https?:/.test(args[i])) url = args[i];
  else usage(`unknown argument ${args[i]}`);
}
const pick = (flag, all) => {
  if (opts[flag] === "both") return all;
  return all.includes(opts[flag]) ? [opts[flag]] : usage(`${flag} takes ${all.join(", ")} or both`);
};
const langs = pick("--lang", Object.keys(LOCALES));
const devices = pick("--device", Object.keys(DEVICES));
const only = opts["--only"]?.split(",");
for (const name of only ?? []) if (!SCENES.some((s) => s.name === name)) usage(`unknown scene ${name}`);
const scenes = SCENES.filter((s) => !only || only.includes(s.name));
const out = opts["--out"];
mkdirSync(out, { recursive: true });

const browser = await chromium.launch({ channel: "chrome", headless: false });

async function open(device, lang) {
  const ctx = await browser.newContext({ ...DEVICES[device], locale: LOCALES[lang], serviceWorkers: "block" });
  const page = await ctx.newPage();
  page.setDefaultTimeout(30_000);
  page.on("dialog", (d) => d.accept()); // "Skip the lesson?"
  const errors = []; // a crash must not pass for a picture: e2e/helpers.ts fails a journey on the same two
  page.on("pageerror", (e) => errors.push(e.message));
  page.on("console", (m) => m.type() === "error" && errors.push(m.text()));
  await page.addInitScript(() => sessionStorage.setItem("sixfold.splashed", "1"));
  await page.goto(url);
  await mainMenu(page, lang).waitFor();
  await page.waitForTimeout(1500);
  return { page, errors };
}

for (const scene of scenes)
  for (const lang of langs)
    for (const device of devices) {
      const id = `${lang}-${device}-${scene.name}`;
      let page, errors, landmark;
      try {
        ({ page, errors } = await open(device, lang));
        landmark = scene.landmark(page, lang);
        await scene.reach(page, lang);
        await landmark.waitFor();
        await page.waitForTimeout(scene.settle ?? 2000);
        await page.screenshot({ path: join(out, `${id}.jpg`), type: "jpeg", quality: 82 });
        if (errors.length) {
          console.error(`screens: ${id} logged an error\n  ${errors[0]}`);
          await browser.close();
          process.exit(1);
        }
        await page.context().close();
        console.log("ok", id);
      } catch (e) {
        console.error(`screens: ${id} never showed ${landmark ?? "the main menu"}\n  ${e.message}`); // the message's call log names the step that failed
        await browser.close();
        process.exit(1);
      }
    }
await browser.close();
console.log(`${scenes.length * langs.length * devices.length} pictures in ${out}`);
