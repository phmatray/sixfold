import { editSave, expect, test, frames, loaded, menuItem, readSave, title, type Page } from "./helpers";

// Authored camera shots (#253) are played by @theatre/core, vendored as one ESM file behind the importmap.
test("@theatre/core imports from the game's own vendored file", async ({ page }) => {
  await page.goto("/");
  const api = await page.evaluate(async () => {
    const core: any = await import("@theatre/core" as string);
    const project = core.getProject("sixfold-import-check");
    return { getProject: typeof core.getProject, name: project.address.projectId };
  });
  expect(api).toEqual({ getProject: "function", name: "sixfold-import-check" });
});

// Cinderwick's reveal (#262): the first authored shot, played on the first entry.
type Cam = { angle: string; pitch: number; shot: boolean; target: [x: number, z: number] | null };
const stats = (page: Page) => page.evaluate(() => (document.querySelector(".world-host") as any).sixfoldStats());
const warpTo = (page: Page, map: string, x: number, z: number) =>
  page.evaluate(([m, x, z]) => (document.querySelector(".world-host") as any).sixfoldWarp(m, x, z, "n"), [map, x, z] as const);
const intoCinderwick = (page: Page) => warpTo(page, "cinderwick", 25, 30);
const revealed = async (page: Page) => (await readSave(page)).progress?.[0]?.split(",").includes("f:reveal_cinderwick");

/** Every drawn frame's camera from here on, in `window.__cam`. */
const record = (page: Page) =>
  page.evaluate(() => {
    const log: Cam[] = ((window as any).__cam = []);
    const tick = () => {
      log.push((document.querySelector(".world-host") as any).sixfoldStats().camera);
      requestAnimationFrame(tick);
    };
    requestAnimationFrame(tick);
  });

/** A new player in the world, then every drawn frame's camera is recorded into `window.__cam`. */
async function intoWorld(page: Page, query = "") {
  page.on("dialog", (d) => d.accept());
  await title(page);
  if (query) {
    await page.goto("/" + query);
    await expect(page.getByRole("navigation", { name: "Main menu" })).toBeVisible({ timeout: 30_000 });
  }
  await menuItem(page, "Learn to play").click();
  await page.getByRole("button", { name: "Skip the lesson" }).click();
  await menuItem(page, "Continue").click();
  await loaded(page);
  const skip = page.getByRole("button", { name: /^Skip/ });
  await expect(skip).toBeVisible();
  await page.waitForTimeout(450); // a scene ignores a skip in its first 400 ms
  await page.keyboard.press("Escape");
  await expect(skip).toBeHidden();
  await record(page);
}
const log = (page: Page): Promise<Cam[]> => page.evaluate(() => (window as any).__cam);
/** Motion on (the suite's default is reduced); the world hears the change on a frame. */
async function withMotion(page: Page) {
  await page.emulateMedia({ reducedMotion: "no-preference" });
  await frames(page);
}

const backFramesOf = (c: Cam[]) => c.length - 1 - c.map((x) => x.shot).lastIndexOf(true);

test("the first entry to Cinderwick plays the reveal shot, hands back with no jump, and a second plays nothing", async ({ page }) => {
  await intoWorld(page);
  await withMotion(page);
  await intoCinderwick(page);
  await expect.poll(() => revealed(page), { timeout: 90_000 }).toBe(true);
  await expect.poll(async () => (await stats(page)).camera.shot).toBe(false);
  await expect.poll(async () => Math.round((await stats(page)).camera.pitch), { timeout: 60_000 }).toBe(50); // it eases at the frame rate there is
  await expect.poll(async () => backFramesOf(await log(page)), { timeout: 60_000 }).toBeGreaterThanOrEqual(3); // a short ease rounds to 50 sooner
  const cams = await log(page);
  // The pitch moves through the shot: how many distinct values are drawn depends on the runner's frame rate (a second or
  // two per frame on software GL with two browsers at once, #418), so this asks only that it moved, not for one per frame.
  expect(new Set(cams.filter((c) => c.shot).map((c) => c.pitch.toFixed(2))).size).toBeGreaterThanOrEqual(2); // reduced motion draws one (#123); 2+ means it moved
  expect((await stats(page)).camera.angle).toBe("default");
  // No jump at the hand-back: the first frame after the shot is within a degree of the last frame of it.
  const last = cams.map((c) => c.shot).lastIndexOf(true);
  expect(Math.abs(cams[last + 1].pitch - cams[last].pitch)).toBeLessThan(1);
  // And no cut after it (#332): over the first 3 frames back, none moves the pitch by half the gap to the rest pose.
  const gap = Math.abs(cams[last].pitch - 50);
  for (let i = last + 1; i <= last + 3; i++) expect(Math.abs(cams[i].pitch - cams[i - 1].pitch)).toBeLessThanOrEqual(gap / 2 + 1e-6);
  // A second entry plays nothing.
  await warpTo(page, "overworld", 22, 17);
  await expect.poll(async () => (await stats(page)).area).toBe("overworld");
  await page.evaluate(() => ((window as any).__cam.length = 0));
  await intoCinderwick(page);
  await expect.poll(async () => (await stats(page)).area).toBe("cinderwick");
  await page.waitForTimeout(1500);
  expect((await log(page)).some((c) => c.shot)).toBe(false);
});

// #629: a shot's clock counts drawn frames (0.5 s each at most), so one long frame (a shader compile, a loaded machine)
// no longer jumps past its moves and its end.
test("a long frame on the reveal shot does not cut it short", async ({ page }) => {
  await intoWorld(page);
  await withMotion(page);
  // Hold the main thread once, for longer than the whole 3.5 s shot, on the first frame it is on screen.
  await page.evaluate(() => {
    const tick = () => {
      if (!(document.querySelector(".world-host") as any).sixfoldStats().camera.shot) return void requestAnimationFrame(tick);
      const until = performance.now() + 5000;
      while (performance.now() < until);
    };
    requestAnimationFrame(tick);
  });
  await intoCinderwick(page);
  await expect.poll(() => revealed(page), { timeout: 90_000 }).toBe(true);
  await expect.poll(async () => (await stats(page)).camera.shot).toBe(false);
  expect(new Set((await log(page)).filter((c) => c.shot).map((c) => c.pitch.toFixed(2))).size).toBeGreaterThanOrEqual(3);
});

/** Reduced motion holds a reveal's landmark, not its arrival (#500): every recorded shot frame aims within 3 tiles of one. */
async function heldOnLandmark(page: Page, map: string) {
  const { props } = await (await page.request.get(`/world/maps/${map}.json`)).json();
  const marks: { x: number; z: number }[] = props.filter((p: { landmark?: boolean }) => p.landmark);
  const near = ([x, z]: [number, number]) => marks.some((p) => Math.abs(x - (p.x + 0.5)) <= 3 && Math.abs(z - (p.z + 0.5)) <= 3);
  const aims = (await log(page)).flatMap((c) => (c.target ? [c.target] : []));
  expect(aims.length).toBeGreaterThanOrEqual(1);
  expect(aims.filter((a) => !near(a))).toEqual([]);
}

// The places that reveal themselves on the first entry (#123): map, a tile to warp to, the name on the caption.
const REVEALS: [map: string, x: number, z: number, name: string][] = [
  ["cinderwick", 25, 30, "Cinderwick"],
  ["stormwatch", 25, 8, "Stormwatch"],
  ["rootholm", 49, 11, "Rootholm"],
  ["anvilstead", 25, 33, "Anvilstead"],
  ["gullhaven", 2, 9, "Gullhaven"],
  ["lanternmere", 15, 2, "Lanternmere"],
  ["square", 26, 2, "Brightwell Square"],
];
for (const [map, x, z, name] of REVEALS)
  test(`the first entry to ${map} reveals it under its name, once`, async ({ page }) => {
    await intoWorld(page);
    await warpTo(page, map, x, z);
    await expect(page.locator(".scene-caption")).toHaveText(name, { timeout: 90_000 });
    const flag = async () => (await readSave(page)).progress?.[0]?.split(",").includes(`f:reveal_${map}`);
    await expect.poll(flag, { timeout: 90_000 }).toBe(true);
    // The reveal's shot plays on the first entry: a row whose shot never draws fails here.
    await expect.poll(async () => (await log(page)).filter((c) => c.shot).length, { timeout: 90_000 }).toBeGreaterThanOrEqual(1);
    // Reduced motion (the suite's default): one held framing, no pan.
    expect(new Set((await log(page)).filter((c) => c.shot).map((c) => c.pitch.toFixed(1))).size).toBeLessThanOrEqual(1);
    await heldOnLandmark(page, map);
    await warpTo(page, "overworld", 22, 17);
    await expect.poll(async () => (await stats(page)).area).toBe("overworld");
    await page.evaluate(() => ((window as any).__cam.length = 0));
    await warpTo(page, map, x, z);
    await expect.poll(async () => (await stats(page)).area).toBe(map);
    await page.waitForTimeout(1500);
    expect((await log(page)).some((c) => c.shot)).toBe(false);
  });

// The meadow reveals itself only on a walk in from a road (#389), so it is no REVEALS row: those warp in.
const metMeadow = async (page: Page) => (await readSave(page)).progress?.[0]?.split(",").includes("f:reveal_overworld");
const area = async (page: Page) => (await stats(page)).area;
/** A save past the intro, standing at `at`, loaded from the title. */
async function continueAt(page: Page, at: string) {
  await intoWorld(page);
  await editSave(page, `secs.progress = [(secs.progress?.[0] ?? "") + ",f:intro,f:reveal_square"]; secs.world_at = ["${at}"];`);
  await page.reload();
  await menuItem(page, "Continue").click();
  await loaded(page);
  await record(page); // the reload dropped intoWorld's recorder
}
async function walkTo(page: Page, key: string, map: string) {
  await page.keyboard.down(key);
  await expect.poll(() => area(page), { timeout: 60_000 }).toBe(map);
  await page.keyboard.up(key);
}

test("the first walk into the meadow reveals it under its name, once", async ({ page }) => {
  await continueAt(page, "square,26,1,n");
  await walkTo(page, "ArrowUp", "overworld");
  await expect(page.locator(".scene-caption")).toHaveText("Sixfold Meadow", { timeout: 90_000 });
  await expect.poll(() => metMeadow(page), { timeout: 90_000 }).toBe(true);
  await expect.poll(async () => (await log(page)).filter((c) => c.shot).length, { timeout: 90_000 }).toBeGreaterThanOrEqual(1);
  await heldOnLandmark(page, "overworld");
  await walkTo(page, "ArrowDown", "square");
  await page.evaluate(() => ((window as any).__cam.length = 0));
  await walkTo(page, "ArrowUp", "overworld");
  await page.waitForTimeout(1500);
  expect((await log(page)).some((c) => c.shot)).toBe(false);
});

// 26,35 is where the walk up from the square lands: the very tile a save made on arriving holds.
async function noMeadowReveal(page: Page) {
  await expect.poll(() => area(page)).toBe("overworld");
  await page.waitForTimeout(1500);
  expect((await log(page)).some((c) => c.shot)).toBe(false);
  expect(await metMeadow(page)).toBe(false);
}

test("a new game, and a load onto a road of the meadow, play no reveal", async ({ page }) => {
  await continueAt(page, "overworld,26,35,n"); // the new game before it played `intro` alone
  await noMeadowReveal(page);
});

test("a warp onto a road of the meadow plays no reveal", async ({ page }) => {
  await continueAt(page, "square,26,20,n");
  await warpTo(page, "overworld", 26, 35);
  await noMeadowReveal(page);
});

// Frames stop for 5 s just as the shot file arrives, past its 1.2 s hold; then they resume, each callback in its own
// turn of one real frame, so the recorder runs after the world's loop has drawn (#466).
test("a page that stalls through the shot's hold still shows the reveal", async ({ page }) => {
  await page.addInitScript(() => {
    const raf = window.requestAnimationFrame.bind(window);
    const get = window.fetch.bind(window);
    let until = 0;
    window.requestAnimationFrame = (cb) => {
      const wait = until - Date.now();
      return wait > 0 ? (setTimeout(() => raf(cb), wait), 0) : raf(cb);
    };
    window.fetch = async (input, init) => {
      if (!String(input).includes("world/shots/")) return get(input, init);
      until = Date.now() + 5000;
      const res = await get(input, init);
      await new Promise((r) => setTimeout(r, 500)); // the frame already asked for runs first: the shot is not loaded yet
      return res;
    };
  });
  await intoWorld(page);
  await intoCinderwick(page);
  await expect.poll(() => revealed(page), { timeout: 90_000 }).toBe(true);
  expect((await log(page)).some((c) => c.shot)).toBe(true);
});

test("Escape during the shot ends the scene with the camera back on the hero", async ({ page }) => {
  await intoWorld(page);
  await withMotion(page);
  await intoCinderwick(page);
  await expect.poll(async () => (await stats(page)).camera.shot, { timeout: 60_000 }).toBe(true);
  await page.waitForTimeout(450);
  await page.keyboard.press("Escape");
  await expect.poll(() => revealed(page), { timeout: 30_000 }).toBe(true);
  await expect.poll(async () => (await stats(page)).camera.shot).toBe(false);
  // The ease spans ~12 drawn frames (easeStep caps each step), so wait for frames, not seconds: a starved CI runner draws few.
  await expect.poll(async () => backFramesOf(await log(page)), { timeout: 90_000 }).toBeGreaterThanOrEqual(20);
  await expect.poll(async () => Math.round((await stats(page)).camera.pitch), { timeout: 60_000 }).toBe(50); // 20 quick frames end short of it
});

test("under reduced motion only one framing is shown, then the scene goes on", async ({ page }) => {
  await intoWorld(page);
  await intoCinderwick(page);
  await expect.poll(() => revealed(page), { timeout: 90_000 }).toBe(true);
  const pitches = new Set((await log(page)).filter((c) => c.shot).map((c) => c.pitch.toFixed(1)));
  expect(pitches.size).toBeLessThanOrEqual(1);
});

test("under reduced motion a shot with no hold time holds its end", async ({ page }) => {
  let end: number[] = [];
  await page.route("**/world/shots/reveal_cinderwick.json", async (r) => {
    const state = await (await r.fetch()).json();
    delete state.hold;
    const { trackData, trackIdByPropPath } = state.sheetsById.reveal_cinderwick.sequence.tracksByObject.camera;
    end = ["tx", "tz"].map((p) => trackData[trackIdByPropPath[`["${p}"]`]].keyframes.at(-1).value);
    await r.fulfill({ json: state });
  });
  await intoWorld(page);
  await intoCinderwick(page);
  await expect.poll(() => revealed(page), { timeout: 90_000 }).toBe(true);
  const aims = (await log(page)).flatMap((c) => (c.target ? [c.target] : []));
  expect([...new Set(aims.map(String))]).toEqual([String(end)]);
});

test("a shot file that fails to load logs one warning and the scene goes on", async ({ page }) => {
  const warnings: string[] = [];
  page.on("console", (m) => m.type() === "warning" && /no shot/.test(m.text()) && warnings.push(m.text()));
  await page.route("**/world/shots/*.json", (r) => r.fulfill({ body: "not a shot" }));
  await intoWorld(page);
  await intoCinderwick(page);
  await expect.poll(() => revealed(page), { timeout: 90_000 }).toBe(true);
  expect(warnings).toHaveLength(1);
  const before = (await stats(page)).at;
  await page.keyboard.down("ArrowRight");
  await expect.poll(async () => (await stats(page)).at[0], { timeout: 60_000 }).not.toBe(before[0]); // a step per drawn frame, and a starved runner draws few
  await page.keyboard.up("ArrowRight");
});

// Theatre Studio (AGPL, #269) is for authoring in a debug build only: a release build, even at ?edit&studio, never asks for it.
test("a release build at ?edit&studio never requests Theatre Studio", async ({ page }) => {
  const urls: string[] = [];
  page.on("request", (r) => urls.push(r.url()));
  await intoWorld(page, "?edit&studio");
  await intoCinderwick(page);
  await expect.poll(() => revealed(page), { timeout: 90_000 }).toBe(true);
  expect(urls.filter((u) => /studio|theatre-dev/i.test(new URL(u).pathname))).toEqual([]);
  expect(await page.locator("#theatrejs-studio-root").count()).toBe(0);
});

// The debug hold (#382) is for debug builds too: a release build, even at ?debug, never defines it.
test("a release build at ?debug never defines the shot hold", async ({ page }) => {
  await intoWorld(page, "?debug");
  expect(await page.evaluate(() => typeof (document.querySelector(".world-host") as any).sixfoldShotFrame)).toBe("undefined");
});
