// A camera shot authored on a Theatre.js timeline (#253): web/world/shots/<name>.json is a Theatre state whose sheet
// has one object, `camera` (x, y, z: where it stands; tx, ty, tz: what it looks at; fov). The core is vendored
// (web/vendor/theatre) and imported only when a shot first plays, so a game that never plays one never loads it.
import { CUT_HOLD } from "./script.js";

// The most one drawn frame advances a playing shot. Above 2 fps a shot runs on the wall clock; below, it lasts longer
// rather than skip its moves or its end (#629). Not the world's 0.05 s: that would stretch it from 20 fps down.
const MAX_STEP = 0.5; // s
const PROPS = { x: 0, y: 0, z: 0, tx: 0, ty: 0, tz: 0, fov: 40 };
let core = null;
const projects = {};

// Authoring (debug build, ?edit&studio): Theatre Studio drives the project. Its package brings its own copy of the
// core's dataverse, so the vendored core cannot be driven by it (#254); tools/theatre-dev.sh bundles both together
// (git-ignored, AGPL), and web/Trunk.toml serves it as theatre-dev.js under `trunk serve` only. That bundle is the core here.
async function loadStudio() {
  let dev;
  try {
    dev = await import(new URL("theatre-dev.js", document.baseURI).href);
  } catch (e) {
    console.warn("world: no Theatre Studio bundle; run tools/theatre-dev.sh, then restart trunk serve", e);
    return import("@theatre/core"); // the shot still plays, without Studio
  }
  dev.studio.initialize();
  return dev;
}

// playShot(name, { reduced }) -> { pose(), done, finish() }.
// pose(): the camera now ({ x, y, z, tx, ty, tz, fov }), null until the shot has loaded (or when it never will).
// done: resolves when the shot has played out, was finished, or could not load (one warning, then at once).
// finish(): jump to the end now and resolve. Under reduced motion nothing plays: one framing is held for CUT_HOLD, the
// one at the file's top-level `hold` (seconds; a reveal's landmark, #500), or the end when it has none.
export function playShot(name, { reduced = false, studio = false } = {}) {
  let obj = null, seq = null, len = 0, over = false, resolve;
  const done = new Promise((r) => (resolve = r));
  const stop = () => ((over = true), resolve());
  const finish = () => {
    if (seq) seq.position = len;
    stop();
  };
  // The shot's own clock, a tick an animation frame: the first holds the opening pose (its draw may compile shaders for
  // seconds), and the last pose is up for a frame before the shot reports done.
  const run = () => {
    let t = 0, last = null;
    const tick = (now) => {
      if (over) return;
      if (t >= len) return stop();
      if (last !== null) seq.position = t = Math.min(len, t + Math.min((now - last) / 1000, MAX_STEP));
      last = now;
      requestAnimationFrame(tick);
    };
    seq.position = 0;
    requestAnimationFrame(tick);
  };
  (async () => {
    try {
      core ??= studio ? await loadStudio() : await import("@theatre/core");
      const res = await fetch("world/shots/" + name + ".json");
      if (!res.ok) throw new Error("HTTP " + res.status);
      const state = await res.json();
      len = state.sheetsById[name].sequence.length;
      // A project id lives once per page: a shot played again reuses its project.
      const project = (projects[name] ??= core.getProject("sixfold-" + name, { state }));
      await project.ready; // a sequence plays only on a project that is ready
      const sheet = project.sheet(name);
      const o = sheet.object("camera", PROPS);
      seq = sheet.sequence;
      if (over) seq.position = len; // finished while loading: the end is the pose
      else if (reduced) {
        seq.position = state.hold ?? len;
        setTimeout(stop, CUT_HOLD * 1000);
      } else if (studio) seq.play({ range: [0, len] }).then(stop, stop); // Studio drives it: a scrub is not overwritten
      else run();
      obj = o;
    } catch (e) {
      console.warn("world: no shot", name, e);
      stop();
    }
  })();
  return { pose: () => (obj ? { ...obj.value } : null), done, finish };
}
