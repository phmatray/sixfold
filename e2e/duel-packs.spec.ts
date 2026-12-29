import AxeBuilder from "@axe-core/playwright";
import { expect, test, editSave, loaded, menuItem, moveTo, owned, readSave, title, titleSettled, type Locator, type Page } from "./helpers";

/** No WCAG violation in the open dialog. */
async function axeDialog(page: Page) {
  const { violations } = await new AxeBuilder({ page }).include("[role=dialog]").withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"]).analyze();
  expect(violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target).join(" ")}`)).toEqual([]);
}

test("a duel against the AI is played to the end", async ({ page }) => {
  await title(page);
  await menuItem(page, "Play a duel").click();
  // One prize and a fixed seed: the same short duel every run (an engine or AI
  // change that asks the player something mid-duel would need a step here).
  await page.getByText("Seed and prizes").click();
  await page.getByLabel("Seed").fill("59");
  await page.getByLabel("Prizes").selectOption("1");
  await page.getByLabel(/^Opponent/).selectOption("hard");
  await page.getByRole("button", { name: "Start the duel" }).click();
  await expect(page.getByRole("heading", { level: 1, name: /^Duel against/ })).toBeAttached();

  // A Basic to the Active spot, nothing on the Bench, then only ever end the turn:
  // the AI knocks the lone Active out and wins (a release build has no autoplay).
  const hand = page.getByRole("list", { name: /^Your hand/ });
  await hand.getByRole("button", { name: /, playable$/ }).first().click();
  await page.getByRole("button", { name: /^Empty Active spot/ }).click();
  await page.getByRole("button", { name: /^Done/ }).click();

  const result = page.getByRole("dialog", { name: /^You (win|lose)$/ });
  const end = page.getByRole("button", { name: /^(End turn|End anyway)/ });
  for (let i = 0; i < 60 && !(await result.isVisible()); i++) {
    await expect(result.or(end.and(page.locator("[aria-disabled=false]"))).first()).toBeVisible({ timeout: 60_000 });
    if (await result.isVisible()) break;
    await end.click();
  }
  await expect(result).toHaveAccessibleName("You lose");
  await expect(result.getByRole("heading", { name: "Why you lost" })).toBeVisible();
});

test("opening packs adds cards to the collection @phone @webkit", async ({ page }) => {
  await title(page);
  // WebKit on a busy CI machine can still be settling the first load when the click lands.
  await menuItem(page, "Open packs").click({ timeout: 45_000 });
  await expect(page.getByRole("heading", { level: 1, name: "Open packs" })).toBeVisible();

  // A new player holds three packs, one of each of three kinds.
  const open = async () => {
    await page.getByRole("button", { name: /^Open one .*, 1 left$/ }).first().click();
    await page.getByRole("button", { name: "Tear it open" }).click();
    // With reduced motion the cards turn over at once.
    await expect(page.getByRole("button", { name: "See the collection" })).toBeVisible();
    // Nothing printed on a card spills past its edge, nor the attacks onto the weakness row.
    const spills = await page.locator(".reveal .front-face .card").evaluateAll((cards) =>
      cards.flatMap((card) => {
        // In page pixels: a card still rising in is scaled.
        const box = card.getBoundingClientRect();
        const edge = box.bottom - parseFloat(getComputedStyle(card).borderBottomWidth) * (box.height / (card as HTMLElement).offsetHeight);
        const name = card.querySelector(".card-name")?.textContent;
        const shown = [...card.querySelectorAll(".face > *, .card-foot > *")].filter((e) => getComputedStyle(e).display !== "none");
        const body = card.querySelector<HTMLElement>(".card-body");
        return [
          ...shown.filter((e) => e.getBoundingClientRect().bottom > edge + 0.5).map((e) => `${name}: ${e.className}`),
          ...(body && body.scrollHeight > body.clientHeight + 1 ? [`${name}: attacks`] : []),
        ];
      }),
    );
    expect(spills).toEqual([]);
    // Each card turns in its flip's 3D space and hides its own back: WebKit lets a card on a
    // layer of its own show through a turned-away side otherwise (#205). (Playwright's WebKit
    // screenshots paint without 3D, so no pixel can tell; real Safari did.)
    const flat = await page.locator(".reveal .flip-inner > .side > .card").evaluateAll((cards) =>
      cards.filter((c) => getComputedStyle(c.parentElement!).transformStyle !== "preserve-3d" || getComputedStyle(c).backfaceVisibility !== "hidden").length,
    );
    expect(flat).toBe(0);
  };
  await open();
  const first = await readSave(page);
  // "Choose another" goes back to the shelf.
  await page.getByRole("button", { name: "Choose another (2 left)" }).click();
  await open();
  const second = await readSave(page);
  expect(owned(second)).toBeGreaterThan(owned(first));
  expect(second.wallet).not.toEqual(first.wallet);
});

// Barter Blanket (Trade) is a Crossroads card: the save is handed one deck that holds it.
test("a Trade picks a hand card, goes back, then picks again with a deck card", async ({ page }) => {
  await title(page);
  // Eight Basic Hexons four times over, four Barter Blankets (id 171) and Ember Energy.
  const list = [[0, 4], [3, 4], [5, 4], [7, 4], [10, 4], [11, 4], [13, 4], [14, 4], [28, 24], [171, 4]];
  await editSave(
    page,
    `const sign = (head) => { let h = 0x811c9dc5; for (const b of new TextEncoder().encode(head)) h = Math.imul(h ^ b, 0x01000193) >>> 0; return head + ";" + (h >>> 0).toString(16).padStart(8, "0"); };
     secs.collection = [sign("v1;${list.filter(([id]) => id !== 28).map((e) => e.join(":")).join(",")}")];
     secs.decks = [sign("d1;${[...list].sort(([a], [b]) => a - b).map((e) => e.join(":")).join(",")};Barter")];`,
  );
  await page.reload();
  await menuItem(page, "Play a duel").click();
  await expect(page.getByRole("radio", { name: "Barter" })).toBeChecked();
  await page.getByText("Seed and prizes").click();
  await page.getByLabel("Seed").fill("2");
  await page.getByRole("button", { name: "Start the duel" }).click();

  const hand = page.getByRole("list", { name: /^Your hand/ });
  await hand.getByRole("button", { name: /, playable$/ }).filter({ hasNotText: "Barter Blanket" }).first().click();
  await page.getByRole("button", { name: /^Empty Active spot/ }).click();
  await page.getByRole("button", { name: /^Done/ }).click();
  await hand.getByRole("button", { name: /Barter Blanket.*, playable$/ }).first().click({ timeout: 60_000 });
  await page.getByRole("button", { name: "Play", exact: true }).click();

  const picker = page.getByRole("dialog");
  const give = picker.getByText("First pick the Hexon in your hand to swap away.");
  await expect(give).toBeVisible();
  await picker.locator("button.opt").first().click();
  await expect(picker.getByText(/^Swapping away .+\. Now pick the Hexon from your deck to take\.$/)).toBeVisible();
  await picker.getByRole("button", { name: "Back", exact: true }).click();
  await expect(give).toBeVisible();
  await picker.locator("button.opt").first().click();
  await picker.locator("button.opt").first().click();
  await expect(picker).toBeHidden();
});

test("Chalk Almanac: the top four cards are reordered by keyboard, mouse and touch @phone", async ({ page, hasTouch }) => {
  await title(page);
  // A deck of its own with four Almanacs; with seed 90 two open in hand and the top four all differ.
  await editSave(page, `
    const fnv = (s) => [...new TextEncoder().encode(s)].reduce((h, b) => Math.imul(h ^ b, 0x01000193) >>> 0, 0x811c9dc5);
    const sign = (head) => head + ";" + fnv(head).toString(16).padStart(8, "0");
    const deck = "0:4,3:4,7:4,14:4,15:4,16:4,17:4,18:4,19:4,20:4,21:4,24:4,28:8,117:4";
    secs.collection = [sign("v1;" + deck)];
    secs.decks = [sign("d1;" + deck + ";Lookout")];
  `);
  await page.reload();
  await menuItem(page, "Play a duel").click();
  await page.getByText("Seed and prizes").click();
  await page.getByLabel("Seed").fill("90");
  await expect(page.getByRole("radio", { name: "Lookout" })).toBeChecked();
  await page.getByRole("button", { name: "Start the duel" }).click();

  const hand = page.getByRole("list", { name: /^Your hand/ });
  await hand.getByRole("button", { name: /^Knollop/ }).first().click();
  await page.getByRole("button", { name: /^Empty Active spot/ }).click();
  await page.getByRole("button", { name: /^Done/ }).click();

  const sheet = page.getByRole("dialog", { name: "Order the top of your deck" });
  const look = async () => {
    await hand.getByRole("button", { name: /^Chalk Almanac.*, playable$/ }).first().click();
    await page.getByRole("button", { name: "Play", exact: true }).click();
    await expect(sheet).toBeVisible();
  };
  const names = () => sheet.getByRole("listitem").locator(".arrange-name").allTextContents();
  await look();
  await expect(sheet.getByRole("listitem")).toHaveCount(4);
  const [a, b, c, d] = await names();
  await axeDialog(page);

  // Focus opens on a button that does something, and the end buttons move nothing.
  await expect(sheet.getByRole("button", { name: `Move ${a} down (card 1)` })).toBeFocused();
  await sheet.getByRole("button", { name: `Move ${a} up (card 1)` }).click({ force: true });
  expect(await names()).toEqual([a, b, c, d]);
  // Keyboard: the first card goes down; focus follows it.
  const down = sheet.getByRole("button", { name: `Move ${a} down (card 1)` });
  await moveTo(page, down);
  await page.keyboard.press("Enter");
  await expect(sheet.getByRole("button", { name: `Move ${a} down (card 2)` })).toBeFocused();
  expect(await names()).toEqual([b, a, c, d]);
  // Mouse: the last card goes up.
  await sheet.getByRole("button", { name: `Move ${d} up (card 4)` }).click();
  expect(await names()).toEqual([b, a, d, c]);
  // Touch (the phone project), else the mouse again: that card goes up once more.
  const up = sheet.getByRole("button", { name: `Move ${d} up (card 3)` });
  await (hasTouch ? up.tap() : up.click());
  expect(await names()).toEqual([b, d, a, c]);
  await sheet.getByRole("button", { name: "Put them back in this order" }).click();
  await expect(sheet).toBeHidden();

  // A second Almanac shows the deck as it was left.
  await look();
  expect(await names()).toEqual([b, d, a, c]);
});

// #296: Rook's first duel opens Crossroads at the hall shop.
test("after Rook's first duel, the hall shop sells a Crossroads pack of ten cards", async ({ page }) => {
  test.slow(); // a map load at ~1 frame a second on CI's software GL
  page.on("dialog", (d) => d.accept());
  await title(page);
  await menuItem(page, "Learn to play").click();
  await page.getByRole("button", { name: "Skip the lesson" }).click();
  await expect(menuItem(page, "Continue")).toBeVisible();
  await editSave(
    page,
    `secs.progress = [(secs.progress?.[0] ?? "").replace(/c:\\d+/, "c:500") + ",f:intro,i:running_shoes,f:rook_1"]; secs.world_at = ["shop,7,3,n"];`,
  );
  await page.reload();
  await menuItem(page, "Continue").click();
  await loaded(page);

  await expect(page.getByRole("button", { name: /^Talk to Wynne/ })).toBeVisible({ timeout: 30_000 });
  await page.keyboard.press("e");
  const talk = page.locator(".talk-box");
  await expect(talk).toBeVisible({ timeout: 60_000 });
  const counter = page.getByRole("dialog", { name: "Wynne's pack counter" });
  await expect(async () => {
    if (await talk.isVisible()) await page.keyboard.press("Enter");
    await expect(counter).toBeVisible({ timeout: 700 });
  }).toPass({ timeout: 60_000 });
  await counter.getByRole("button", { name: "Buy one Crossroads Pack for 150 Facets" }).click();
  await expect(counter.getByRole("status")).toContainText("You bought 1 Crossroads Pack.");
  // #592: Wynne's bust can finish baking after the purchase; her counter keeps its
  // button through it. A fixed wait, as nothing on screen says the bake is done.
  await page.waitForTimeout(3000);
  await expect(counter.getByRole("status")).toContainText("You bought 1 Crossroads Pack.");
  await counter.getByRole("button", { name: "Open it now" }).press("Enter", { timeout: 5_000 });
  const menu = page.getByRole("dialog", { name: "Menu" });
  await menu.getByRole("button", { name: /^Open one Crossroads Pack, 1 left$/ }).click();
  await menu.getByRole("button", { name: "Tear it open" }).click();
  await expect(menu.getByRole("button", { name: "See the collection" })).toBeVisible();
  await expect(menu.locator(".reveal .front-face .card")).toHaveCount(10);
});

// #296: the first time a Blankin can take a face, a tip says how its colour is chosen.
test("a Blankin ready to awaken raises the branching tip", async ({ page }) => {
  await title(page);
  // Four Blankin (id 118), its only Basics, four of each face's awakening and Ember Energy.
  await editSave(
    page,
    `const sign = (head) => { let h = 0x811c9dc5; for (const b of new TextEncoder().encode(head)) h = Math.imul(h ^ b, 0x01000193) >>> 0; return head + ";" + (h >>> 0).toString(16).padStart(8, "0"); };
     const faces = "118:4,134:4,135:4,136:4,137:4,138:4,139:4";
     secs.collection = [sign("v1;" + faces)];
     secs.decks = [sign("d1;28:32," + faces + ";Faces")];`,
  );
  await page.reload();
  await menuItem(page, "Play a duel").click();
  await expect(page.getByRole("radio", { name: "Faces", exact: true })).toBeChecked();
  await page.getByText("Seed and prizes").click();
  await page.getByLabel("Seed").fill("2");
  await page.getByRole("button", { name: "Start the duel" }).click();

  const hand = page.getByRole("list", { name: /^Your hand/ });
  await hand.getByRole("button", { name: /^Blankin.*, playable$/ }).first().click();
  await page.getByRole("button", { name: /^Empty Active spot/ }).click();
  await page.getByRole("button", { name: /^Done/ }).click();

  // Not on the turn it arrives: end turns until it can awaken.
  const tip = page.getByText("Your Blankin can take a face now.");
  const end = page.getByRole("button", { name: /^(End turn|End anyway)/ });
  for (let i = 0; i < 6 && !(await tip.first().isVisible()); i++) {
    await expect(tip.first().or(end.and(page.locator("[aria-disabled=false]"))).first()).toBeVisible({ timeout: 60_000 });
    if (await tip.first().isVisible()) break;
    await end.click();
  }
  await expect(tip.first()).toBeVisible();
});

// #544: no shipped deck holds a Deep Seals reveal or mover, so the save is handed one made of
// shipped cards: Surveyor's Lens (232), Siphon Cord (235) and Ache Thread (239).
const seals = {
  en: {
    menu: "Play a duel", seed: "Seed and prizes", seedLabel: "Seed", start: "Start the duel", hand: /^Your hand/,
    active: /^Empty Active spot/, bench: /^Bench place \d, empty/, done: /^Done/, play: "Play", playable: "playable", end: /^(End turn|End anyway)/,
    lens: "Surveyor's Lens", cord: "Siphon Cord", thread: "Ache Thread", cindrel: "Cindrel", scampit: "Scampit", flarrow: "Flarrow", energy: "Ember Energy",
    myActive: "Your Active spot", myBench: /^Your Bench/, theirActive: "Opponent's Active spot", theirBench: /^Opponent's Bench/,
    theirs: "Opponent's hand", reopen: /\. Revealed, open$/, close: "Close", back: "Back",
    mon: (name: string, hp: number, max: number, energy: number) => new RegExp(`^${name}, .+, ${hp} of ${max} HP, ${energy} energy`),
    pickEnergy: "First pick the energy to move.", energyFrom: /^Moving .+ from .+\. Now pick the Hexon that receives it\.$/,
    pickDamage: "First pick the Hexon to take damage from.", damageFrom: /^Moving damage from .+\. Now pick the Hexon that takes it\.$/,
  },
  fr: {
    menu: "Jouer un duel", seed: "Graine et Récompenses", seedLabel: "Graine", start: "Lancer le duel", hand: /^Votre main/,
    active: /^Zone Active vide/, bench: /^Place \d du Banc, libre/, done: /^Terminé/, play: "Jouer", playable: "jouable", end: /^(Fin du tour|Finir quand même)/,
    lens: "Loupe d'arpentage", cord: "Cordon siphon", thread: "Fil à douleur", cindrel: "Braisillon", scampit: "Galopiot", flarrow: "Flambèche", energy: "Énergie Braise",
    myActive: "Votre zone Active", myBench: /^Votre Banc/, theirActive: "Zone Active adverse", theirBench: /^Banc adverse/,
    theirs: "Main adverse", reopen: /\. Révélée, ouvrir$/, close: "Fermer", back: "Retour",
    mon: (name: string, hp: number, max: number, energy: number) => new RegExp(`^${name}, .+, ${hp} PV sur ${max}, ${energy} énergie`),
    pickEnergy: "Choisissez d'abord l'énergie à déplacer.", energyFrom: /^.+ quitte .+\. Choisissez maintenant le Hexon qui la reçoit\.$/,
    pickDamage: "Choisissez d'abord le Hexon à qui retirer des dégâts.", damageFrom: /^Dégâts retirés à .+\. Choisissez maintenant le Hexon qui les reçoit\.$/,
  },
};

for (const lang of ["en", "fr"] as const) {
  for (const input of ["keyboard", "pointer"] as const) {
    test(`the revealed hand and both move pickers, by ${input}, in ${lang} @phone`, async ({ page, hasTouch }) => {
      const t = seals[lang];
      await title(page);
      await editSave(page, `
        const fnv = (s) => [...new TextEncoder().encode(s)].reduce((h, b) => Math.imul(h ^ b, 0x01000193) >>> 0, 0x811c9dc5);
        const sign = (head) => head + ";" + fnv(head).toString(16).padStart(8, "0");
        const deck = "0:4,3:4,5:4,7:4,14:4,28:28,232:4,235:4,239:4";
        secs.collection = [sign("v1;" + deck)];
        secs.decks = [sign("d1;" + deck + ";Seals")];
      `);
      await page.evaluate((l) => localStorage.setItem("sixfold.lang", l), lang);
      await page.reload();
      await titleSettled(page);
      await page.getByRole("button", { name: new RegExp(`^${t.menu}`) }).click();
      await expect(page.getByRole("radio", { name: "Seals" })).toBeChecked();
      await page.getByText(t.seed).click();
      await page.getByLabel(t.seedLabel).fill("250");
      await page.getByRole("button", { name: t.start }).click();

      // Keyboard: Tab to the control and press Enter. Pointer: a tap on the phone, else the mouse.
      const use = async (target: Locator) => {
        if (input === "pointer") return hasTouch ? target.tap() : target.click();
        await moveTo(page, target);
        await page.keyboard.press("Enter");
      };
      const hand = page.getByRole("list", { name: t.hand });
      const card = (name: string) => hand.getByRole("button", { name: new RegExp(`^${name}`) }).first();
      const play = async (name: string) => {
        await hand.getByRole("button", { name: new RegExp(`^${name}.*, ${t.playable}$`) }).first().click({ timeout: 60_000 });
        await page.getByRole("button", { name: t.play, exact: true }).click();
      };

      await card(t.cindrel).click();
      await page.getByRole("button", { name: t.active }).click();
      await card(t.scampit).click();
      await page.getByRole("button", { name: t.bench }).click();
      await page.getByRole("button", { name: t.done }).click();

      // The revealed hand opens with the Lens; the opponent's fan is the way back to it.
      await play(t.lens);
      const theirs = page.getByRole("dialog", { name: t.theirs });
      await expect(theirs.locator(".discard-card")).toHaveCount(5);
      await axeDialog(page);
      await use(theirs.getByRole("button", { name: t.close }));
      await expect(theirs).toBeHidden();
      await use(page.getByRole("button", { name: t.reopen }));
      await expect(theirs.locator(".discard-card")).toHaveCount(5);
      await use(theirs.getByRole("button", { name: t.close }));
      await expect(theirs).toBeHidden();

      // Both movers ask twice: what leaves, then where to; Back returns to the first question.
      const picker = page.getByRole("dialog");
      const move = async (first: string, second: RegExp, choices: number) => {
        await expect(picker.getByText(first)).toBeVisible();
        await expect(picker.locator("button.opt")).toHaveCount(1);
        await axeDialog(page);
        await use(picker.locator("button.opt").first());
        await expect(picker.getByText(second)).toBeVisible();
        await use(picker.getByRole("button", { name: t.back, exact: true }));
        await expect(picker.getByText(first)).toBeVisible();
        await use(picker.locator("button.opt").first());
        await expect(picker.getByText(second)).toBeVisible();
        await expect(picker.locator("button.opt")).toHaveCount(choices);
        await axeDialog(page);
        await use(picker.locator("button.opt").first());
        await expect(picker).toBeHidden();
      };

      await card(t.energy).click();
      const zone = (name: string | RegExp) => page.getByRole("group", { name });
      await zone(t.myActive).getByRole("button", { name: new RegExp(`^${t.cindrel}`) }).click();
      await play(t.cord);
      await move(t.pickEnergy, t.energyFrom, 1);
      const mon = (side: string | RegExp, name: string, hp: number, max: number, energy: number) => zone(side).getByRole("button", { name: t.mon(name, hp, max, energy) });
      await expect(mon(t.myBench, t.scampit, 40, 40, 1)).toBeVisible();
      await expect(mon(t.myActive, t.cindrel, 50, 50, 0)).toBeVisible();

      // Their turn, then the Thread has damage to move and two Benched Hexons to take it.
      const thread = hand.getByRole("button", { name: new RegExp(`^${t.thread}.*, ${t.playable}$`) }).first();
      const end = page.getByRole("button", { name: t.end });
      for (let i = 0; i < 4 && !(await thread.isVisible()); i++) {
        await expect(thread.or(end.and(page.locator("[aria-disabled=false]"))).first()).toBeVisible({ timeout: 60_000 });
        if (await thread.isVisible()) break;
        await end.click();
      }
      await play(t.thread);
      await move(t.pickDamage, t.damageFrom, 2);
      // Flarrow's 10 damage is now on the opponent's Benched Hexon, leftmost on the table.
      await expect(mon(t.theirActive, t.flarrow, 70, 70, 2)).toBeVisible();
      await expect(mon(t.theirBench, t.cindrel, 40, 50, 0)).toBeVisible();
    });
  }
}
