import { expect, test, editSave, loaded, menuItem, title, type Page } from "./helpers";

/** The mean brightness of a 12 x 12 patch of the page at (x, y). */
async function brightness(page: Page, x: number, y: number) {
  const png = (await page.screenshot({ clip: { x, y, width: 12, height: 12 } })).toString("base64");
  return page.evaluate(async (png) => {
    const bytes = Uint8Array.from(atob(png), (c) => c.charCodeAt(0));
    const img = await createImageBitmap(new Blob([bytes], { type: "image/png" }));
    const g = new OffscreenCanvas(12, 12).getContext("2d")!;
    g.drawImage(img, 0, 0);
    const d = g.getImageData(0, 0, 12, 12).data;
    let sum = 0;
    for (let i = 0; i < d.length; i += 4) sum += 0.2126 * d[i] + 0.7152 * d[i + 1] + 0.0722 * d[i + 2];
    return sum / 144;
  }, png);
}

// #337: a tester read the meadow's sand as lit at night. Sand and grass share one ground material and one grade.
test("sand darkens at night as much as the grass beside it", async ({ page }) => {
  page.on("dialog", (d) => d.accept());
  await title(page);
  await menuItem(page, "Learn to play").click();
  await page.getByRole("button", { name: "Skip the lesson" }).click();
  await expect(menuItem(page, "Continue")).toBeVisible();
  await editSave(page, `secs.progress = [(secs.progress?.[0] ?? "") + ",f:intro"]; secs.world_at = ["overworld,47,19,s"];`);
  await page.reload();
  await menuItem(page, "Continue").click();
  await loaded(page);
  const at = async (minute: number) => {
    await page.evaluate((m) => (document.querySelector(".world-host") as any).sixfoldClock(m), minute);
    await page.waitForTimeout(3000);
    // A sand patch right of the signpost, and open grass left of the path.
    return { sand: await brightness(page, 810, 385), grass: await brightness(page, 150, 600) };
  };
  const noon = await at(12 * 60), night = await at(22 * 60);
  const sand = night.sand / noon.sand, grass = night.grass / noon.grass;
  expect(sand, `sand ${sand.toFixed(2)}, grass ${grass.toFixed(2)}`).toBeLessThan(0.75);
  expect(sand).toBeLessThan(grass + 0.15);
});
