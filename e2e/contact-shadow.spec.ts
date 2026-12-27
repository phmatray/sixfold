import { expect, test, frames, loaded, menuItem, title, warpTo, type Page } from "./helpers";

// #340: the hero casts no sun shadow (world.js keeps it out of the shadow pass), so the soft contact shadow under its
// feet (actors.js) is its only one. It was the scenery's, 0.8 of a tile, its dark middle hidden under the body: the
// hero looked shadowless and its cream soles floated on the ground. This reads the drawn frame: the same patch of
// floor just south of the feet (toward the camera, past the toes) is darker with the hero standing on the tile than
// with the hero two tiles away.
const host = (page: Page, call: string, ...a: unknown[]) => page.evaluate(([c, a]) => (document.querySelector(".world-host") as any)[c as string](...(a as unknown[])), [call, a] as const);

/** The mean luminance (0-255) of a 9 × 9 px patch of the drawn page, centred on (x, y) in CSS px (or of `clip`; `top`:
 *  its 90th percentile instead of its mean). Only the patch is captured: a whole-page screenshot can take over 15 s
 *  on CI's software GL. */
async function patch(page: Page, [x, y]: number[], clip = { x: Math.round(x) - 4, y: Math.round(y) - 4, width: 9, height: 9 }, top = false) {
  await frames(page);
  const png = (await page.screenshot({ scale: "css", clip, timeout: 60_000 })).toString("base64");
  return page.evaluate(async ([png, top]) => {
    const img = new Image();
    img.src = `data:image/png;base64,${png}`;
    await img.decode();
    const c = document.createElement("canvas");
    c.width = img.width;
    c.height = img.height;
    const g = c.getContext("2d")!;
    g.drawImage(img, 0, 0);
    const d = g.getImageData(0, 0, img.width, img.height).data;
    const lum: number[] = [];
    for (let i = 0; i < d.length; i += 4) lum.push(0.2126 * d[i] + 0.7152 * d[i + 1] + 0.0722 * d[i + 2]);
    return top ? lum.sort((a, b) => a - b)[Math.floor(lum.length * 0.9)] : lum.reduce((a, b) => a + b) / lum.length;
  }, [png, top] as const);
}

/** The band across the fronts of the hero's soles, in CSS px. */
async function soles(page: Page) {
  const [[x0, y0], [x1, y1]] = (await Promise.all([[-0.16, 0.06], [0.16, 0.18]].map(([dx, dz]) => host(page, "sixfoldFeet", dx, dz)))) as number[][];
  return { x: Math.round(x0), y: Math.round(y0), width: Math.max(1, Math.round(x1 - x0)), height: Math.max(1, Math.round(y1 - y0)) };
}

test("@webkit @phone the hero stands on a dark contact shadow, not on bare ground (#340)", async ({ page }) => {
  await title(page);
  await menuItem(page, "Explore the world").click();
  await loaded(page);
  const skip = page.getByRole("button", { name: /^Skip/ });
  await expect(skip).toBeVisible();
  await page.waitForTimeout(450); // a scene ignores a skip in its first 400 ms (#155)
  await page.keyboard.press("Escape");
  await expect(skip).toBeHidden();
  // Nothing drawn over the floor where it is read.
  await page.addStyleTag({ content: ".world-top,.world-prompt,.world-controls,.world-legend,.world-pad,.world-run,.scene-caption,.coach-hint{visibility:hidden!important}" });

  // The meadow's plaza at noon, the hero facing the camera. The patch: 0.45 of a tile south of the feet.
  await warpTo(page, "overworld", 25, 15, "s");
  await host(page, "sixfoldClock", 720);
  await page.waitForTimeout(1500); // the warp's fade gone
  const shaded = await patch(page, (await host(page, "sixfoldFeet", 0, 0.45)) as number[]);
  // The band across the fronts of both soles, where the owner still saw a white rectangle under every person once the
  // disc was dark: the soles were cream. Even its brightest tenth is darker than the shadowed floor past the toes.
  const sole = await patch(page, [], await soles(page), true);

  // The same patch of floor with the hero two tiles north.
  await warpTo(page, "overworld", 25, 13, "s");
  await host(page, "sixfoldClock", 720);
  await page.waitForTimeout(1500);
  const bare = await patch(page, (await host(page, "sixfoldFeet", 0, 2.45)) as number[]);

  expect(shaded, `shaded ${shaded.toFixed(1)} vs bare ${bare.toFixed(1)}`).toBeLessThan(bare * 0.85);
  expect(sole, `soles ${sole.toFixed(1)} vs shaded ${shaded.toFixed(1)}`).toBeLessThan(shaded);
});
