import AxeBuilder from "@axe-core/playwright";
import { readFileSync } from "node:fs";
import { expect, test, editSave, frames, loaded, menuItem, readSave, title, titleSettled, warpTo, type Locator, type Page } from "./helpers";

// #117 on Scree Pass: the barred stair (gate scree_bar at 10,25, lifted from 10,24 above) and the drop at the broken
// fence (18,18 down to 18,19).

/** Where the save says the hero stands: `map,x,z,facing`. */
const at = async (page: Page) => (await readSave(page)).world_at?.[0] ?? "";

/** Hold an arrow key until the saved position matches `want` (600 frames at most, as world.spec.ts walks). */
async function walk(page: Page, key: string, want: RegExp) {
  await page.keyboard.down(key);
  try {
    await page.evaluate(() => ((window as unknown as { walked: number }).walked = 0));
    await page.waitForFunction(
      ([src, max]) => {
        const at = /\[world_at\]\n(.*)/.exec(localStorage.getItem("sixfold.save.1") ?? "")?.[1] ?? "";
        if (new RegExp(src).test(at)) return true;
        const w = window as unknown as { walked: number };
        if (++w.walked > max) throw new Error(`still at "${at}" after ${max} frames`);
        return false;
      },
      [want.source, 600] as const,
      { polling: "raf", timeout: 0 },
    );
  } finally {
    await page.keyboard.up(key);
  }
}

/** A new game in the world, its intro scene skipped. */
async function explore(page: Page) {
  await title(page);
  await menuItem(page, "Explore the world").click();
  await loaded(page);
  const skip = page.getByRole("button", { name: /^Skip/ });
  await expect(skip).toBeVisible();
  await page.waitForTimeout(450); // a scene ignores a skip in its first 400 ms (#155)
  await page.keyboard.press("Escape");
  await expect(skip).toBeHidden();
}

test("AC4 (#117): a shortcut is barred from the near side, lifted from the far side, and stays open after a reload", async ({ page }) => {
  await explore(page);
  // From below, on the stair: the gate only reads its text.
  await warpTo(page, "screepass", 10, 26, "n");
  await expect(page.getByRole("button", { name: /^Look at the barred stair/ })).toBeVisible();
  await page.keyboard.press("e");
  const note = page.getByRole("dialog").filter({ hasText: "No way through" });
  await expect(note).toContainText("Barred from the other side.");
  await page.keyboard.press("Escape");
  await expect(note).toBeHidden();

  // Not lifted yet: the world map marks the pass's drop (it is seen), but no shortcut.
  await page.keyboard.press("m");
  const chart = page.getByRole("dialog").filter({ hasText: "World map" });
  await expect(chart.locator('.atlas-mark[data-mark="drop"]')).toBeVisible();
  await expect(chart.locator('.atlas-mark[data-mark="shortcut"]')).toHaveCount(0);
  // #240: what a mark means is written in the page, and no mark covers a name, a crystal or the pin.
  await expect(chart.locator(".atlas-legend")).toContainText("a one-way drop");
  // #493: the legend and the mark say where each drawn drop leads, and only the drawn ones.
  await expect(chart.locator(".atlas-drops li")).toHaveText(["Scree Pass: onto the scree"]);
  // each mark names its place for a screen reader, and keeps a hover hint.
  await expect(chart.locator('.atlas-mark[data-mark="drop"]').first()).toHaveAttribute("aria-label", /.+: A drop: one way down .+/);
  await expect(chart.locator('.atlas-mark[data-mark="drop"]').first()).toHaveAttribute("title", "A drop: one way down onto the scree");
  // ...and is in the accessibility tree (not inside the names' aria-hidden drawing), with the legend drawing it too.
  await expect(chart.getByRole("img", { name: "Scree Pass: A drop: one way down onto the scree", exact: true })).toBeVisible();
  await expect(chart.locator(".atlas-legend li:not([data-gate]) svg")).toHaveCount(1); // gate lines (#478) aside
  for (const vp of [{ width: 1440, height: 900 }, { width: 1280, height: 800 }, { width: 390, height: 844 }]) {
    await page.setViewportSize(vp);
    const hits = await chart.evaluate((root) => {
      const box = (e: Element) => e.getBoundingClientRect();
      const hit = (a: DOMRect, b: DOMRect) => a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom;
      const others = [...root.querySelectorAll(".atlas-label, .atlas-posts > *, .atlas-you")];
      return [...root.querySelectorAll(".atlas-mark")].filter((m) => {
        const own = m.closest(".atlas-label");
        return others.some((o) => o !== own && hit(box(m), box(o)));
      }).length;
    });
    expect(hits, `${vp.width}x${vp.height}`).toBe(0);
  }
  await page.keyboard.press("Escape");
  await expect(chart).toBeHidden();

  // From the terrace above: lift the bar.
  await warpTo(page, "screepass", 10, 24, "s");
  await expect(page.getByRole("button", { name: /^Lift the bar/ })).toBeVisible();
  await page.keyboard.press("e");
  const talk = page.locator(".talk-box");
  await expect(talk).toBeVisible();
  while (await talk.isVisible()) {
    await page.keyboard.press("Enter");
    await page.waitForTimeout(400);
  }
  await expect.poll(async () => (await readSave(page)).progress?.join("\n") ?? "").toContain("sc_scree_bar");

  // Saved: after a reload the way down the stair is open.
  await page.reload();
  await titleSettled(page);
  await menuItem(page, "Continue").click();
  await loaded(page);
  expect(await at(page)).toBe("screepass,10,24,s");
  await walk(page, "ArrowDown", /^screepass,10,2[56],/);

  // And the world map marks it, with the pass's drop.
  await page.keyboard.press("m");
  await expect(chart.locator('.atlas-mark[data-mark="shortcut"]')).toBeVisible();
  await expect(chart.locator('.atlas-mark[data-mark="drop"]')).toBeVisible();
});

test("AC5 (#117): the hero steps down a drop and can't step back up", async ({ page }) => {
  await explore(page);
  await warpTo(page, "screepass", 18, 18, "s");
  await walk(page, "ArrowDown", /^screepass,18,19,/);
  // Back up: the hero turns, but stays below. The walk down can overshoot to the next tile on a slow frame;
  // climbing back from there ends at the drop's foot all the same, and a frame a second on CI needs room.
  await page.keyboard.down("ArrowUp");
  await expect.poll(() => at(page), { timeout: 60_000 }).toBe("screepass,18,19,n");
  await page.waitForTimeout(1500);
  await page.keyboard.up("ArrowUp");
  expect(await at(page)).toBe("screepass,18,19,n");
});

/** Every name, crystal, gate ring and the pin on the chart that a place or region name runs into. */
const crowded = (chart: Locator) =>
  chart.evaluate((root) => {
    const boxes = (sel: string) =>
      [...root.querySelectorAll(sel)].map((e) => {
        const r = document.createRange();
        r.selectNodeContents(e);
        // a name's own lines, not the box they wrap in; a drawn thing's box as it is
        const drawn = e.matches(".gate-mark circle, .crystal, .pin, .atlas-mark");
        const at = e.matches(".gate-mark circle") ? "gate ring" : e.textContent || e.getAttribute("class") || "";
        return { at, rects: drawn ? [e.getBoundingClientRect()] : [...r.getClientRects()] };
      });
    // names and the marks under them (#240), against each other and every drawn thing
    const names = boxes(".atlas-label.region, .atlas-label.place > span[aria-hidden], .atlas-mark");
    const things = boxes(".atlas-post .crystal, .gate-mark circle, .atlas-you .pin");
    const hit = (a: DOMRect, b: DOMRect) => a.left < b.right - 0.5 && b.left < a.right - 0.5 && a.top < b.bottom - 0.5 && b.top < a.bottom - 0.5;
    const hits = (from: typeof names, to: (i: number) => typeof names) =>
      from.flatMap((n, i) => to(i).filter((o) => n.rects.some((a) => o.rects.some((b) => hit(a, b)))).map((o) => `${n.at} / ${o.at}`));
    // and a gate ring under no crystal (#461)
    // and no name off the chart's edge, which clips it
    const edge = root.querySelector(".atlas-chart")!.getBoundingClientRect();
    const clipped = names.filter((n) => n.rects.some((a) => a.left < edge.left || a.right > edge.right || a.top < edge.top || a.bottom > edge.bottom)).map((n) => `${n.at} / off the chart`);
    return [...clipped, ...hits(names, (i) => [...names.slice(i + 1), ...things]), ...hits(boxes(".gate-mark circle"), () => boxes(".atlas-post .crystal"))];
  });

// #341: a charted world is readable on a phone (the chart keeps a size its names fit, and pans), and on a desktop
// (#494).
test("#341: no name on the charted world map runs into another @phone @webkit", async ({ page }) => {
  // Ten world loads (two languages, five sizes): WebKit on CI takes 2–3 min of the 3 min default, so give it room.
  test.setTimeout(6 * 60_000);
  const atlas = JSON.parse(readFileSync("../web/world/atlas.json", "utf8"));
  const flags = [
    ...atlas.maps.map((m: { id: string }) => `f:seen_${m.id}`),
    ...atlas.waymarks.map((w: { id: string }) => `f:way_${w.id}`),
    ...atlas.marks.filter((k: { id?: string }) => k.id).map((k: { id: string }) => `f:sc_${k.id}`),
  ];
  await explore(page);
  await page.reload(); // back to the title, so the running world saves nothing over the edit
  await expect(page.getByRole("navigation", { name: "Main menu" })).toBeVisible({ timeout: 30_000 });
  await editSave(page, `secs.progress = [(secs.progress?.[0] ?? "") + ",${flags.join(",")}"]; secs.world_at = ["overworld,25,13,s"];`);
  for (const [lang, resume, sheet] of [["en", "Continue", "World map"], ["fr", "Continuer", "Carte du monde"]]) {
    await page.evaluate((l) => localStorage.setItem("sixfold.lang", l), lang);
    for (const [width, height] of [[390, 844], [844, 390], [960, 600], [1100, 700], [1440, 900]]) {
      await page.setViewportSize({ width, height });
      await page.goto("/");
      await titleSettled(page);
      await page.getByRole("button", { name: new RegExp(`^${resume}`) }).click();
      await expect(page.getByRole("button", { name: "Menu", exact: true })).toBeVisible();
      await expect(page.getByRole("status").filter({ hasText: /Loading the world|Chargement du monde/ })).toBeHidden({ timeout: 60_000 });
      await page.keyboard.press("m");
      const chart = page.getByRole("dialog").filter({ hasText: sheet });
      await expect(chart.locator(".atlas-label.place")).toHaveCount(atlas.maps.length);
      await page.evaluate(() => document.fonts.ready);
      const hits = await crowded(chart);
      for (const k of atlas.marks.filter((k: { kind: string }) => k.kind === "drop")) {
        const place = atlas.maps.find((m: { id: string }) => m.id === k.map)[lang === "fr" ? "name_fr" : "name"];
        await expect(chart.locator(".atlas-drops")).toContainText(`${place}${lang === "fr" ? "\u00a0" : ""}: ${lang === "fr" ? k.to_fr : k.to}`);
        await expect(chart.locator(`.atlas-label[data-map="${k.map}"] .atlas-mark[data-mark="drop"]`)).toHaveAttribute("aria-label", new RegExp(`${lang === "fr" ? k.to_fr : k.to}$`));
      }
      // and every drop mark is at least as tall as a line of its place's name
      const short = await chart.locator('.atlas-mark[data-mark="drop"]').evaluateAll((all) =>
        all.filter((m) => {
          const r = document.createRange();
          r.selectNodeContents(m.closest(".atlas-label")!.querySelector(":scope > span[aria-hidden]")!);
          return m.querySelector("svg")!.getBoundingClientRect().height < r.getClientRects()[0].height;
        }).length);
      expect(short, `${lang} ${width}`).toBe(0);
      // on a large screen the last landing is read beside the chart, without scrolling
      if (width === 1440) await expect(chart.locator(".atlas-drops li").last()).toBeInViewport({ ratio: 1 });
      // every name keeps off the others, the crystals, the gate rings (#461), the pin and the chart's edge (#494)
      expect(hits, `${lang} ${width}`).toEqual([]);
      // and on the same chart resized to 1280 x 800, without another load of the world
      if (width === 1440) {
        await page.setViewportSize({ width: 1280, height: 800 });
        expect(await crowded(chart), `${lang} 1280`).toEqual([]);
        await page.setViewportSize({ width, height });
      }
      // and the list of landings leaves Travel on the first view beside the chart
      if (width === 1100) await expect(chart.getByRole("button", { name: /^(Travel|Voyager)$/ })).toBeInViewport({ ratio: 1 });
      if (width < 960) {
        // "You are here" is in view as the map opens.
        await expect(chart.locator(".atlas-you")).toBeInViewport({ ratio: 1 });
        // the panned chart stays clean for axe
        const axe = await new AxeBuilder({ page }).include(".world-sheet").analyze();
        expect(axe.violations.filter((v) => v.impact === "serious" || v.impact === "critical").map((v) => v.id)).toEqual([]);
      }
    }
    // A desktop map resized into the panned layout, still open, comes to "You are here" (#461).
    // (a shorter window starts the panning with the width unchanged)
    // The premise: the chart has been seen unpanned. Under load the resize to 1280 x 800 (which pans, at the same
    // width) and back can leave no frame for the chart to see it is whole again, and it keeps the reader's pan (#620).
    const pan = page.locator(".world-sheet .atlas-pan");
    await expect.poll(() => pan.evaluate((e) => e.scrollHeight <= e.clientHeight + 8), { message: `${lang} whole` }).toBe(true);
    await frames(page);
    await page.setViewportSize({ width: 1440, height: 600 });
    await expect.poll(() => page.locator(".world-sheet .atlas-pan").evaluate((e) => e.scrollTop), { message: `${lang} shorter` }).toBeGreaterThan(0);
    await page.setViewportSize({ width: 390, height: 844 });
    await expect(page.locator(".world-sheet .atlas-you"), `${lang} resized`).toBeInViewport({ ratio: 1 });
  }
});
