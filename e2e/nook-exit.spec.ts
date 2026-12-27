import { expect, test, loaded, menuItem, readSave, title, type Page } from "./helpers";

/** Where the save says the hero stands: `map,x,z,facing`. */
const at = async (page: Page) => (await readSave(page)).world_at?.[0] ?? "";
// Warped, not walked: CI draws about a frame a second.
const warp = (page: Page, map: string, x: number, z: number, f: string) =>
  page.evaluate(([map, x, z, f]) => (document.querySelector(".world-host") as any).sixfoldWarp(map, x, z, f), [map, x, z, f] as const);

test("leaving the Smugglers' Nook (#452) lands the hero by the cave mouth, not at Bellflats' spawn", async ({ page }) => {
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

  // Inside the Nook, then out: the Nook's way back lands on the open tile beside Bellflats' cave mouth (warp 4,12).
  await warp(page, "smugglers_nook", 4, 6, "n");
  await expect.poll(() => at(page)).toBe("smugglers_nook,4,6,n");
  await warp(page, "bellflats", 5, 12, "e");
  await expect.poll(() => at(page)).toBe("bellflats,5,12,e");
});
