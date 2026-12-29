import { expect, test, editSave, loaded, menuItem, readSave, title, warpTo, type Page } from "./helpers";

// Re-entering a map (#338). High graphics, forced: the blank frame was a NaN emissive that only High's bloom
// spreads over the whole picture. A small window keeps High quick on CI's software GL.
test.use({ viewport: { width: 420, height: 320 } });

/** A new game in the world, its opening scene skipped. */
async function start(page: Page, graphics = "high") {
  page.on("dialog", (d) => d.accept());
  await page.addInitScript((g) => localStorage.setItem("sixfold.graphics", g), graphics);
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
}

/** The colours on the world's canvas, read just after a frame is drawn: one or two mean a blank picture. */
const colours = (page: Page) =>
  page.evaluate(
    () =>
      new Promise<number>((res) =>
        setTimeout(() =>
          requestAnimationFrame(() => {
            const small = Object.assign(document.createElement("canvas"), { width: 64, height: 48 });
            const g = small.getContext("2d")!;
            g.drawImage(document.querySelector<HTMLCanvasElement>(".world-host canvas")!, 0, 0, 64, 48);
            const d = g.getImageData(0, 0, 64, 48).data, seen = new Set<number>();
            for (let i = 0; i < d.length; i += 4) seen.add(((d[i] >> 3) << 10) | ((d[i + 1] >> 3) << 5) | (d[i + 2] >> 3));
            res(seen.size);
          }),
        ),
      ),
  );

const tier = (page: Page) => page.evaluate(() => (document.querySelector(".world-host") as any).sixfoldStats().graphics);

test("every arrival draws the world, the 20th re-entry and a rebuilt world included", async ({ page }) => {
  test.slow();
  await start(page);
  await expect.poll(() => tier(page), { timeout: 60_000 }).toBe("high");
  const arrive = async (n: number) => {
    const [map, x, z, f] = n % 2 ? (["undermine", 2, 7, "e"] as const) : (["quarry", 14, 41, "n"] as const);
    await warpTo(page, map, x, z, f);
    expect(await colours(page), `arrival ${n}, ${map}`).toBeGreaterThan(8);
  };
  for (let n = 0; n < 20; n++) await arrive(n);

  // The world built anew over the models already fetched, as it is after a duel.
  await page.getByRole("button", { name: "Menu", exact: true }).click();
  await page.getByRole("button", { name: "Quit to title" }).click();
  await menuItem(page, "Continue").click();
  await loaded(page);
  await expect.poll(() => tier(page), { timeout: 60_000 }).toBe("high");
  expect(await colours(page), "back in the undermine").toBeGreaterThan(8);
  await arrive(0);
  await arrive(1);
});

test("re-entering maps leaves no vertex arrays behind (#569)", async ({ page }) => {
  test.slow();
  // The renderer keeps a vertex array per instanced prop until the mesh is disposed: count the live ones.
  await page.addInitScript(() => {
    const p = WebGL2RenderingContext.prototype, make = p.createVertexArray, free = p.deleteVertexArray;
    const w = window as any;
    w.vaos = 0;
    p.createVertexArray = function () {
      w.vaos++;
      return make.call(this);
    };
    p.deleteVertexArray = function (v) {
      if (v) w.vaos--;
      return free.call(this, v);
    };
  });
  await start(page);
  const live: number[] = [];
  for (let n = 0; n < 8; n++) {
    const [map, x, z, f] = n % 2 ? (["undermine", 2, 7, "e"] as const) : (["quarry", 14, 41, "n"] as const);
    await warpTo(page, map, x, z, f);
    await colours(page); // a frame drawn: the map's meshes have their vertex arrays
    live.push(await page.evaluate(() => (window as any).vaos));
  }
  // The same pair of maps drawn again: as many vertex arrays as the first time round, give or take a few.
  expect(live[7] - live[3], `live vertex arrays after each arrival: ${live.join(", ")}`).toBeLessThan(20);
});

test("a tile sealed behind rubble starts the hero on the map's spawn", async ({ page }) => {
  await start(page);
  // North of the first slate fall, whose flag a new save lacks. A saved tile: a warp takes its own as asked.
  await editSave(page, `secs.world_at = ["undermine,12,2,s"];`);
  await page.reload();
  await menuItem(page, "Continue").click();
  await loaded(page);
  await expect.poll(async () => (await readSave(page)).world_at?.[0], { timeout: 60_000 }).toBe("undermine,2,7,e");
});

test("the live region names the area once its arrival scene is over", async ({ page }) => {
  await start(page);
  const region = page.locator("p.sr-only[aria-live=polite]:not(#talk-live)");
  await warpTo(page, "anvilstead", 25, 33, "n");
  await expect(region).toContainText("Anvilstead");
  await warpTo(page, "bastion", 22, 30, "n");
  await expect.poll(async () => (await readSave(page)).progress?.[0] ?? "", { timeout: 60_000 }).toContain("f:reveal_bastion");
  await expect(region).toContainText("The Bastion");
  await expect(region).not.toContainText("Anvilstead");
});

test("the map cache holds no built object of a map (#590)", async ({ page }) => {
  test.slow();
  await start(page, "low");
  const ids: string[] = await page.evaluate(async () => (await (await fetch("world/atlas.json")).json()).maps.map((m: any) => m.id));
  // Every outdoor map on its spawn, then back to the first one.
  for (const id of [...ids, ids[0]]) {
    await expect
      .poll(
        () =>
          page.evaluate(async (id) => {
            const host = document.querySelector(".world-host") as any;
            if (host.sixfoldStats().area === id) return id;
            const { spawn } = await (await fetch(`world/maps/${id}.json`)).json();
            host.sixfoldWarp(id, spawn.x, spawn.z, "s");
            return host.sixfoldStats().area;
          }, id),
        { message: `arrived on ${id}`, timeout: 60_000 },
      )
      .toBe(id);
    await page.keyboard.press("Escape"); // an arrival scene, if any
  }
  const held = await page.evaluate(async () => {
    const maps: any[] = await (document.querySelector(".world-host") as any).sixfoldMaps();
    const seen = new Set<object>(), held: Record<string, number> = {};
    for (const m of maps) {
      const walk = (o: any) => {
        if (!o || typeof o !== "object" || seen.has(o)) return;
        seen.add(o);
        if (o.isObject3D) held[m.title ?? "?"] = (held[m.title ?? "?"] ?? 0) + 1;
        else Object.values(o).forEach(walk);
      };
      walk(m);
    }
    return { maps: maps.length, held };
  });
  expect(held.maps).toBeGreaterThanOrEqual(ids.length);
  expect(held.held, "Object3D reachable from the cache, by map").toEqual({});
});
