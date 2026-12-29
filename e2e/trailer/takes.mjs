// The trailer's takes: the menus (#376) and the journey through the world (#379): how to reach each screen, what to do while it is recorded, and for how
// long. Plain ESM with no imports so `node --test` loads it on CI; record.mjs is the only file that
// launches a browser. Every key must be a take the storyboard declares with `by: "trailer"`.
//
//   setup(page)  runs before recording starts: navigate, click through, let shaders settle.
//   play(page, wait)  runs while the `seconds`-long clip records; wait(ms) waits in the page's own time and
//                     returns false once the clip is over (never page.waitForTimeout here).
const T = 60_000;
const menu = (page, label) => page.getByRole("navigation", { name: "Main menu" }).getByRole("button", { name: new RegExp(`^${label}`) });
const mainMenu = (page) => page.getByRole("navigation", { name: "Main menu" }).waitFor({ timeout: T });
// Menu screens sit over a still of the title's place, taken once its backdrop has built (world/title.js). Leave the
// title sooner and they are flat navy, so a take that opens one waits for the still, or runs differ (#595).
const still = (page) => page.locator("html[data-world-still]").waitFor({ state: "attached", timeout: T });

// The chrome a take must not show: the Skip buttons, the "Saved" note and every toast. record.mjs injects CHROME
// once, just before a take records, so the setups still see (and click through) the Skip buttons.
export const CHROME_SELECTORS = [".world-skip", ".talk-skip", ".reveal-skip", ".autosave", ".ach-toast-region", ".update-toast"];
export const CHROME = `${CHROME_SELECTORS.join(",")}{display:none!important}`;

// The HUD hidden as e2e/life-clips.mjs hides it (talk boxes are UI and stay). The cursor rule is repeated here
// because the reload in intoWorld drops the one record.mjs added.
export const HIDE = ".world-top,.world-prompt,.world-controls,.world-legend,.world-pad,.world-run,.scene-caption,.coach-hint,.debug-panel{visibility:hidden!important}";

// Copied from e2e/helpers.ts's `editSave` (types dropped): rewrites slot 1 as the game stores it,
// `sixfold-save;1;<fnv1a>` over the section lines (engine `save.rs`). `edit` changes the sections in place.
export async function editSave(page, edit) {
  await page.evaluate((edit) => {
    const fnv = (s) => {
      let h = 0x811c9dc5;
      for (const b of new TextEncoder().encode(s)) h = Math.imul(h ^ b, 0x01000193) >>> 0;
      return h >>> 0;
    };
    const secs = {};
    let cur = [];
    for (const l of (localStorage.getItem("sixfold.save.1") ?? "").split("\n").slice(1)) {
      const m = /^\[([a-z0-9_]+)\]$/.exec(l);
      if (m) secs[m[1]] = cur = [];
      else cur.push(l);
    }
    new Function("secs", edit)(secs);
    const body = Object.entries(secs).flatMap(([k, v]) => [`[${k}]`, ...v]).join("\n");
    localStorage.setItem("sixfold.save.1", `sixfold-save;1;${fnv(body).toString(16).padStart(8, "0")}\n${body}`);
    localStorage.removeItem("sixfold.save.1.prev");
  }, edit);
}

export const host = (page, call, ...args) =>
  page.evaluate(([call, args]) => document.querySelector(".world-host")[call](...args), [call, args]);

// Into the world at `at` ("map,x,z,facing"), on a new save with its lesson skipped and `flags` added.
export async function intoWorld(page, flags, at) {
  page.on("dialog", (d) => d.accept());
  await mainMenu(page);
  await menu(page, "Learn to play").click();
  await page.getByRole("button", { name: "Skip the lesson" }).click();
  await menu(page, "Continue").waitFor({ timeout: T });
  await editSave(page, `secs.progress = [(secs.progress?.[0] ?? "") + ",${flags.join(",")}"]; secs.world_at = ["${at}"];`);
  await page.reload();
  await menu(page, "Continue").click();
  await page.getByRole("button", { name: "Menu", exact: true }).waitFor({ timeout: T });
  await page.getByRole("status").filter({ hasText: "Loading the world" }).waitFor({ state: "hidden", timeout: T });
  await page.waitForTimeout(1000);
  for (let i = 0; i < 5; i++) {
    const skip = page.getByRole("button", { name: /^Skip/ });
    if (!(await skip.isVisible())) break;
    await page.waitForTimeout(450); // a scene ignores a skip in its first 400 ms
    await page.keyboard.press("Escape");
    await page.waitForTimeout(1500);
  }
  await page.addStyleTag({ content: HIDE + "*{cursor:none!important}" });
}

async function walk(page, x, z) {
  const path = await host(page, "sixfoldWalk", x, z);
  if (!path.length) throw new Error(`no way to walk to ${x},${z}`);
}
// In play, a wait has no timeout: page time only moves a frame per screenshot, so wall-clock time says nothing
// about the clip. A play still waiting when its clip ends fails the take.
const says = (page, who, line) => page.getByRole("dialog", { name: who }).filter({ hasText: line }).waitFor({ timeout: 0 });

const SEALS = ["bramble", "marlo", "cinza", "quill", "orla", "lumen"].map((keeper) => `f:beat_${keeper}`);
const MARLO = ["f:keepers", "f:intro", "f:reveal_bellflats", "f:beat_bramble", "f:beat_t_tobin", "f:beat_t_pell", "f:beat_t_nell", "f:beat_t_skye"];

export const TAKES = {
  // Sixfold Meadow at midday. Two townsfolk walk loops side by side below the main path: Pip from 14,23 (two
  // tiles east and back) and Wren from 17,24 (a square down to z 26). 17,23, two rows under the path and off
  // both loops, keeps both walkers in frame around the hero.
  "meadow-routines": {
    seconds: 8,
    async setup(page) {
      await intoWorld(page, ["f:intro"], "overworld,17,23,s");
      await host(page, "sixfoldClock", 720);
      await page.waitForTimeout(2500); // shaders compiled, the first frames settled
    },
    async play() {},
  },
  // Rootholm's inn, upstairs: from beside the bed, two tiles west toward the window at 0,3.
  "inn-upstairs": {
    seconds: 6,
    async setup(page) {
      await intoWorld(page, ["f:intro"], "inn_grove_up,7,3,e");
      await host(page, "sixfoldClock", 720);
      await page.waitForTimeout(2500);
    },
    async play(page, wait) {
      await wait(1500);
      await walk(page, 5, 3);
    },
  },
  // Marlo's entrance on the Bellflats: one step toward him, no skip.
  "keeper-entrance": {
    seconds: 10,
    async setup(page) {
      await intoWorld(page, MARLO, "bellflats,22,18,n");
      await host(page, "sixfoldClock", 720);
      await page.waitForTimeout(2500);
    },
    async play(page) {
      await walk(page, 22, 17);
      await says(page, "Marlo", "There you are.");
    },
  },
  // The sealed door rings for six seals and Sable speaks through it; then through the door to her entrance.
  "warden-entrance": {
    seconds: 12,
    async setup(page) {
      await intoWorld(page, ["f:intro", "f:vouched", ...SEALS], "shop,2,6,w");
      await page.waitForTimeout(2500);
    },
    async play(page, wait) {
      await walk(page, 1, 6);
      await says(page, "Sable", "Come through");
      await wait(2000); // the line is read
      const sable = page.getByRole("dialog", { name: "Sable" });
      for (let i = 0; i < 5 && (await sable.isVisible()); i++) {
        await page.keyboard.press("Enter"); // finishes the line, then closes it
        await wait(400);
      }
      // The scene is over when the world leaves its in-scene state (CHROME hides the Skip button, so waiting on it would not wait).
      await page.waitForFunction(() => !document.querySelector(".world.in-scene"), null, { timeout: 0 });
      await walk(page, 0, 6);
      // Her entrance has begun. Her next line comes some 5 s after the clip ends, so the take does not wait for it.
      await page.locator(".world.in-scene").waitFor({ state: "attached", timeout: 0 });
    },
  },
  "title-menu": {
    seconds: 8,
    async setup(page) {
      await mainMenu(page);
      await still(page); // the first place is built: the 5 s count from its shot, not from a load of any length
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
    async play(page, wait) {
      const result = page.getByRole("dialog", { name: /^You (win|lose)$/ });
      const end = page.getByRole("button", { name: /^(End turn|End anyway)/ }).and(page.locator("[aria-disabled=false]"));
      // The duel ends before the clip does; a clip that ends first stops the loop.
      let clicks = 0;
      while (!(await result.isVisible())) {
        if (!(await end.isVisible())) {
          if (!(await wait(100))) break;
          continue;
        }
        await end.click({ timeout: 5000 }).then(() => clicks++, () => {});
        if (!(await wait(1200))) break; // the AI's attack, the knock-out and the prize flight play out
      }
      if (!clicks && !(await result.isVisible())) throw new Error("the duel never offered End turn");
    },
  },
  "booster-reveal": {
    seconds: 10,
    async setup(page) {
      await mainMenu(page);
      await still(page);
      await menu(page, "Open packs").click();
    },
    async play(page) {
      await page.getByRole("button", { name: /^Open one .*, 1 left$/ }).first().click({ timeout: 0 });
      await page.getByRole("button", { name: "Tear it open" }).click({ timeout: 0 });
    },
  },
  binder: {
    seconds: 6,
    async setup(page) {
      await mainMenu(page);
      await still(page);
      await menu(page, "Collection").click();
    },
    async play(page, wait) {
      await wait(500);
      // Scrolled from the page's own frames, one step per recorded frame (mouse.wheel lands between them, unevenly),
      // and over within the storyboard's 3 s. 100 px only: much further and the top row of cards leaves the frame.
      await page.evaluate(() => new Promise((done, fail) => {
        const body = document.querySelector(".page-body");
        const end = Math.min(100, body.scrollHeight - body.clientHeight);
        if (end <= 0) return fail(new Error("the binder has nothing to scroll"));
        let start;
        const glide = (now) => {
          const k = Math.min(1, (now - (start ??= now)) / 2000);
          body.scrollTop = end * k * k * (3 - 2 * k); // eased in and out
          if (k < 1) requestAnimationFrame(glide);
          else done();
        };
        requestAnimationFrame(glide);
      }));
    },
  },
};
