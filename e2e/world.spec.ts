import { readFileSync } from "node:fs";
import { join } from "node:path";
import { expect, test, editSave, frames, menuItem, readSave, skipSplash, title, titleSettled, warpTo, type Page } from "./helpers";

/** Where the save says the hero stands: `map,x,z,facing`. */
const at = async (page: Page) => (await readSave(page)).world_at?.[0] ?? "";

/**
 * Hold an arrow key until the saved position matches `want`, checked every frame. Allowed 600 frames, not
 * seconds: the world moves by frames (at most 0.05 s of walking each, world.js), so a walk and a door's
 * load take about as many on CI's software GL, where one frame can take seconds, as anywhere else.
 */
async function walk(page: Page, key: string, want: RegExp) {
  // Pressed at once (as the last walk's door may still be fading in: the press must count), then counted.
  await page.keyboard.down(key);
  try {
    await page.evaluate(() => ((window as unknown as { walked: number }).walked = 0));
    await page.waitForFunction(
      ([src, max]) => {
        const at = /\[world_at\]\n(.*)/.exec(localStorage.getItem("sixfold.save.1") ?? "")?.[1] ?? "";
        if (new RegExp(src).test(at)) return true;
        const w = window as unknown as { walked: number };
        if (++w.walked > max) throw new Error(`still at "${at}" after ${max} frames`);
        return false;
      },
      [want.source, 600] as const,
      { polling: "raf", timeout: 0 },
    );
  } finally {
    await page.keyboard.up(key);
  }
}

/** The world screen is up and its scene has loaded (the loading line is gone). */
async function loaded(page: Page) {
  await expect(page.getByRole("button", { name: "Menu", exact: true })).toBeVisible();
  await expect(page.getByRole("status").filter({ hasText: "Loading the world" })).toBeHidden({ timeout: 60_000 });
}

test("the world: walk, take a door and back, open the menu, and Continue resumes there @webkit", async ({ page }) => {
  page.on("dialog", (d) => d.accept());
  await title(page);
  // Past the lesson, the title offers Continue.
  await menuItem(page, "Learn to play").click();
  await page.getByRole("button", { name: "Skip the lesson" }).click();
  await menuItem(page, "Continue").click();

  // A new game opens on the meadow's intro scene: Escape skips it.
  await loaded(page);
  const skip = page.getByRole("button", { name: /^Skip/ });
  await expect(skip).toBeVisible();
  // A scene ignores a skip in its first 400 ms (#155).
  await page.waitForTimeout(450);
  await page.keyboard.press("Escape");
  await expect(skip).toBeHidden();

  // Up the path and through the shop's door, then back out.
  await expect.poll(() => at(page)).toMatch(/^overworld,/);
  const start = await at(page);
  await walk(page, "ArrowUp", /^shop,/);
  await walk(page, "ArrowDown", /^overworld,/);
  await walk(page, "ArrowDown", /^overworld,25,1[4-9],/);
  expect(await at(page)).not.toEqual(start);
  // The controls hint has done its job once the hero has walked: it fades for good.
  await expect(page.locator(".world-hint")).toHaveClass(/gone/);
  expect(await page.evaluate(() => localStorage.getItem("sixfold.hint-seen"))).toBe("1");

  // Escape opens the in-game menu, and closes it.
  await page.keyboard.press("Escape");
  const menu = page.getByRole("dialog", { name: "Menu" });
  await expect(menu).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(menu).toBeHidden();

  // Reload: Continue puts the hero back on the saved tile (the scene would
  // save its spawn tile on its first frame otherwise). The scene marks the
  // hero's tile on its host only outside a cutscene, so this also says the
  // intro didn't play again.
  const saved = await at(page);
  await page.reload();
  await titleSettled(page);
  await menuItem(page, "Continue").click();
  await loaded(page);
  await expect(page.locator("[data-hero]")).toHaveAttribute("data-hero", saved.split(",").slice(1).join(","));
  expect(await at(page)).toEqual(saved);
});

test("a duelist's challenge stays in the world: their words, the terms, arrows and Escape", async ({ page }) => {
  await title(page);
  await menuItem(page, "Explore the world").click();
  await loaded(page);
  // The intro scene: wait for it to be playing before skipping it. Escape pressed before it starts
  // skips nothing, and the scene then plays over the warp below (moving the hero, holding input).
  const skip = page.getByRole("button", { name: /^Skip/ });
  await expect(skip).toBeVisible();
  // A scene ignores a skip in its first 400 ms (#155).
  await page.waitForTimeout(450);
  await page.keyboard.press("Escape");
  await expect(skip).toBeHidden();
  // Face Tobin from the tile south of him (out of his line of sight, so he
  // doesn't come over on his own) and talk to him: he challenges.
  await page.locator(".world-host").evaluate((el) => (el as unknown as { sixfoldWarp: (...a: unknown[]) => void }).sixfoldWarp("overworld", 23, 28, "n"));
  await expect(page.locator("[data-hero]")).toHaveAttribute("data-hero", /^23,28/, { timeout: 15_000 });
  // The act prompt shows only when a press would act (world.js): then E talks. (A key press,
  // not a click: a click's own 15 s wait would run into the hold below.)
  const prompt = page.getByRole("button", { name: /^Talk to Tobin/ });
  await expect(prompt).toBeVisible();
  await page.keyboard.press("e");
  // The map's first talk opens at once: a bust not drawn yet follows (#159).
  const talk = page.locator(".talk-box");
  await expect(talk).toBeVisible();
  while (await talk.isVisible()) {
    await page.keyboard.press("Enter");
    await page.waitForTimeout(400);
  }

  const offer = page.getByRole("dialog", { name: "Challenge Tobin?" });
  await expect(offer).toBeVisible();
  await expect(offer).toContainText("Duel me!"); // the line he just said
  await expect(offer).toContainText("Laid-back");
  await expect(offer).not.toContainText(/\bAI\b/);
  const go = offer.getByRole("button", { name: /^Challenge/ });
  await expect(go).toBeFocused();
  // Arrows move between the answers; Escape is Not now.
  await page.keyboard.press("ArrowLeft");
  await expect(offer.getByRole("button", { name: /^Not now/ })).toBeFocused();
  await page.keyboard.press("ArrowRight");
  await expect(go).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(offer).toBeHidden();
});

test("on a phone, a tap on the ground walks only once Options allow it @phone", async ({ page }, info) => {
  test.skip(info.project.name !== "phone", "taps are a touch screen's");
  await title(page);
  await menuItem(page, "Explore the world").click();
  await loaded(page);
  const skip = page.getByRole("button", { name: /^Skip/ });
  await expect(skip).toBeVisible();
  await page.waitForTimeout(450); // a scene ignores a skip in its first 400 ms (#155)
  await skip.click();
  await expect(skip).toBeHidden();
  const host = page.locator(".world-host");
  await expect(host).toHaveAttribute("data-hero", /\d/);
  const canvas = host.locator("canvas");
  const box = (await canvas.boundingBox())!;
  // The path a few tiles below the hero (the camera keeps the hero near the middle).
  const ground = { x: box.width / 2, y: box.height * 0.72 };

  // By default the on-screen arrows walk; a tap on the scene does nothing.
  const start = await host.getAttribute("data-hero");
  await canvas.tap({ position: ground });
  await page.waitForTimeout(1500);
  expect(await host.getAttribute("data-hero")).toEqual(start);

  // Options: tap to walk, kept in this browser. (Once the page is free: see `frames`.)
  await frames(page);
  await page.getByRole("button", { name: "Menu", exact: true }).click();
  await page.getByRole("tab", { name: "Options" }).click();
  const option = page.getByRole("checkbox", { name: /Tap the ground to walk/ });
  await expect(option).not.toBeChecked();
  await option.check();
  expect(await page.evaluate(() => localStorage.getItem("sixfold.tap-walk"))).toBe("1");
  await page.getByRole("button", { name: "Close", exact: true }).click();

  await canvas.tap({ position: ground });
  await expect.poll(() => host.getAttribute("data-hero"), { timeout: 10_000 }).not.toEqual(start);
});

test("a release build ignores ?debug: the overlays (web/world/debug.js) are never fetched", async ({ page }) => {
  const asked: string[] = [];
  page.on("request", (r) => asked.push(r.url()));
  await skipSplash(page);
  await page.goto("/?debug&edit");
  await menuItem(page, "Explore the world").click();
  await loaded(page);
  await page.waitForTimeout(1000);
  expect(asked.some((u) => u.includes("/world/world.js"))).toBe(true);
  expect(asked.filter((u) => /\/world\/(debug|editor)\.js/.test(u))).toEqual([]);
  await expect(page.locator(".debug-panel")).toHaveCount(0);
});

// #492: a walk asked again mid-step was routed from the tile being left, and ran one step long.
test("a walk asked again mid-step ends on the tile asked for", async ({ page }) => {
  await title(page);
  await menuItem(page, "Explore the world").click();
  await loaded(page);
  const skip = page.getByRole("button", { name: /^Skip/ });
  await expect(skip).toBeVisible();
  await page.waitForTimeout(450); // a scene ignores a skip in its first 400 ms (#155)
  await page.keyboard.press("Escape");
  await expect(skip).toBeHidden();
  await warpTo(page, "overworld", 25, 14, "s");
  // Both asks in one go, two frames apart: a step is 0.25 s and a frame moves at most 0.05 s of it
  // (world.js), so the first step is under way at any frame rate, and the hero still counts as on 25,14.
  const asked = await page.evaluate(async () => {
    const world = document.querySelector(".world-host") as any;
    // `[]` while the warp is still loading (`warpTo` can return then): ask until it is taken.
    const frame = () => new Promise((r) => requestAnimationFrame(r));
    let first: string[];
    while (!(first = world.sixfoldWalk(25, 19)).length) await frame();
    await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
    return { first, again: world.sixfoldWalk(25, 19) as string[], at: world.sixfoldStats().at.slice(0, 2) };
  });
  expect(asked.at).toEqual([25, 14]);
  expect(asked.first).toEqual(["s", "s", "s", "s", "s"]);
  expect(asked.again).toEqual(["s", "s", "s", "s"]);
  await expect.poll(() => at(page), { timeout: 60_000 }).toBe("overworld,25,19,s");
});

// #472: two sailors stood diagonally across the jetty, so the town's side of it never reached the Stormwatch gangway.
test("with the ferry pass, the hero walks the Gullhaven jetty to the gangway and sails @phone", async ({ page }) => {
  test.slow(); // a save to load and two maps to draw, at ~1 frame a second on CI's software GL
  const host = <T>(f: string, ...args: unknown[]) =>
    page.evaluate(([f, args]) => (document.querySelector(".world-host") as any)[f as string](...(args as unknown[])), [f, args] as const) as Promise<T>;
  await title(page);
  await page.evaluate((save) => localStorage.setItem("sixfold.save.1", save), readFileSync(join(__dirname, "../meta/tests/fixtures/saves/v1.14.0-world.txt"), "utf8").trimEnd());
  await page.reload();
  await skipSplash(page);
  await menuItem(page, "Continue").click();
  await loaded(page);
  await host("sixfoldClock", 12 * 60);
  // The foot of the town's pier, past both sailors from the gangway. From further off the walk alone outlasts the poll on CI.
  await warpTo(page, "gullhaven", 42, 22, "s");
  // Asked again only once the hero has stopped: a warp's fade swallows a walk.
  let last = "";
  await expect
    .poll(
      async () => {
        const now = await at(page), there = now.startsWith("gullhaven,31,25,");
        if (!there && now === last) await host("sixfoldWalk", 31, 25);
        last = now;
        return there;
      },
      { timeout: 180_000, intervals: [5000] },
    )
    .toBe(true);
  // The water below: the hero only turns, to the gangway's sign.
  await page.keyboard.down("ArrowDown"); // held for a frame or two: a tap between frames is missed
  await expect.poll(async () => (await host<{ kind: string } | null>("sixfoldFacing"))?.kind).toBe("sign");
  await page.keyboard.up("ArrowDown");
  await page.keyboard.press("e");
  const talk = page.locator(".talk-box");
  await expect(talk).toBeVisible();
  await expect(async () => {
    await page.keyboard.press("e");
    expect(await at(page)).toMatch(/^stormwatch,/);
  }).toPass({ timeout: 60_000 });
});

test.describe("talking", () => {
  // #479: the E that closes a talk's last line reached the world too, which started the talk again.
  test("E closes a talk on its last line, and only a second press starts it again @phone @webkit", async ({ page }) => {
    await title(page);
    await menuItem(page, "Explore the world").click();
    await loaded(page);
    const skip = page.getByRole("button", { name: /^Skip/ });
    await expect(skip).toBeVisible();
    await page.waitForTimeout(450); // a scene ignores a skip in its first 400 ms (#155)
    await page.keyboard.press("Escape");
    await expect(skip).toBeHidden();
    await page.locator(".world-host").evaluate((el) => (el as unknown as { sixfoldClock: (m: number) => void }).sixfoldClock(23 * 60));
    await warpTo(page, "rootholm", 10, 31, "w"); // beside Agnes, at night
    const prompt = page.getByRole("button", { name: /^Talk to Agnes/ });
    await expect(prompt).toBeVisible();

    const talk = page.locator(".talk-box");
    await page.keyboard.press("e");
    await expect(talk).toBeVisible();
    // One press per line (or per line's typing), looking between them: on the last one the box goes.
    await expect
      .poll(async () => {
        if (await talk.isVisible()) await page.keyboard.press("e");
        await frames(page);
        return talk.isVisible();
      }, { intervals: [500], timeout: 30_000 })
      .toBe(false);
    await page.waitForTimeout(500); // a reopened talk would be up by now
    await expect(talk).toBeHidden();

    await expect(prompt).toBeVisible();
    await page.keyboard.press("e");
    await expect(talk).toBeVisible();
  });
});

// #478: every gate mark the chart draws has a line in the legend, saying which item opens it and whether it is held.
test("#478: the world map's legend keys each gate mark, open or closed, in both languages @phone @webkit", async ({ page }) => {
  test.slow();
  const atlas = JSON.parse(readFileSync(join(__dirname, "../web/world/atlas.json"), "utf8"));
  // the tallest legend: every land charted and every shortcut opened
  const all = [
    ...atlas.maps.map((m: { id: string }) => `f:seen_${m.id}`),
    ...atlas.marks.filter((k: { id?: string }) => k.id).map((k: { id: string }) => `f:sc_${k.id}`),
  ].join(",");
  const save = readFileSync(join(__dirname, "../meta/tests/fixtures/saves/v1.14.0-world.txt"), "utf8").trimEnd();
  const open = {
    en: ["Boat: open, you have the Ferry Pass", "Boot: open, you have the Wading Boots", "Lantern: open, you have the Kiln Lantern", "Glove: open, you have the Grip Gloves"],
    fr: ["Bateau\u00a0: ouvert (Laissez-passer du bac en poche)", "Botte\u00a0: ouverte (Bottes de gué en poche)", "Lanterne\u00a0: ouverte (Lanterne de four en poche)", "Gant\u00a0: ouvert (Gants d'escalade en poche)"],
  };
  const shut = {
    en: ["Boat: closed, needs the Ferry Pass", "Boot: closed, needs the Wading Boots", "Lantern: closed, needs the Kiln Lantern", "Glove: closed, needs the Grip Gloves"],
    fr: ["Bateau\u00a0: fermé (il faut\u00a0: Laissez-passer du bac)", "Botte\u00a0: fermée (il faut\u00a0: Bottes de gué)", "Lanterne\u00a0: fermée (il faut\u00a0: Lanterne de four)", "Gant\u00a0: fermé (il faut\u00a0: Gants d'escalade)"],
  };
  await title(page);
  for (const [held, lang, resume, sheet, flags, lines, sizes] of [
    [true, "en", "Continue", "World map", all, open.en, [[390, 844], [960, 600], [1280, 800], [1440, 900]]],
    [true, "fr", "Continuer", "Carte du monde", all, open.fr, [[390, 844], [960, 600], [1280, 800], [1440, 900]]],
    [false, "en", "Continue", "World map", all, shut.en, [[390, 844]]],
    [false, "fr", "Continuer", "Carte du monde", all, shut.fr, [[1440, 900]]],
    // only the roads drawn are keyed: from Rootholm alone, the boot gate
    [false, "en", "Continue", "World map", "f:seen_rootholm", [shut.en[1]], [[1440, 900]]],
  ] as const) {
    await page.evaluate(([save, lang]) => (localStorage.setItem("sixfold.save.1", save), localStorage.setItem("sixfold.lang", lang)), [save, lang]);
    await page.reload(); // back to the title, so no running world saves over the edit
    await expect(page.getByRole("button", { name: new RegExp(`^${resume}`) })).toBeVisible({ timeout: 30_000 });
    // (the running shoes stay: without them the intro scene plays over the map)
    const items = held ? "" : '.replace(/i:(?!running)[a-z_]+,/g, "")';
    const charted = flags === all ? "" : '.replace(/,f:seen_[a-z_]+/g, "")';
    await editSave(page, `secs.progress = [(secs.progress?.[0] ?? "")${items}${charted} + ",${flags}"];`);
    for (const [width, height] of sizes) {
      await page.setViewportSize({ width, height });
      await page.goto("/");
      await titleSettled(page);
      await page.getByRole("button", { name: new RegExp(`^${resume}`) }).click();
      await expect(page.getByRole("button", { name: "Menu", exact: true })).toBeVisible();
      await expect(page.getByRole("status").filter({ hasText: /Loading the world|Chargement du monde/ })).toBeHidden({ timeout: 60_000 });
      await page.keyboard.press("m");
      const map = page.getByRole("dialog").filter({ hasText: sheet });
      const legend = map.locator(".atlas-legend");
      const at = `${lang} ${width} ${held}`;
      await expect(legend.locator("li[data-gate]"), at).toHaveText([...lines]);
      await expect(legend.locator("li[data-gate] svg"), at).toHaveCount(lines.length);
      await expect(legend.locator("li.shut"), at).toHaveCount(held ? 0 : lines.length);
      // AC3: every line whole on the screen as the map opens, with Travel under it on a tall enough window
      for (const line of await legend.locator("li").all()) await expect(line, at).toBeInViewport({ ratio: 1 });
      if (height >= 700 && flags === all) await expect(map.getByRole("button", { name: /^(Travel|Voyager)$/ }), at).toBeInViewport({ ratio: 1 });
      const [key, chart] = [(await legend.boundingBox())!, (await map.locator(".atlas-pan").boundingBox())!];
      if (width >= 1100) expect(key.x, at).toBeGreaterThanOrEqual(chart.x + chart.width - 1);
      else if (width > 720) expect(key.y + key.height, at).toBeLessThanOrEqual(chart.y + 1);
    }
  }
});

// #465: E opened a sign's note but never closed it, and a locked well stair was called a door.
test("E closes a sign's note without reopening it, and a locked way is not called a door @phone @webkit", async ({ page }) => {
  await title(page);
  await menuItem(page, "Explore the world").click();
  await loaded(page);
  const skip = page.getByRole("button", { name: /^Skip/ });
  await expect(skip).toBeVisible();
  await page.waitForTimeout(450); // a scene ignores a skip in its first 400 ms (#155)
  await page.keyboard.press("Escape");
  await expect(skip).toBeHidden();

  await warpTo(page, "lanternmere", 18, 4, "n"); // below a sign
  const prompt = page.getByRole("button", { name: /^Take a look/ });
  await expect(prompt).toBeVisible();
  const note = page.getByRole("dialog", { name: "It says" });
  await page.keyboard.down("e");
  await expect(note).toBeVisible();
  await page.keyboard.down("e"); // a second down is a key repeat: the note stays
  await frames(page);
  await expect(note).toBeVisible();
  await page.keyboard.up("e");

  await page.keyboard.press("e");
  await expect(note).toBeHidden();
  await page.waitForTimeout(500); // a reopened note would be up by now
  await expect(note).toBeHidden();
  await expect(prompt).toBeVisible();

  await warpTo(page, "moonwell", 19, 16, "n"); // the well stair, without the kiln lantern
  await expect(page.getByRole("button", { name: /^Try the way in/ })).toBeVisible();
  // A locked way's note closes on E like a sign's.
  const locked = page.getByRole("dialog", { name: "Locked" });
  await page.keyboard.press("e");
  await expect(locked).toBeVisible();
  await page.keyboard.press("e");
  await expect(locked).toBeHidden();
});
