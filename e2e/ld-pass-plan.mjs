// The spots of the whole-world level-design overlay pass (#366): every outdoor map's arrivals, by day and by night,
// at both viewports. Pure: no Playwright, so `node --test e2e/ld-pass-plan.test.mjs` runs in CI.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { edgeTile } from "../web/world/ld.js";

export const HOURS = ["12:00", "22:00"];
export const VIEWPORTS = ["1440x900", "390x844"];
const INTO = { n: "s", s: "n", e: "w", w: "e" }; // an arrival faces away from its edge
const readMap = (dir, id) => JSON.parse(readFileSync(join(dir, "maps", `${id}.json`)));

// `dir` is web/world/. The outdoor maps are atlas.json's: maps no longer carry `level_design` (#272).
export const outdoorMaps = (dir) => JSON.parse(readFileSync(join(dir, "atlas.json"))).maps.map((m) => m.id).sort();

// The spawn, then the landing tile (the middle of its span) of each exit, facing into the map.
export const arrivals = (m) => [
  { what: "spawn", x: m.spawn.x, z: m.spawn.z, facing: m.spawn.facing ?? "s" },
  ...(m.exits ?? []).map((e) => {
    const [x, z] = edgeTile(m, e.side, (e.span[0] + e.span[1]) >> 1);
    return { what: `exit-${e.side}-${e.to}`, x, z, facing: INTO[e.side] };
  }),
];

export const plan = (dir) => outdoorMaps(dir).flatMap((map) =>
  arrivals(readMap(dir, map)).flatMap((a, i) => HOURS.flatMap((hour) => VIEWPORTS.map((viewport) => {
    const stem = `${map}-${i}-${hour.replace(":", "")}-${viewport}`; // no colon in a file name
    return { map, i, ...a, hour, viewport, ld: `${stem}-ld.jpg`, clean: `${stem}-clean.jpg` };
  }))));
