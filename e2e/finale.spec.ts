import type { Page } from "@playwright/test";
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

// #639: the result screen says which ladder was cleared. The save stands on the sixth rung of each ladder
// (`g:5` and `g:11`) with a deck of three Fighting basics; `Math.random` deals the seed (found on the engine) where
// the rival opens with one Hexon that the first attack knocks out.
const cleared = {
  en: { menu: "Campaign", duel: /^Duel /, active: /^Empty Active spot/, done: /^Done/, hand: /^Your hand/, mine: "Your Active spot", lead: "Tusklet", energy: "Stone Energy", playable: "playable", win: "You win", lose: "You lose", end: /^(End turn|End anyway)/, ladder: "The Gauntlet", clearedOne: "You have cleared a Gauntlet." },
  fr: { menu: "Campagne", duel: /^Défier /, active: /^Zone Active vide/, done: /^Terminé/, hand: /^Votre main/, mine: "Votre zone Active", lead: "Défensin", energy: "Énergie Roc", playable: "jouable", win: "Victoire !", lose: "Défaite", end: /^(Fin du tour|Finir quand même)/, ladder: "L'Épreuve", clearedOne: "Vous avez terminé une Épreuve." },
};
const ladders = [
  { rung: 5, seed: 188, title: { en: "Gauntlet cleared!", fr: "Épreuve réussie !" }, again: { en: "Start a new Gauntlet from the ladder.", fr: "Relancez l'Épreuve depuis le tableau de la Gardienne." } },
  { rung: 11, seed: 59, title: { en: "Gauntlet II cleared!", fr: "Épreuve II réussie !" }, again: { en: "Start a new Gauntlet II from the ladder.", fr: "Relancez l'Épreuve II depuis le tableau de la Gardienne." } },
];

// Into the duel of rung `rung + 1`, up to a lone Tusklet in the Active spot and setup done.
async function fieldLead(page: Page, lang: "en" | "fr", rung: number, seed: number) {
  const t = cleared[lang];
  page.on("dialog", (d) => d.accept());
  await title(page);
  await menuItem(page, "Learn to play").click();
  await page.getByRole("button", { name: "Skip the lesson" }).click();
  await expect(menuItem(page, "Continue")).toBeVisible();
  const beaten = ["bramble", "marlo", "cinza", "quill", "orla", "lumen", "warden"].map((r) => `f:beat_${r}`);
  // `g:` holds the rungs beaten and the run deck's print (`endgame::fingerprint`: FNV-1a over its sorted ids).
  await editSave(page, `
    const fnv = (bytes) => bytes.reduce((h, b) => Math.imul(h ^ b, 0x01000193) >>> 0, 0x811c9dc5);
    const sign = (head) => head + ";" + fnv([...new TextEncoder().encode(head)]).toString(16).padStart(8, "0");
    const deck = [[3, 4], [5, 4], [6, 4], [31, 48]];
    const print = fnv(deck.flatMap(([id, n]) => Array(n).fill([id, 0]).flat())).toString(16).padStart(8, "0");
    const list = deck.map((e) => e.join(":")).join(",");
    secs.collection = [sign("v1;" + list)];
    secs.decks = [sign("d1;" + list + ";Finale")];
    secs.progress = [(secs.progress?.[0] ?? "") + ",${beaten.join(",")},f:intro,f:finale,g:${rung}_" + print];
  `);
  await page.evaluate((l) => localStorage.setItem("sixfold.lang", l), lang);
  await page.reload();
  await titleSettled(page);
  await page.getByRole("button", { name: new RegExp(`^${t.menu}`) }).click();
  await page.evaluate((s) => (Math.random = () => s / 2 ** 32), seed);
  await page.getByRole("button", { name: t.duel }).click();

  const hand = page.getByRole("list", { name: t.hand });
  await hand.getByRole("button", { name: new RegExp(`^${t.lead}`) }).first().click();
  await page.getByRole("button", { name: t.active }).click();
  await page.getByRole("button", { name: t.done }).click();
}

for (const { rung, seed, title: heading, again } of ladders) {
  for (const lang of ["en", "fr"] as const) {
    test(`clearing rung ${rung + 1} says "${heading[lang]}"`, async ({ page }) => {
      const t = cleared[lang];
      await fieldLead(page, lang, rung, seed);
      const hand = page.getByRole("list", { name: t.hand });
      await hand.getByRole("button", { name: new RegExp(`^${t.energy}.*, ${t.playable}$`) }).first().click({ timeout: 60_000 });
      await page.getByRole("group", { name: t.mine }).getByRole("button", { name: new RegExp(`^${t.lead}`) }).click();
      await page.keyboard.press("1");

      const result = page.getByRole("dialog", { name: t.win });
      await expect(result).toBeVisible({ timeout: 60_000 });
      await expect(result.getByText(heading[lang], { exact: true })).toBeVisible();
      if (process.env.SHOT) await page.screenshot({ path: `${process.env.SHOT}-${rung}-${lang}.png` });

      // #645: either ladder sets the same flag, so the panel's line holds for both.
      await page.reload();
      await titleSettled(page);
      await page.getByRole("button", { name: new RegExp(`^${t.menu}`) }).click();
      const done = page.getByRole("region", { name: t.ladder, exact: true }).getByText(t.clearedOne, { exact: true });
      await expect(done).toBeVisible();
      if (process.env.SHOT) await done.screenshot({ path: `${process.env.SHOT}-panel-${rung}-${lang}.png` });
    });

    // #645: with nothing on the Bench, only ending the turn loses the duel, and the run with it.
    test(`losing rung ${rung + 1} says "${again[lang]}"`, async ({ page }) => {
      const t = cleared[lang];
      await fieldLead(page, lang, rung, seed);
      const result = page.getByRole("dialog", { name: t.lose });
      const end = page.getByRole("button", { name: t.end });
      for (let i = 0; i < 60 && !(await result.isVisible()); i++) {
        await expect(result.or(end.and(page.locator("[aria-disabled=false]"))).first()).toBeVisible({ timeout: 60_000 });
        if (await result.isVisible()) break;
        await end.click();
      }
      await expect(result).toBeVisible();
      await expect(result.getByText(again[lang], { exact: true })).toBeVisible();
      if (process.env.SHOT) await page.screenshot({ path: `${process.env.SHOT}-lost-${rung}-${lang}.png` });
    });
  }
}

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
