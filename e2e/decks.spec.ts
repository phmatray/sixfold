import { editSave, expect, test, menuItem, readSave, title, type Page } from "./helpers";

/** From the title: edit the first deck, take one card out, fill back with energy, save. */
async function editFirstDeck(page: Page) {
  await menuItem(page, "My decks").click();
  await page.getByRole("button", { name: "Edit", exact: true }).first().click();
  await expect(page.getByRole("heading", { level: 1, name: "Deck editor" })).toBeAttached();
  const deck = page.getByRole("tabpanel", { name: /^Deck/ });
  await deck.getByRole("button", { name: /^Remove one / }).first().click();
  await deck.getByRole("button", { name: "Fill with energy" }).click();
  await page.getByRole("button", { name: "Save deck" }).click();
  await expect(page.getByRole("button", { name: "Saved" })).toBeVisible();
  await page.getByRole("button", { name: "Decks", exact: true }).click();
  await page.getByRole("button", { name: "Back" }).click();
  await expect(menuItem(page, "My decks")).toBeVisible();
}

test("an edited deck is saved and survives a reload", async ({ page }) => {
  await title(page);
  await editFirstDeck(page);
  const once = (await readSave(page)).decks;
  expect(once?.length).toBeGreaterThan(0);

  // A second edit changes the saved list again.
  await editFirstDeck(page);
  const twice = (await readSave(page)).decks;
  expect(twice).not.toEqual(once);

  await page.reload();
  await expect(menuItem(page, "My decks")).toBeVisible();
  expect((await readSave(page)).decks).toEqual(twice);
});

test("the binder and the deck editor filter by set @phone @webkit", async ({ page }) => {
  await title(page);
  await menuItem(page, "Collection").click();
  const set = page.getByRole("combobox", { name: "Set" });
  await expect(page.getByRole("heading", { level: 1, name: "Collection" })).toBeAttached();
  // A phone folds the filters away.
  if (page.viewportSize()!.width <= 760) await page.getByText("Filter and sort").click();
  // Deep Seals is not released: no way to ask for it.
  await expect(set.getByRole("option")).toHaveText(["All sets", "First set", "Crossroads"]);
  await page.getByRole("button", { name: "Next page" }).click();
  await set.selectOption({ label: "Crossroads" });
  await expect(page.getByText("64 cards shown")).toBeAttached();
  await expect(page.getByRole("slider", { name: "Page" })).toHaveValue("1");
  await expect(page.getByRole("button", { name: /^Blankin/ })).toBeVisible();
  await set.selectOption({ label: "First set" });
  await expect(page.getByText("112 cards shown")).toBeAttached();
  await page.getByRole("button", { name: "Back" }).click();

  await menuItem(page, "My decks").click();
  await page.getByRole("button", { name: "Edit", exact: true }).first().click();
  // The starter holds no Crossroads card, so none of the player's own are left.
  await page.getByRole("combobox", { name: "Set" }).selectOption({ label: "Crossroads" });
  const pane = page.locator("#pane-cards");
  await expect(pane.getByRole("listitem")).toHaveCount(0);
  await pane.getByRole("button", { name: "Clear filters" }).click();
  await expect(pane.getByRole("listitem")).not.toHaveCount(0);
});

test("owning all six faces lends the Six Faces deck", async ({ page }) => {
  await title(page);
  await editSave(
    page,
    `const sign = (head) => { let h = 0x811c9dc5; for (const b of new TextEncoder().encode(head)) h = Math.imul(h ^ b, 0x01000193) >>> 0; return head + ";" + (h >>> 0).toString(16).padStart(8, "0"); };
     secs.collection = [sign("v1;134:1,135:1,136:1,137:1,138:1,139:1")];`,
  );
  await page.reload();
  await expect(page.getByRole("status").filter({ hasText: "Six Faces" })).toContainText("Deck unlocked", { timeout: 30_000 });
  await menuItem(page, "My decks").click();
  const six = page.getByRole("region", { name: "Deck shelf" }).getByRole("listitem").filter({ hasText: "Six Faces" });
  await expect(six.getByRole("button", { name: "Copy to my decks: Six Faces" })).toBeVisible();
});
