// Day and night (WORLD_DESIGN §7.2). The clock is the engine's (meta/src/clock.rs:
// dawn 05:00, day 08:00, dusk 18:00, night 21:00); world.js runs it, a game minute
// per real second, and this module turns a minute into light. By day a map wears its
// own `light` block; dawn, dusk and night are derived from it (a map may override any
// of them with `light_dawn` / `light_dusk` / `light_night`, the same shape as `light`).
// Phases cross-fade over 20 game minutes, 20 s (at once with reduced motion).
//
// Night is moonlight, not darkness: a cool moon from the camera's side and a blue
// sky fill keep paths, edges and people readable; fog takes the sky's colour; `glow`
// parts (lamps, kilns, crystals) and window `glass` light up warm. Only the hero's
// lantern and the LIVE nearest street lamps are real point lights (WORLD_DESIGN P1:
// six at most), a fixed set per map so no shader ever recompiles at dusk; every
// other lamp is emissive, with a halo and a pool of light on the ground.
// Indoors only the window light's colour follows the clock. A `dark` map (a cave)
// has no sun at any hour: the hero's lantern is the light.
import * as THREE from "three";
import { glowTex } from "./actors.js";

export const DAY = 1440;
const START = { dawn: 300, day: 480, dusk: 1080, night: 1260 };
const ORDER = ["dawn", "day", "dusk", "night"];
const FADE = 20; // game minutes
const LIVE = 3; // street lamps with a real light, besides the hero's lantern
// How much of the lantern's 2.6 (times `lamps`) is taken off by full night, so the lit ground doesn't show as a patch through
// the hero dither (#462). Only past dusk's `night` (0.35): dawn, day and dusk are as they were.
const LANTERN_NIGHT_CUT = 1.3;
export const phaseOf = (minute) => {
  const m = ((minute % DAY) + DAY) % DAY;
  return m < START.dawn || m >= START.night ? "night" : m < START.day ? "dawn" : m < START.dusk ? "day" : "dusk";
};

const C = (c) => new THREE.Color(c);
const mix = (a, b, t) => C(a).lerp(C(b), t);
const WARM = C("#ffc46e"); // a lit window
const DARK_PANE = C("#1f2c4c"); // a window seen from inside at night
const LIT_FADE = 2; // seconds a house's windows take to light or go dark at their own hour (`lit`, #114)

// A `light` block (or part of one) over a preset.
function over(p, L) {
  if (!L) return p;
  const q = { ...p };
  if (L.sun?.color) q.sun = C(L.sun.color);
  if (L.sun?.intensity !== undefined) q.sunI = L.sun.intensity;
  if (L.sun?.fromHero) q.from = new THREE.Vector3(...L.sun.fromHero);
  if (L.hemisphere?.sky) q.sky = C(L.hemisphere.sky);
  if (L.hemisphere?.ground) q.ground = C(L.hemisphere.ground);
  if (L.hemisphere?.intensity !== undefined) q.hemiI = L.hemisphere.intensity;
  if (L.background) q.bg = C(L.background);
  if (L.fog) (q.near = L.fog.near), (q.far = L.fog.far);
  for (const k of ["exposure", "saturation", "contrast"]) if (L.grade?.[k] !== undefined) q[k] = L.grade[k];
  return q;
}

// The four looks of a map.
function presets(map) {
  const L = map.light;
  // The grade (#225, look.js; nothing on the "off" tier), tuned by eye on a real GPU against the plain frame: a little
  // more exposure for what the tone mapping and AO take, a hair less saturation (the composed frame reads ~20% more
  // colourful at 0), a touch of contrast; night a shade brighter and cooler. Bloom rises toward night (only what shines
  // over 1.0 blooms: lamps, lit panes and fireflies on High). A map's `light.grade` sets the day's, which the phases follow.
  const day = over({ lamps: 0, glow: 0, glass: 0, night: 0, near: 60, far: 90, exposure: 1.1, saturation: -0.05, contrast: 0.03, bloom: 0.3 }, L);
  if (L.indoor) {
    // The window light only: warm at dawn and dusk, moonlit at night; panes go dark.
    const tint = (c, k, i, glass = 0) => ({ ...day, sun: mix(day.sun, c, k), sunI: day.sunI * i, glass });
    return { day, dawn: tint("#ffc8a0", 0.6, 0.85), dusk: tint("#ff9e6b", 0.6, 0.8, 0.5), night: { ...tint("#7f95e0", 0.85, 0.55, 1), bloom: 0.6 } };
  }
  if (map.dark) {
    const cave = { ...day, sunI: 0, sky: C("#3b3a52"), ground: C("#0d0b12"), hemiI: 0.55, bg: C("#07060b"), near: 7, far: 20, lamps: 1, glow: 1, glass: 1, night: 0.6, bloom: 1 };
    return { day: cave, dawn: cave, dusk: cave, night: cave };
  }
  // Dawn is cool and rosy (dusk is the warm one): a pink sun low in the east, lilac shadows.
  const dawn = { ...day, sun: C("#ffbfae"), sunI: day.sunI * 0.62, from: new THREE.Vector3(14, 8, 4),
    sky: mix(day.sky, "#d9c4ee", 0.65), ground: mix(day.ground, "#5a4a78", 0.5), hemiI: day.hemiI * 0.8,
    bg: mix(day.bg, "#e8c6d8", 0.72), near: day.near * 0.9, far: day.far * 0.95, lamps: 0.2, glow: 0.3, glass: 0.25, night: 0.15, bloom: 0.45 };
  const dusk = { ...day, sun: C("#ff9e6b"), sunI: day.sunI * 0.6, from: new THREE.Vector3(-14, 7, 4),
    sky: mix(day.sky, "#ffae8c", 0.55), ground: mix(day.ground, "#4a2f4c", 0.45), hemiI: day.hemiI * 0.78,
    bg: mix(day.bg, "#e59a7a", 0.75), near: day.near * 0.85, far: day.far * 0.9, lamps: 0.6, glow: 0.75, glass: 0.7, night: 0.35, bloom: 0.6 };
  // The moon shines from the camera's side, so faces turned to the player stay lit.
  const night = { ...day, sun: C("#a9bcff"), sunI: day.sunI * 0.45, from: new THREE.Vector3(-7, 18, 10),
    sky: C("#6f83c4"), ground: C("#232a47"), hemiI: day.hemiI * 0.74,
    bg: C("#1b2236"), near: 13, far: 33, lamps: 1, glow: 1, glass: 1, night: 1, exposure: day.exposure * 1.1, saturation: day.saturation - 0.05, bloom: 1 };
  return { day, dawn: over(dawn, map.light_dawn), dusk: over(dusk, map.light_dusk), night: over(night, map.light_night) };
}

function lerp(out, a, b, t) {
  for (const k of ["sun", "sky", "ground", "bg"]) out[k].lerpColors(a[k], b[k], t);
  out.from.lerpVectors(a.from, b.from, t);
  for (const k of ["sunI", "hemiI", "near", "far", "lamps", "glow", "glass", "night", "exposure", "saturation", "contrast", "bloom"]) out[k] = a[k] + (b[k] - a[k]) * t;
}

// A material's own colour, noted before the light first changes it. A cloned material copies `userData` through
// JSON, which leaves the noted Color a bare hex number: read it back as one, or the emissive goes NaN and the
// bloom spreads it over the whole frame (#338).
const baseOf = (m) => new THREE.Color(m.userData.base ?? m.color);

// The light of a built map `w` (build.js), added to its root. `update(minute, hero)`
// each frame; it returns the current look for world.js (background, fog, sun direction).
const BOLT = new THREE.Color("#c9d6ff");
export function daylight(w, reduced) {
  const P = presets(w.map);
  const indoor = !!w.map.light.indoor, dark = !!w.map.dark, storm = !!w.map.lightning && !indoor;
  let bolt = 6 + Math.random() * 10, strike = null;
  const cur = { ...P.day, sun: C(0), sky: C(0), ground: C(0), bg: C(0), from: new THREE.Vector3() };
  const alt = { ...P.day, sun: C(0), sky: C(0), ground: C(0), bg: C(0), from: new THREE.Vector3() };
  const root = w.root;

  // The hero's lantern (outdoors and in caves), and a fixed few for the nearest lamps.
  const low = w.lamps.filter((p) => p.y < 3.2);
  const lantern = indoor ? null : new THREE.PointLight("#ffc98a", 0, dark ? 10 : 7, 1.5);
  const pool = indoor ? [] : low.slice(0, LIVE).map(() => new THREE.PointLight("#ffbf73", 0, 8.5, 1.4));
  for (const l of [lantern, ...pool]) if (l) (l.layers.enableAll(), root.add(l));

  // Every lamp glows on its own: a halo, and (low ones) light pooled on the ground.
  const halos = w.lamps.map((p) => {
    const s = new THREE.Sprite(new THREE.SpriteMaterial({ map: glowTex, color: "#ffd59a", transparent: true, opacity: 0, blending: THREE.AdditiveBlending, depthWrite: false }));
    s.position.copy(p);
    s.scale.setScalar(1.1);
    s.visible = false;
    root.add(s);
    return s;
  });
  let pools = null;
  if (low.length && !indoor) {
    const mat = new THREE.MeshBasicMaterial({ map: glowTex, color: "#ffb35c", transparent: true, opacity: 0, blending: THREE.AdditiveBlending, depthWrite: false,
      polygonOffset: true, polygonOffsetFactor: -3, polygonOffsetUnits: -3 });
    pools = new THREE.InstancedMesh(new THREE.PlaneGeometry(5, 5).rotateX(-Math.PI / 2), mat, low.length);
    low.forEach((p, i) => pools.setMatrixAt(i, new THREE.Matrix4().makeTranslation(p.x, w.floorAt(Math.floor(p.x), Math.floor(p.z)) + 0.03, p.z)));
    pools.visible = false;
    root.add(pools);
  }

  // Glimmers (build.js): a smaller tinted halo and a soft pool each, shown while their `on` holds, after dusk.
  const glim = w.glimmers ?? [];
  // One point cloud per halo size (a few draws, not one sprite each); a glimmer that is off is black (additive: unseen).
  // Points scale without the field of view, so a halo of `size` metres is about size / tan(fov / 2) points.
  const glimClouds = [...new Set(glim.map((g) => g.size))].map((size) => {
    const mine = glim.filter((g) => g.size === size), geo = new THREE.BufferGeometry();
    // Lifted a little, so the floor doesn't cut a low halo (on the water) flat.
    geo.setAttribute("position", new THREE.Float32BufferAttribute(mine.flatMap((g) => [g.at.x, g.at.y + size * 0.35, g.at.z]), 3));
    geo.setAttribute("color", new THREE.Float32BufferAttribute(new Float32Array(mine.length * 3), 3));
    const pts = new THREE.Points(geo, new THREE.PointsMaterial({ map: glowTex, size: size * 2.5, vertexColors: true, transparent: true, opacity: 0,
      blending: THREE.AdditiveBlending, depthWrite: false }));
    pts.frustumCulled = false;
    root.add(pts);
    return { pts, mine, cols: mine.map((g) => new THREE.Color(g.color)), shown: mine.map(() => null) };
  });
  let glimPools = null;
  if (glim.length && !indoor) {
    const mat = new THREE.MeshBasicMaterial({ map: glowTex, transparent: true, opacity: 0, blending: THREE.AdditiveBlending, depthWrite: false,
      polygonOffset: true, polygonOffsetFactor: -3, polygonOffsetUnits: -3 });
    glimPools = new THREE.InstancedMesh(new THREE.PlaneGeometry(1, 1).rotateX(-Math.PI / 2), mat, glim.length);
    glim.forEach((g, i) => glimPools.setColorAt(i, new THREE.Color(g.color)));
    glimPools.visible = false;
    root.add(glimPools);
  }
  const glimShown = glim.map(() => null);

  // Materials that light up: `glow` parts and window `glass` (models and instances alike).
  // Coloured glassware (`glass_teal`, `glass_amber` …: racks, cullet, the kiln's
  // wares) keeps its colour and catches the light softly after dark.
  const glows = new Set(), glass = new Set(), ware = new Set(), crystals = new Set(w.waymarks.flatMap((m) => m.mats));
  const own = new Set(); // the panes of a house with its own hours (`lit`, build.js): lit by its level, not the phase's
  root.traverse((o) => {
    if (!o.isMesh || !o.material?.name) return;
    const m = o.material;
    if (crystals.has(m)) return;
    if (m.userData.litBy) own.add(m);
    else if (/glow|lantern_glass/i.test(m.name)) glows.add(m);
    else if (/glass_(teal|green|rose|amber|blue)/i.test(m.name)) ware.add(m);
    else if (/glass_crust/i.test(m.name)) return;
    else if (/glass/i.test(m.name)) glass.add(m);
    m.userData.base = baseOf(m);
  });
  for (const m of crystals) m.userData.base = baseOf(m);

  let lastKey = "", pick = 0, near = [], litDirty = true, boost = 1;
  const tmp = new THREE.Color();
  return {
    // The real point lights, read-only (the debug overlay draws them): the hero's lantern and the nearest lamps'.
    lantern,
    lamps: pool,
    // The light at `minute` around the hero at (hx, hz); `dt` in real seconds.
    update(minute, hx, hz, dt) {
      const p = phaseOf(minute), prev = ORDER[(ORDER.indexOf(p) + 3) % 4];
      const since = (((minute - START[p]) % DAY) + DAY) % DAY;
      const k = reduced ? 1 : Math.min(1, since / FADE);
      lerp(cur, P[prev], P[p], k * k * (3 - 2 * k));
      // In a biome transition band (#118) the look leans toward the next map's at this hour, up to 35% at the edge.
      const lean = w.lean?.(hx, hz);
      if (lean) {
        const N = (lean.band.looks ??= presets(lean.band.next));
        lerp(alt, N[prev], N[p], k * k * (3 - 2 * k));
        lerp(cur, cur, alt, 0.35 * lean.k);
      }

      w.sun.color.copy(cur.sun);
      w.sun.intensity = cur.sunI;
      w.hemi.color.copy(cur.sky);
      w.hemi.groundColor.copy(cur.ground);
      w.hemi.intensity = cur.hemiI;
      // Storm country at night: far lightning, a short double flash every 20-40 s
      // (`w.flash` 0..1 also lets the Rodspire's tip arc). Off with reduced motion.
      w.flash = 0;
      if (storm && !reduced && cur.night > 0.5) {
        if ((bolt -= dt) <= 0) (bolt = 20 + Math.random() * 20), (strike = 0);
        if (strike !== null) {
          strike += dt;
          w.flash = strike < 0.12 ? 1 : strike >= 0.2 && strike < 0.28 ? 0.6 : 0;
          if (strike > 0.3) strike = null;
        }
        w.hemi.intensity += w.flash * 2.4 * cur.night;
      }

      // Materials only when the look moved (a fade, a waymark lit) or something asked.
      const key = `${cur.glow.toFixed(3)}|${cur.glass.toFixed(3)}|${w.waymarks.map((m) => `${m.lit}${m.flash.toFixed(2)}`).join()}`;
      if (key !== lastKey || w.lightDirty) {
        lastKey = key;
        w.lightDirty = false;
        // On High (world.js sets `glowBoost`) lamps and lit panes shine past 1.0, ×2.5 at full glow, so they and only they bloom.
        boost = w.glowBoost ? 1 + 1.5 * cur.glow : 1;
        for (const m of glows) m.emissive?.copy(m.userData.base).multiplyScalar((0.55 + 0.8 * cur.glow) * boost);
        for (const m of glass) {
          if (indoor) m.color.lerpColors(m.userData.base, DARK_PANE, cur.glass * 0.85), m.emissive?.setScalar(0);
          else m.color.lerpColors(m.userData.base, WARM, cur.glass * 0.9), m.emissive?.copy(WARM).multiplyScalar(0.95 * cur.glass * boost);
        }
        for (const m of ware) m.emissive?.copy(m.userData.base).multiplyScalar(0.12 + 0.4 * cur.glow);
        litDirty = true;
        for (const wm of w.waymarks)
          for (const m of wm.mats) {
            const on = wm.lit ? 1 : 0;
            m.color.copy(m.userData.base).multiplyScalar(0.45 + 0.55 * on);
            m.emissive?.copy(m.userData.base).multiplyScalar(0.1 + on * (0.6 + 0.8 * cur.glow) + wm.flash * 2.2);
          }
      }

      // A house with its own hours (#114): its panes cross-fade over LIT_FADE s as its `lit` turns (a cut with reduced motion).
      for (const p of w.lit ?? []) {
        const want = p.litWant ?? 0, was = p.litLevel;
        p.litLevel = was === undefined || reduced ? want : was + Math.sign(want - was) * Math.min(Math.abs(want - was), dt / LIT_FADE);
        if (p.litLevel !== was) litDirty = true;
      }
      if (litDirty && own.size) {
        litDirty = false;
        for (const m of own) {
          const k = (m.userData.litBy.litLevel ?? 0) * cur.glass; // a lamp lit before dusk doesn't show in daylight
          if (/glow/i.test(m.name)) m.emissive?.copy(m.userData.base).multiplyScalar((0.1 + 1.25 * k) * boost);
          else m.color.lerpColors(m.userData.base, WARM, k * 0.9), m.emissive?.copy(WARM).multiplyScalar(0.95 * k * boost);
        }
      }

      // Halos and light pools by every lamp; real light on the nearest few.
      const on = cur.lamps > 0.01;
      for (const h of halos) (h.visible = on), (h.material.opacity = 0.85 * cur.glow);
      if (pools) (pools.visible = on), (pools.material.opacity = 0.42 * cur.lamps);
      for (const c of glimClouds) {
        c.pts.material.opacity = on ? 0.9 * cur.glow : 0;
        const col = c.pts.geometry.attributes.color;
        c.mine.forEach((g, i) => {
          const show = on && g.on;
          if (c.shown[i] === show) return;
          c.shown[i] = show;
          col.setXYZ(i, show ? c.cols[i].r : 0, show ? c.cols[i].g : 0, show ? c.cols[i].b : 0);
          col.needsUpdate = true;
        });
      }
      glim.forEach((g, i) => {
        const show = on && g.on;
        if (glimPools && glimShown[i] !== show) {
          glimShown[i] = show;
          const s = show ? g.pool : 0;
          glimPools.setMatrixAt(i, new THREE.Matrix4().makeScale(s, 1, s).setPosition(g.at.x, w.floorAt(Math.floor(g.at.x), Math.floor(g.at.z)) + 0.035, g.at.z));
          glimPools.instanceMatrix.needsUpdate = true;
        }
      });
      if (glimPools) (glimPools.visible = on), (glimPools.material.opacity = 0.5 * cur.lamps);
      if (lantern) {
        // Held high and a little forward, so it lights the ground round the hero, not its hair.
        lantern.intensity = dark ? 9 : cur.lamps * (2.6 - LANTERN_NIGHT_CUT * Math.max(0, cur.night - 0.35) / 0.65);
        lantern.position.set(hx, w.floorAt(Math.floor(hx), Math.floor(hz)) + 2.6, hz + 0.7);
      }
      if (pool.length) {
        if ((pick -= dt) <= 0 || !on) {
          pick = 0.25;
          near = low.map((q) => [q, (q.x - hx) ** 2 + (q.z - hz) ** 2]).sort((a, b) => a[1] - b[1]);
        }
        // A lamp about to lose its light to a nearer one is already faded out: no pop.
        const edge = near[LIVE] ? Math.sqrt(near[LIVE][1]) : Infinity;
        pool.forEach((l, i) => {
          const n = near[i];
          if (!n) return void (l.intensity = 0);
          l.position.copy(n[0]);
          const fade = Math.min(1, (edge - Math.sqrt(n[1])) / 2.5);
          l.intensity = on ? 7 * cur.lamps * fade : 0;
        });
      }
      return { bg: cur.bg, near: cur.near, far: cur.far, from: cur.from, night: cur.night, phase: p, glow: cur.glow,
        exposure: cur.exposure, saturation: cur.saturation, contrast: cur.contrast, bloom: cur.bloom, color: tmp.copy(cur.bg).lerp(BOLT, (w.flash ?? 0) * 0.3) };
    },
  };
}
