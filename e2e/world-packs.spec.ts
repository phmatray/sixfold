import AxeBuilder from "@axe-core/playwright";
import { expect, test, editSave, loaded, menuItem, readSave, title, warpTo, type Page } from "./helpers";

/** Talk to Wynne across her counter, through her lines. */
async function talkToWynne(page: Page) {
  await expect(page.getByRole("button", { name: /^Talk to Wynne/ })).toBeVisible({ timeout: 30_000 });
  await page.keyboard.press("e");
  const talk = page.locator(".talk-box");
  await expect(talk).toBeVisible({ timeout: 60_000 });
  // Her face, portrait file or bust baked late: it reaches the box either way.
  await expect(talk.locator("img.talk-face")).toBeVisible({ timeout: 30_000 });
  while (await talk.isVisible()) {
    await page.keyboard.press("Enter");
    await page.waitForTimeout(400);
  }
}

/** #599: the line a counter reads out after a purchase meets AA on its sheet. */
async function expectReadable(page: Page, bar = ".shop-said") {
  // The sheet rises in from opacity 0, and at CI's ~1 frame a second that first keyframe can still
  // be what axe reads: it then files the line as not on screen and measures nothing (#628).
  await page.locator(bar).evaluate((el) =>
    Promise.all(document.getAnimations().filter((a) => (a.effect as KeyframeEffect).target?.contains(el)).map((a) => a.finished)),
  );
  const { violations, passes } = await new AxeBuilder({ page }).include(bar).withRules(["color-contrast"]).analyze();
  expect(violations.flatMap((v) => v.nodes.map((n) => n.failureSummary))).toEqual([]);
  // Measured, not merely not failed: axe files a background it cannot resolve under `incomplete`.
  expect(passes.flatMap((p) => p.nodes.map((n) => n.html)).join(), "the status line was measured").toContain('role="status"');
}

// #194: a pack gained in the world opens from the menu's Packs tab, over the paused world, and
// closing the menu leaves the hero on the tile they stood on (no trip to the title, no map reload).
test("packs open from the world: Wynne's gift and her counter offer Open it now, and the hero stays put", async ({ page }) => {
  test.slow(); // a warp and a map load at ~1 frame a second on CI's software GL
  page.on("dialog", (d) => d.accept());
  await title(page);
  await menuItem(page, "Learn to play").click();
  await page.getByRole("button", { name: "Skip the lesson" }).click();
  await expect(menuItem(page, "Continue")).toBeVisible();
  // A first seal (Wynne gives a Wild Pack for it), the shoes she gives first, and Facets for her counter.
  await editSave(
    page,
    `secs.progress = [(secs.progress?.[0] ?? "").replace(/c:\\d+/, "c:500") + ",f:intro,i:running_shoes,f:beat_bramble"]; secs.world_at = ["shop,7,3,n"];`,
  );
  await page.reload();
  await menuItem(page, "Continue").click();
  await loaded(page);
  const hero = page.locator("[data-hero]");
  await expect(hero).toHaveAttribute("data-hero", /^7,3,/, { timeout: 15_000 });
  const tile = await hero.getAttribute("data-hero");

  // The gift: its line no longer sends the player to the title screen.
  await talkToWynne(page);
  const gift = page.getByRole("dialog", { name: "A gift" });
  await expect(gift).toContainText("You got 1 Wild Pack.");
  await expect(gift).not.toContainText("title screen");
  await gift.getByRole("button", { name: "Open it now" }).click();

  // The menu, on its Packs tab: the count in its name (three starting packs and the gift).
  const menu = page.getByRole("dialog", { name: "Menu" });
  await expect(menu.getByRole("tab", { name: "Packs (4 to open)" })).toHaveAttribute("aria-selected", "true");
  await expect(menu.getByRole("tab", { name: "Packs (4 to open)" })).toBeFocused();
  const { violations } = await new AxeBuilder({ page })
    .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"])
    .exclude("canvas")
    .analyze();
  const bad = violations.filter((v) => v.impact === "serious" || v.impact === "critical").map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(" ")).join(", ")}`);
  expect(bad, bad.join("\n")).toEqual([]);

  const before = (await readSave(page)).wallet;
  await menu.getByRole("button", { name: /^Open one Wild Pack, 2 left$/ }).click();
  await menu.getByRole("button", { name: "Tear it open" }).click();
  // With reduced motion the cards turn over at once; the pack is spent.
  const collection = menu.getByRole("button", { name: "See the collection" });
  await expect(collection).toBeVisible();
  await expect(menu.getByRole("tab", { name: "Packs (3 to open)" })).toBeVisible();
  expect((await readSave(page)).wallet).not.toEqual(before);
  // The reveal's way out is the menu's own Collection tab, not the title's screen.
  await collection.click();
  await expect(menu.getByRole("tab", { name: "Collection" })).toHaveAttribute("aria-selected", "true");
  await menu.getByRole("button", { name: "Close", exact: true }).click();
  await expect(menu).toBeHidden();
  await expect(hero).toHaveAttribute("data-hero", tile!);

  // Her counter: a pack bought there opens from there.
  await talkToWynne(page);
  const counter = page.getByRole("dialog", { name: "Wynne's pack counter" });
  await expect(counter).toBeVisible();
  await expect(counter).not.toContainText("title screen");
  await counter.getByRole("button", { name: "Buy one Wild Pack for 200 Facets" }).click();
  await expect(counter.getByRole("status")).toContainText("You bought 1 Wild Pack.");
  await expectReadable(page);
  await counter.getByRole("button", { name: "Open it now" }).click();
  await expect(menu.getByRole("tab", { name: "Packs (4 to open)" })).toHaveAttribute("aria-selected", "true");
  await page.keyboard.press("Escape");
  await expect(menu).toBeHidden();
  await expect(hero).toHaveAttribute("data-hero", tile!);
});

// #310: after the champion's title, Anvilstead's inn sells the Deep Seals pack.
test("the champion buys a Deep Seals pack at Anvilstead's inn", async ({ page }) => {
  test.slow();
  page.on("dialog", (d) => d.accept());
  await title(page);
  await menuItem(page, "Learn to play").click();
  await page.getByRole("button", { name: "Skip the lesson" }).click();
  await expect(menuItem(page, "Continue")).toBeVisible();
  await editSave(
    page,
    `secs.progress = [(secs.progress?.[0] ?? "").replace(/c:\\d+/, "c:500") + ",f:intro,i:running_shoes,f:beat_warden"]; secs.world_at = ["inn_stone,5,7,n"];`,
  );
  await page.reload();
  await menuItem(page, "Continue").click();
  await loaded(page);
  await warpTo(page, "inn_stone", 5, 5, "n");
  const counter = page.locator(".inn-counter");
  await expect(async () => {
    await page.keyboard.press("Enter");
    await expect(counter).toBeVisible({ timeout: 700 });
  }).toPass({ timeout: 60_000 });
  await counter.getByRole("button", { name: "Buy one Deep Seals Pack for 150 Facets" }).click();
  await expect(counter.getByRole("status")).toContainText("You bought 1 Deep Seals Pack.");
  await expectReadable(page);

  // Gus's Press keeps its line inside its own bar, with the picked card's words.
  await editSave(page, `secs.world_at = ["press,5,5,n"];`);
  await page.reload();
  await menuItem(page, "Continue").click();
  await loaded(page);
  const bar = page.locator(".press-bar");
  await expect(async () => {
    await page.keyboard.press("Enter");
    await expect(bar).toBeVisible({ timeout: 700 });
  }).toPass({ timeout: 60_000 });
  await page.locator(".press-card:visible").first().click();
  await bar.getByRole("button", { name: /^Craft one / }).click();
  await expect(bar.getByRole("status")).not.toBeEmpty();
  await expectReadable(page, ".press-bar");
});
