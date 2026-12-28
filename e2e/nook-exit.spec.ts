import { expect, test, loaded, menuItem, readSave, title, warpTo } from "./helpers";

test("leaving the Smugglers' Nook (#452) lands the hero by the cave mouth, not at Bellflats' spawn @phone", async ({ page }) => {
  page.on("dialog", (d) => d.accept());
  await title(page);
  await menuItem(page, "Learn to play").click();
  await page.getByRole("button", { name: "Skip the lesson" }).click();
  await menuItem(page, "Continue").click();
  await loaded(page);
  const skip = page.getByRole("button", { name: /^Skip/ });
  await expect(skip).toBeVisible();
  await page.waitForTimeout(450); // a scene ignores a skip in its first 400 ms (#155)
  await page.keyboard.press("Escape");
  await expect(skip).toBeHidden();

  // Inside the Nook, one tile above its way back: walk down onto it, as a player does (a `dir` warp has no E).
  // The key stays down until the hero is out: a tap can fall between two of CI's slow frames.
  await warpTo(page, "smugglers_nook", 4, 4, "s");
  await page.keyboard.down("ArrowDown");
  // The open tile by Bellflats' cave mouth (warp 4,12). Written out, not read from the Nook's map: a warp
  // pointed back at Bellflats' spawn must fail here.
  await expect.poll(async () => (await readSave(page)).world_at?.[0], { timeout: 60_000 }).toBe("bellflats,5,12,e");
  await page.keyboard.up("ArrowDown");
});
