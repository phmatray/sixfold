// The trailer's menu takes (#376): how to reach each screen, what to do while it is recorded, and for how
// long. Plain ESM with no imports so `node --test` loads it on CI; record.mjs is the only file that
// launches a browser. Every key must be a take the storyboard declares with `by: "trailer"`.
//
//   setup(page)  runs before recording starts: navigate, click through, let shaders settle.
//   play(page)   runs while recording, alongside a `seconds`-long screencast.
const T = 60_000;
const menu = (page, label) => page.getByRole("navigation", { name: "Main menu" }).getByRole("button", { name: new RegExp(`^${label}`) });
const mainMenu = (page) => page.getByRole("navigation", { name: "Main menu" }).waitFor({ timeout: T });

export const TAKES = {
  "title-menu": {
    seconds: 8,
    async setup(page) {
      await mainMenu(page);
      await page.waitForTimeout(5000);
    },
    async play() {},
  },
  // The seeded duel of e2e/duel-packs.spec.ts: one prize, seed 59, a lone Basic that the AI knocks out.
  duel: {
    seconds: 60,
    async setup(page) {
      await mainMenu(page);
      await menu(page, "Play a duel").click();
      await page.getByText("Seed and prizes").click();
      await page.getByLabel("Seed").fill("59");
      await page.getByLabel("Prizes").selectOption("1");
      await page.getByLabel(/^Opponent/).selectOption("hard");
      await page.getByRole("button", { name: "Start the duel" }).click();
      await page.getByRole("heading", { level: 1, name: /^Duel against/ }).waitFor({ state: "attached", timeout: T });
      await page.getByRole("list", { name: /^Your hand/ }).getByRole("button", { name: /, playable$/ }).first().click();
      await page.getByRole("button", { name: /^Empty Active spot/ }).click();
      await page.getByRole("button", { name: /^Done/ }).click();
    },
    async play(page) {
      const result = page.getByRole("dialog", { name: /^You (win|lose)$/ });
      const end = page.getByRole("button", { name: /^(End turn|End anyway)/ }).and(page.locator("[aria-disabled=false]"));
      // The recording is 60 s; past that the page is not worth driving.
      const stop = Date.now() + 60_000;
      let clicks = 0;
      while (Date.now() < stop && !(await result.isVisible())) {
        await result.or(end).first().waitFor({ timeout: Math.max(1, stop - Date.now()) }).catch(() => {});
        if (Date.now() >= stop || (await result.isVisible())) break;
        await end.click({ timeout: 5000 }).then(() => clicks++, () => {});
        await page.waitForTimeout(1200); // the AI's attack, the knock-out and the prize flight play out
      }
      if (!clicks && !(await result.isVisible())) throw new Error("the duel never offered End turn");
    },
  },
  "booster-reveal": {
    seconds: 10,
    async setup(page) {
      await mainMenu(page);
      await menu(page, "Open packs").click();
    },
    async play(page) {
      await page.getByRole("button", { name: /^Open one .*, 1 left$/ }).first().click({ timeout: T });
      await page.getByRole("button", { name: "Tear it open" }).click({ timeout: T });
    },
  },
  binder: {
    seconds: 6,
    async setup(page) {
      await mainMenu(page);
      await menu(page, "Collection").click();
    },
    async play(page) {
      for (let i = 0; i < 4; i++) {
        await page.mouse.wheel(0, 300);
        await page.waitForTimeout(1500);
      }
    },
  },
};
