import { expect, test, editSave, loaded, menuItem, title } from "./helpers";

// #612: a Sleeper's challenge sheet has its own painted face, not the lettered placeholder.
test("the Ember Sleeper's challenge sheet shows its portrait", async ({ page }) => {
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
  const face = page.getByRole("dialog", { name: "Challenge Tephra?" }).locator("img.ch-face");
  await expect(face).toHaveAttribute("src", "world/assets/portraits/sleeper_ember.webp");
  await expect.poll(() => face.evaluate((img: HTMLImageElement) => img.naturalWidth)).toBeGreaterThan(0);
});
