import { expect, test, editSave, loaded, menuItem, readSave, title, titleSettled, type Page } from "./helpers";

/**
 * The whole run in one journey (#369): each stage's content belongs to its own spec, this one proves
 * the stages still join. Save edits stand in for the hours of play between them.
 *
 * The journey is several serial tests, each inside the config's timeout on software GL: a stage starts
 * from the save the one before it left (and asserts what it left), never from a fixture of its own.
 */

const hero = (page: Page) => page.locator("[data-hero]");
const progress = async (page: Page) => (await readSave(page)).progress?.[0] ?? "";

/** Wait for the scene to be playing, skip it with Escape, and wait for it to be over. */
async function skipScene(page: Page) {
  const skip = page.getByRole("button", { name: /^Skip/ });
  await expect(skip).toBeVisible({ timeout: 60_000 });
  await page.waitForTimeout(450); // a scene ignores a skip in its first 400 ms (#155)
  await page.keyboard.press("Escape");
  await expect(skip).toBeHidden();
}

/**
 * Add `flags` to the save and put the hero at `at`, then Continue into the world. Call it outside the
 * world (the title or one of its screens write nothing), or the world would save over the edit.
 */
async function jumpTo(page: Page, flags: string[], at: string) {
  await editSave(page, `secs.progress = [(secs.progress?.[0] ?? "") + ",${flags.join(",")}"]; secs.world_at = ["${at}"];`);
  await page.reload();
  await titleSettled(page);
  await menuItem(page, "Continue").click();
  await loaded(page);
}

test.describe.serial("the full run: a new game to the post-game hall @phone @webkit", () => {
  /** The browser's storage as the last stage left it: the next one's starting point. */
  let left: Record<string, string> | undefined;
  const leave = async (page: Page) => (left = await page.evaluate(() => ({ ...localStorage })));

  /** A new page on the title, holding what the last stage left. */
  async function takeUp(page: Page) {
    expect(left, "the stage before left its save").toBeDefined();
    await title(page);
    await page.evaluate((left) => {
      for (const [k, v] of Object.entries(left)) localStorage.setItem(k, v);
    }, left!);
  }

  test.beforeEach(async ({ page }) => {
    page.on("dialog", (d) => d.accept());
    // Options' "Off" (graphics.spec.ts owns the looks): the journey builds a world per stage, and on
    // software GL the extra passes and the title's backdrop would slow every one.
    await page.addInitScript(() => localStorage.setItem("sixfold.graphics", "off"));
  });

  test("a new player plays the guided duel to a win, and Continue opens the world", async ({ page }) => {
    await page.goto("/");
    const press = page.getByRole("button", { name: /^(Press|Tap) to start$/ });
    await expect(press).toBeFocused();
    await press.click();
    await titleSettled(page);
    await menuItem(page, "Learn to play").click();

    // The loop of new-game.spec.ts: "Show me" focuses the step's control, Enter plays it.
    const won = page.getByRole("dialog", { name: "You win" });
    const showMe = page.getByRole("button", { name: "Show me" });
    const lesson = page.getByRole("region", { name: "Lesson" }).getByRole("status");
    const held = page.getByRole("list", { name: /^Your hand/ }).getByRole("button", { pressed: true });
    const state = async () => `${await lesson.textContent()}|${await held.count()}`;
    await expect(lesson).toContainText("Step 1 of 9");
    for (let i = 0; i < 40; i++) {
      await expect(showMe.or(won).first()).toBeVisible({ timeout: 30_000 });
      if (await won.isVisible()) break;
      const before = await state();
      await showMe.click();
      await page.keyboard.press("Enter");
      await expect(async () => {
        expect((await won.isVisible()) || (await state()) !== before).toBe(true);
      }).toPass({ timeout: 30_000 });
    }
    await expect(won).toBeVisible();
    await won.getByRole("button", { name: "Open my packs" }).click();
    await expect(page.getByRole("heading", { level: 1, name: "Open packs" })).toBeVisible();
    await page.getByRole("button", { name: "Back" }).click({ noWaitAfter: true });

    await expect(menuItem(page, "Continue")).toBeVisible({ timeout: 30_000 });
    await titleSettled(page);
    await menuItem(page, "Continue").click();
    await loaded(page);
    await skipScene(page);
    await expect.poll(() => progress(page)).toContain("f:intro");
    await leave(page);
  });

  test("the campaign lists six rivals, and a duel with Bramble starts from dialogue and ends", async ({ page }) => {
    await takeUp(page);
    expect(await progress(page)).toContain("f:intro");
    await page.reload();
    await titleSettled(page);
    await menuItem(page, "Campaign").click();
    await expect(page.locator(".rival:not(.champion) .rival-name")).toHaveText(["Bramble", "Marlo", "Cinza", "Quill", "Orla", "Lumen"]);

    // Below Bramble, facing him, with the three Deepgrove duelists that make him sit down already beaten.
    const earned = ["reveal_elder_ring", ...["fenna", "heath", "rue"].map((d) => `beat_t_${d}`)];
    await jumpTo(page, earned.map((f) => `f:${f}`), "elder_ring,19,17,n");
    await expect(page.getByRole("button", { name: /^Talk to Bramble/ })).toBeVisible();
    await page.keyboard.press("e");
    const offer = page.getByRole("dialog", { name: "Challenge Bramble?" });
    const talk = page.locator(".talk-box");
    await expect(talk.or(offer).first()).toBeVisible();
    for (let line = 0; line < 12 && !(await offer.isVisible()); line++) {
      await page.keyboard.press("Enter");
      await page.waitForTimeout(400); // as world.spec.ts: one press per line
    }
    await page.waitForTimeout(600); // the offer ignores a press in its first 500 ms (campaign.rs confirm_ready)
    await offer.getByRole("button", { name: /^Challenge/ }).click();

    // As duel-packs.spec.ts: one Basic in the Active spot, then only end the turn. Either result counts.
    await expect(page.getByRole("heading", { level: 1, name: /^Duel against/ })).toBeAttached();
    await page.getByRole("list", { name: /^Your hand/ }).getByRole("button", { name: /, playable$/ }).first().click();
    await page.getByRole("button", { name: /^Empty Active spot/ }).click();
    await page.getByRole("button", { name: /^Done/ }).click();
    // A seal duel names its own result; either one has the way back.
    const result = page.getByRole("dialog").filter({ has: page.getByRole("button", { name: "Back to the world" }) });
    const end = page.getByRole("button", { name: /^(End turn|End anyway)/ });
    for (let turn = 0; turn < 40 && !(await result.isVisible()); turn++) {
      await expect(result.or(end.and(page.locator("[aria-disabled=false]"))).first()).toBeVisible({ timeout: 60_000 });
      if (await result.isVisible()) break;
      await end.click();
    }
    await expect(result, "the duel with Bramble ends within 40 turns").toBeVisible();
    await expect.poll(() => progress(page), "the result is saved").toMatch(/(won|lost):bramble/);
    await result.getByRole("button", { name: "Back to the world" }).click();
    await loaded(page);
    await leave(page);
  });

  test("Rook's scene plays at three seals", async ({ page }) => {
    await takeUp(page);
    expect(await progress(page)).toMatch(/(won|lost):bramble/);
    // The flags of reactions.spec.ts, on the road where the third seal brings Rook out.
    const flags = ["intro", "rook_1", "reveal_stormwatch", ...["bramble", "marlo", "cinza"].flatMap((r) => [`beat_${r}`, `sealed_${r}`])];
    await jumpTo(page, flags.map((f) => `f:${f}`), "stormwatch,46,17,e");
    const rook = page.getByRole("dialog", { name: "Rook" });
    await page.keyboard.down("ArrowRight");
    await expect(page.getByRole("button", { name: /^Skip/ })).toBeVisible({ timeout: 60_000 });
    await page.keyboard.up("ArrowRight");
    await expect(rook).toContainText("Three seals already?", { timeout: 30_000 });
    await skipScene(page);
    await expect.poll(() => progress(page)).toContain("f:rook_2");
    await leave(page);
  });

  test("back from the Warden win: the finale, the credits and the champion in the hall", async ({ page }) => {
    await takeUp(page);
    expect(await progress(page)).toContain("f:rook_2");
    // The save of finale.spec.ts: six seals and a Warden duel just won, in the Warden's room.
    const seals = ["bramble", "marlo", "cinza", "quill", "orla", "lumen", "warden"].map((r) => `f:beat_${r}`);
    await jumpTo(page, [...seals, "won:warden"], "warden,5,4,n");
    await expect(page.getByRole("dialog", { name: "Sable" })).toContainText("Every seal stone");
    await page.waitForTimeout(450); // as skipScene; not it: the credits that follow have a Skip of their own
    await page.keyboard.press("Escape");

    const credits = page.getByRole("main", { name: "Credits" });
    await expect(credits.getByText("Six faces, all lit.", { exact: true })).toBeVisible();
    await credits.getByRole("button", { name: "Next" }).click();
    await expect(credits.getByRole("heading", { name: "Champion", exact: true })).toBeVisible();
    await page.keyboard.press("Escape");

    // The post-game: the champion in the hall, and the menu still offers to play.
    await loaded(page);
    await expect.poll(async () => (await readSave(page)).world_at?.[0]).toBe("shop,1,6,e");
    await expect(hero(page)).toHaveAttribute("data-hero", "1,6,e");
    const done = await progress(page);
    expect(done).toContain("f:finale");
    expect(done, "the scene settles the duel it spoke for").not.toContain("won:warden");
    await page.reload();
    await expect(menuItem(page, "Play a duel")).toBeVisible({ timeout: 30_000 });
    await expect(menuItem(page, "Campaign")).toBeVisible();
  });
});

test.describe("offline from a fresh install", () => {
  // Card art is cached the first time a card shows it (sw.js), so a fresh install has none offline and
  // the card draws its own instead (cards.rs): those misses, and the probe's below, are not failures.
  test.use({ serviceWorkers: "allow", expectedMisses: /\/cards\/[^/]+\.webp\?|\/not-cached\.txt$/ });

  test("the game installs, then plays into the world with the network off @webkit", async ({ page, browserName }) => {
    test.skip(browserName !== "chromium", "Playwright's WebKit has no offline service worker");
    page.on("dialog", (d) => d.accept()); // "Skip the lesson?"
    await title(page);
    await page.evaluate(() => navigator.serviceWorker.ready);
    // Every file of the app shell (PRECACHE in the built sw.js) is in this build's shell cache...
    await expect
      .poll(
        () =>
          page.evaluate(async () => {
            const sw = await (await fetch("sw.js")).text();
            const files: string[] = JSON.parse(/^const PRECACHE = (\[.*\]);$/m.exec(sw)![1]);
            const key = (await caches.keys()).find((k) => k.startsWith("sixfold-shell-"));
            if (!key || !files.length) return "no cache yet";
            const cache = await caches.open(key);
            const missing = [];
            for (const f of files) if (!(await cache.match(new URL(f, location.href).href))) missing.push(f);
            return missing.join(" ");
          }),
        { timeout: 60_000 },
      )
      .toBe("");
    // ...and the world's files, which the worker downloads after the first launch, are all there
    // too: the report Settings reads ("The whole world is downloaded").
    await page.waitForFunction(
      () => {
        const fill = (window as unknown as { sixfoldOffline?: { done: number; total: number } }).sixfoldOffline;
        return !!fill && fill.total > 0 && fill.done === fill.total;
      },
      null,
      { timeout: 90_000 },
    );

    await page.context().setOffline(true);
    await page.reload();
    await expect(page.getByRole("navigation", { name: "Main menu" })).toBeVisible({ timeout: 30_000 });
    await titleSettled(page);
    // The worker is offline too: what no cache holds cannot be had.
    expect(await page.evaluate(() => fetch("not-cached.txt").then((r) => `${r.status}`, () => "offline"))).toBe("offline");

    await menuItem(page, "Learn to play").click();
    await page.getByRole("button", { name: "Skip the lesson" }).click();
    await menuItem(page, "Continue").click();
    await loaded(page);
    await skipScene(page); // the intro
    await expect(hero(page)).toHaveAttribute("data-hero", /\d/); // the world drew, not only its menu
  });
});
