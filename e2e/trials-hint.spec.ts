import { expect, test, menuItem, readSave, title } from "./helpers";

// The field-puzzle prototype's rune stone (#352, docs/PUZZLES.md): silent on the first reset, its first hint on the
// second, and the trial left unsolved (the hint runs the hint's lines, not the solved ones with their flag).
test("a trial's rune stone speaks its first hint on the second reset", async ({ page }) => {
  page.on("dialog", (d) => d.accept());
  await title(page);
  await menuItem(page, "Learn to play").click();
  await page.getByRole("button", { name: "Skip the lesson" }).click();
  await menuItem(page, "Continue").click();
  await expect(page.getByRole("status").filter({ hasText: "Loading the world" })).toBeHidden({ timeout: 60_000 });
  const skip = page.getByRole("button", { name: /^Skip/ });
  await expect(skip).toBeVisible();
  await page.waitForTimeout(450); // a scene ignores a skip in its first 400 ms (#155)
  await page.keyboard.press("Escape");
  await expect(skip).toBeHidden();

  // At the depot's door, facing the front room's stone.
  await expect
    .poll(
      async () => {
        await page.locator(".world-host").evaluate((el) => (el as unknown as { sixfoldWarp: Function }).sixfoldWarp("trial_depot", 4, 11, "w"));
        return (await readSave(page)).world_at?.[0];
      },
      { timeout: 30_000, intervals: [1500] },
    )
    .toBe("trial_depot,4,11,w");
  await expect(page.getByRole("button", { name: /^Touch the rune stone/ })).toBeVisible();

  const talk = page.locator(".talk-box");
  await page.keyboard.press("e");
  await page.waitForTimeout(500);
  await expect(talk).toBeHidden();
  await page.keyboard.press("e");
  await expect(talk).toContainText("The two crates stand shoulder to shoulder");
  expect((await readSave(page)).flags ?? []).not.toContain("trial_depot1");
});
