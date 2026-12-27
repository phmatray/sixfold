import { editSave, expect, test, frames, loaded, menuItem, title, type Page } from "./helpers";

// A map's ambient life (#115), read through `el.sixfoldLife()`: what life.js drew last frame.
type Life = { critters: Record<string, number>; leaves: number; embers: number; boats: { k: number; on: boolean; x: number; z: number }[]; event: string | null; calm: boolean } | null;
const life = (page: Page) => page.evaluate(() => (document.querySelector(".world-host") as any).sixfoldLife() as Life);
const host = (page: Page, call: string, ...a: unknown[]) => page.evaluate(([c, a]) => (document.querySelector(".world-host") as any)[c as string](...(a as unknown[])), [call, a] as const);

async function enter(page: Page) {
  page.on("dialog", (d) => d.accept());
  await title(page);
  await menuItem(page, "Explore the world").click();
  await loaded(page);
  const skip = page.getByRole("button", { name: /^Skip/ });
  await expect(skip).toBeVisible();
  await page.waitForTimeout(450); // a scene ignores a skip in its first 400 ms (#155)
  await page.keyboard.press("Escape");
  await expect(skip).toBeHidden();
}
const at = async (page: Page, map: string, x: number, z: number) => {
  await host(page, "sixfoldWarp", map, x, z, "s");
  await expect.poll(async () => (await host(page, "sixfoldStats")).area).toBe(map);
  await host(page, "sixfoldClock", 720); // midday
};

test.describe("with motion", () => {
  test.use({ reducedMotion: "no-preference" });

  test("Fernhollow's rabbits and leaves; Gullhaven's boat docks, and waits while a menu is open", async ({ page }) => {
    // A save of this build with the intro and Gullhaven's reveal already shown (#386): its `enter` scene would lock the menu.
    page.on("dialog", (d) => d.accept());
    await title(page);
    await menuItem(page, "Learn to play").click();
    await page.getByRole("button", { name: "Skip the lesson" }).click();
    await expect(menuItem(page, "Continue")).toBeVisible();
    await editSave(page, `secs.progress = [(secs.progress?.[0] ?? "") + ",f:intro,f:reveal_gullhaven"];`);
    await page.reload();
    await menuItem(page, "Continue").click();
    await loaded(page);
    await at(page, "woodland", 45, 13);
    await expect.poll(async () => (await life(page))?.critters.rabbit ?? 0).toBeGreaterThan(0);
    await expect.poll(async () => (await life(page))?.leaves ?? 0).toBeGreaterThan(0);

    await at(page, "gullhaven", 19, 16);
    // Two docking boats since the Tide pass (#266): the pier at 19,17 and the one at 36,24.
    await expect.poll(async () => (await life(page))?.boats.length).toBe(2);
    await frames(page); // the new map compiled its shaders: the page takes clicks again
    await page.getByRole("button", { name: "Menu", exact: true }).click();
    await expect(page.getByRole("dialog", { name: "Menu" })).toBeVisible();
    // The world is paused before the dialog shows and draws one last frame on the next tick: two frames on,
    // that frame is drawn however slow frames are (a fixed 500 ms lost that race on CI's ~1 fps).
    await frames(page);
    const held = (await life(page))!.boats[0];
    await page.waitForTimeout(1500);
    await frames(page); // and frames did tick meanwhile
    expect((await life(page))!.boats[0]).toEqual(held);
  });

  test("the meadow's windmill turns; the quarry's waterfall draws", async ({ page }) => {
    await enter(page);
    await at(page, "overworld", 41, 6);
    await expect.poll(async () => (await host(page, "sixfoldStats")).loops.length).toBe(1);
    const t0 = (await host(page, "sixfoldStats")).loops[0];
    await expect.poll(async () => (await host(page, "sixfoldStats")).loops[0]).toBeGreaterThan(t0);
    // The falling-water shader compiles (the page-error guard fails the test on a shader error).
    await at(page, "quarry", 3, 40);
    await frames(page);
  });

  test("a seal site's calm: nothing spawns round the seal stone", async ({ page }) => {
    await enter(page);
    await at(page, "elder_ring", 20, 17);
    await expect.poll(async () => (await life(page))?.calm).toBe(true); // a frame drawn there
    for (let i = 0; i < 10; i++) {
      const l = (await life(page))!;
      expect(l.calm).toBe(true);
      expect(Object.values(l.critters).reduce((a, b) => a + b, 0)).toBe(0);
      expect(l.event).toBeNull();
      await page.waitForTimeout(500);
    }
  });
});

test("with reduced motion, none of the new life is drawn", async ({ page }) => {
  await enter(page);
  await at(page, "woodland", 45, 13);
  await page.waitForTimeout(1000);
  expect(await life(page)).toBeNull();

  // The windmill's sails hold still.
  await at(page, "overworld", 41, 6);
  await expect.poll(async () => (await host(page, "sixfoldStats")).loops.length).toBe(1);
  const t0 = (await host(page, "sixfoldStats")).loops[0];
  await page.waitForTimeout(1000);
  await frames(page);
  expect((await host(page, "sixfoldStats")).loops[0]).toBe(t0);
});
