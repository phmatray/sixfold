import { expect, test, editSave, loaded, menuItem, readSave, title, titleSettled } from "./helpers";

test("the finale: back from the first Warden win, the scene, the credits, and the champion in the hall @webkit", async ({ page }) => {
  page.on("dialog", (d) => d.accept());
  await title(page);
  await menuItem(page, "Learn to play").click();
  await page.getByRole("button", { name: "Skip the lesson" }).click();
  await expect(menuItem(page, "Continue")).toBeVisible();

  // Six seals and a Warden duel just won (what `campaign::record` leaves), in the Warden's room.
  const seals = ["bramble", "marlo", "cinza", "quill", "orla", "lumen", "warden"].map((r) => `f:beat_${r}`);
  await editSave(
    page,
    `secs.progress = [(secs.progress?.[0] ?? "") + ",${seals.join(",")},f:intro,won:warden"]; secs.world_at = ["warden,5,4,n"];`,
  );
  await page.reload();
  await titleSettled(page);
  await menuItem(page, "Continue").click();
  await loaded(page);

  // The scene plays instead of Sable's post-duel line; Escape skips it.
  await expect(page.getByRole("dialog", { name: "Sable" })).toContainText("Every seal stone");
  await page.keyboard.press("Escape");

  // The credits open on the seal stone, then the title; Next moves on.
  const credits = page.getByRole("main", { name: "Credits" });
  await expect(credits.getByText("Six faces, all lit.", { exact: true })).toBeVisible();
  // Saved in the hall already: a reload during the credits doesn't leave the champion in the Warden's room.
  expect((await readSave(page)).world_at?.[0]).toBe("shop,1,6,e");
  await credits.getByRole("button", { name: "Next" }).click();
  await expect(credits.getByRole("heading", { name: "Champion", exact: true })).toBeVisible();

  // Skip: the champion stands in the duel hall by the sealed door, saved, the finale done.
  await page.keyboard.press("Escape");
  await loaded(page);
  await expect.poll(async () => (await readSave(page)).world_at?.[0]).toBe("shop,1,6,e");
  const progress = (await readSave(page)).progress?.[0] ?? "";
  expect(progress).toContain("f:finale");
  expect(progress, "the scene settles the duel it spoke for").not.toContain("won:warden");
  await expect(page.locator("[data-hero]")).toHaveAttribute("data-hero", "1,6,e");

  // Once only: a reload comes back to the hall with no scene.
  await page.reload();
  await titleSettled(page);
  await menuItem(page, "Continue").click();
  await loaded(page);
  await expect(page.locator("[data-hero]")).toHaveAttribute("data-hero", "1,6,e");
  await expect(page.getByRole("button", { name: /^Skip/ })).toBeHidden();
});

test("the credits from the campaign: no scene, every plate by hand, and back to the campaign", async ({ page }) => {
  page.on("dialog", (d) => d.accept());
  await title(page);
  await menuItem(page, "Learn to play").click();
  await page.getByRole("button", { name: "Skip the lesson" }).click();
  await expect(menuItem(page, "Continue")).toBeVisible();
  // A champion (the button is theirs) who has seen the finale, out on the meadow.
  const beaten = ["bramble", "marlo", "cinza", "quill", "orla", "lumen", "warden"].map((r) => `f:beat_${r}`);
  await editSave(page, `secs.progress = [(secs.progress?.[0] ?? "") + ",${beaten.join(",")},f:intro,f:finale"]; secs.world_at = ["overworld,25,13,s"];`);
  await page.reload();
  const before = (await readSave(page)).world_at?.[0];
  await menuItem(page, "Campaign").click();
  await page.getByRole("button", { name: "Watch the credits" }).click();

  // No scene, but the seal stone and the title open them again (a reload during the finale's
  // credits loses neither), then the wordmark. With reduced motion they wait for Next.
  const credits = page.getByRole("main", { name: "Credits" });
  await expect(credits.getByText("Six faces, all lit.", { exact: true })).toBeVisible();
  const next = credits.getByRole("button", { name: "Next" });
  await next.click();
  await expect(credits.getByRole("heading", { name: "Champion", exact: true })).toBeVisible();
  await next.click();
  await expect(credits.getByRole("heading", { name: "Sixfold", level: 1 })).toBeVisible();
  while (await next.isVisible()) await next.click();

  // The last plate: Continue has the focus (Next is gone), and leads back to the campaign.
  await expect(credits.getByText("Thank you for playing.", { exact: true })).toBeVisible();
  await expect(credits.getByRole("button", { name: "Continue" })).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("heading", { name: "Campaign", level: 1 })).toBeVisible();
  expect((await readSave(page)).world_at?.[0]).toEqual(before);
});

test("a champion starts Gauntlet II, the six rivals with their Deep Seals decks", async ({ page }) => {
  page.on("dialog", (d) => d.accept());
  await title(page);
  await menuItem(page, "Learn to play").click();
  await page.getByRole("button", { name: "Skip the lesson" }).click();
  await expect(menuItem(page, "Continue")).toBeVisible();
  const beaten = ["bramble", "marlo", "cinza", "quill", "orla", "lumen", "warden"].map((r) => `f:beat_${r}`);
  await editSave(page, `secs.progress = [(secs.progress?.[0] ?? "") + ",${beaten.join(",")},f:intro,f:finale"];`);
  await page.reload();
  await menuItem(page, "Campaign").click();

  // Both ladders are listed, and the keeper's card names the Deep Seals list their rematch takes.
  const gauntlet = page.getByRole("region", { name: "The Gauntlet" });
  await expect(gauntlet).toContainText("Bramble: Old Roots, 5 prizes");
  await expect(page.getByRole("main")).toContainText("Old Roots, 2 prizes");
  if (process.env.SHOT) await gauntlet.screenshot({ path: process.env.SHOT });
  await page.getByRole("button", { name: "Start Gauntlet II" }).click();
  await expect.poll(async () => (await readSave(page)).progress?.[0] ?? "").toContain("g:6_");
});

// #313: the post-game Sleeper is offered at their seal stone. `t:` is the game minute (23:00).
test("a champion at night is offered the Sleeper duel at a seal stone @phone", async ({ page }) => {
  page.on("dialog", (d) => d.accept());
  await title(page);
  await menuItem(page, "Learn to play").click();
  await page.getByRole("button", { name: "Skip the lesson" }).click();
  await expect(menuItem(page, "Continue")).toBeVisible();
  await editSave(
    page,
    `secs.progress = [(secs.progress?.[0] ?? "") + ",f:keepers,f:intro,f:reveal_kilnmouth,f:beat_warden,t:1380"]; secs.world_at = ["kilnmouth,19,13,n"];`,
  );
  await page.reload();
  await titleSettled(page);
  await menuItem(page, "Continue").click();
  await loaded(page);
  await expect(page.locator("[data-hero]")).toHaveAttribute("data-hero", /^19,13/);

  await page.keyboard.press("e");
  const talk = page.locator(".talk-box");
  await expect(talk).toBeVisible({ timeout: 60_000 });
  while (await talk.isVisible()) {
    await page.keyboard.press("Enter");
    await page.waitForTimeout(400);
  }
  const offer = page.getByRole("dialog", { name: "Challenge Tephra?" });
  await expect(offer.getByRole("button", { name: /^Challenge/ })).toBeVisible();
});
