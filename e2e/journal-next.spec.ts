import { expect, test, editSave, loaded, menuItem, title } from "./helpers";

// #480: the journal's Next line reads as one sentence with its seal pips inline, beside the label. Marlo's
// seal stands at "2 of 3" with these flags, so the line carries the pips (●●○) and a Rival tone.
const flags = ["f:keepers", "f:intro", "f:reveal_bellflats", "f:beat_t_tobin", "f:beat_bramble", "f:beat_t_pell", "f:beat_t_nell"];

test("the journal's Next line wraps as one sentence around its seal pips @phone @webkit", async ({ page }) => {
  page.on("dialog", (d) => d.accept());
  await title(page);
  await menuItem(page, "Learn to play").click();
  await page.getByRole("button", { name: "Skip the lesson" }).click();
  await expect(menuItem(page, "Continue")).toBeVisible();
  await editSave(page, `secs.progress = [(secs.progress?.[0] ?? "") + ",${flags.join(",")}"]; secs.world_at = ["bellflats,22,16,n"];`);

  for (const [lang, resume, sentence] of [
    ["en", "Continue", "beat one more Saltreach duelist"],
    ["fr", "Continuer", "battez encore un duelliste"],
  ] as const) {
    await page.evaluate((l) => localStorage.setItem("sixfold.lang", l), lang);
    await page.goto("/");
    await page.getByRole("button", { name: new RegExp(`^${resume}`) }).click();
    await loaded(page);
    for (const [width, height] of [[390, 844], [1280, 800]]) {
      await page.setViewportSize({ width, height });
      await page.keyboard.press("j");
      const journal = page.getByRole("dialog", { name: "Journal" });
      await expect(journal).toBeVisible();
      const line = journal.locator("p.objective");
      await expect(line).toContainText(sentence);
      await expect(line.locator(".ch-earn i")).toHaveCount(3);

      const geo = await line.evaluate((el) => {
        const box = (e: Element) => {
          const r = e.getBoundingClientRect();
          return { x: r.x, y: r.y, w: r.width, h: r.height, bottom: r.bottom };
        };
        const label = el.querySelector(".objective-label") as HTMLElement;
        const pips = el.querySelector(".ch-earn") as HTMLElement;
        // The sentence is the element after the label: the wrapper that holds the text and the pips.
        const after = [...el.children].filter((c) => c !== label);
        const sentence = after.length === 1 && after[0] !== pips ? (after[0] as HTMLElement) : null;
        return {
          line: box(el),
          label: box(label),
          pips: box(pips),
          pipsAreDirectChildren: pips.parentElement === el,
          sentence: sentence ? box(sentence) : null,
        };
      });

      // No pip column: the pips sit inside the sentence, not as a flex item of their own.
      expect(geo.pipsAreDirectChildren, `${lang} ${width}: pips are a flex item of their own`).toBe(false);
      expect(geo.sentence, `${lang} ${width}: text and pips are one element`).not.toBeNull();
      const s = geo.sentence!;
      // The sentence takes the line beside the label, not a narrow column.
      expect(s.w, `${lang} ${width}: sentence width`).toBeGreaterThan(geo.line.w * 0.6);
      // The pips sit on the sentence's own line boxes.
      expect(geo.pips.y, `${lang} ${width}: pips above the sentence`).toBeGreaterThanOrEqual(s.y - 1);
      expect(geo.pips.bottom, `${lang} ${width}: pips below the sentence`).toBeLessThanOrEqual(s.bottom + 1);
      // The label keeps its place: at the start of the line, level with the sentence's first line.
      expect(geo.label.x, `${lang} ${width}: label left edge`).toBeCloseTo(geo.line.x, 0);
      expect(geo.label.y, `${lang} ${width}: label top`).toBeLessThan(s.y + 12);

      await page.keyboard.press("Escape");
      await expect(journal).toBeHidden();
    }
  }
});
