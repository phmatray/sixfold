import { expect, test, editSave, loaded, menuItem, title } from "./helpers";

// #612: a Sleeper's challenge sheet has its own painted face, and a lost duel points back to its seal stone.
test("the Ember Sleeper has a portrait, and beating you sends you back to its stone by night", async ({ page }) => {
  page.on("dialog", (d) => d.accept());
  await title(page);
  await menuItem(page, "Learn to play").click();
  await page.getByRole("button", { name: "Skip the lesson" }).click();
  await expect(menuItem(page, "Continue")).toBeVisible();
  // The champion, at night (`t:` is the game minute), at the Kilnmouth's seal stone.
  await editSave(
    page,
    `secs.progress = [(secs.progress?.[0] ?? "") + ",f:keepers,f:intro,f:reveal_kilnmouth,f:beat_warden,t:1380"]; secs.world_at = ["kilnmouth,19,13,n"];`,
  );
  await page.reload();
  await menuItem(page, "Continue").click();
  await loaded(page);
  await expect(page.locator("[data-hero]")).toHaveAttribute("data-hero", /^19,13/, { timeout: 15_000 });

  await page.keyboard.press("e");
  const talk = page.locator(".talk-box");
  await expect(talk).toBeVisible({ timeout: 60_000 });
  while (await talk.isVisible()) {
    await page.keyboard.press("Enter");
    await page.waitForTimeout(400);
  }
  const offer = page.getByRole("dialog", { name: "Challenge Tephra?" });
  const face = offer.locator("img.ch-face");
  await expect(face).toHaveAttribute("src", "world/assets/portraits/sleeper_ember.webp");
  await expect.poll(() => face.evaluate((img: HTMLImageElement) => img.naturalWidth)).toBeGreaterThan(0);

  // A Basic to the Active spot, nothing on the Bench, then only ever end the turn: the Sleeper wins.
  // The presses that ended the stone's lines must not also accept the duel (500 ms, by the clock).
  await page.waitForTimeout(1000);
  await offer.getByRole("button", { name: /^Challenge/ }).click();
  const hand = page.getByRole("list", { name: /^Your hand/ });
  await hand.getByRole("button", { name: /, playable$/ }).first().click({ timeout: 60_000 });
  await page.getByRole("button", { name: /^Empty Active spot/ }).click();
  await page.getByRole("button", { name: /^Done/ }).click();

  const result = page.getByRole("dialog", { name: /^You (win|lose)$/ });
  const end = page.getByRole("button", { name: /^(End turn|End anyway)/ });
  for (let i = 0; i < 60 && !(await result.isVisible()); i++) {
    await expect(result.or(end.and(page.locator("[aria-disabled=false]"))).first()).toBeVisible({ timeout: 60_000 });
    if (await result.isVisible()) break;
    await end.click();
  }
  await expect(result).toContainText("Come back by night to the seal stone of the Emberlands.");
  await expect(result).not.toContainText("Talk to Tephra");
});
