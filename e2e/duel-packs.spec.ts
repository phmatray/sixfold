import { expect, test, menuItem, editSave, owned, readSave, title } from "./helpers";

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

// Barter Blanket (Trade) is a Crossroads card, not yet sold (#293): the save is handed one deck that holds it.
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
