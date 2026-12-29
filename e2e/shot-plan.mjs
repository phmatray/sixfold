// The spots and hours of e2e/world-shots.mjs, one table per region, and its pure helpers. No Playwright here, so node
// can test them against the real maps (e2e/shot-plan.test.mjs, #350).
import { join } from "node:path";
import { fileURLToPath } from "node:url";

export const REGIONS = {
  hub: {
    hours: { day: 12 * 60, night: 22 * 60 },
    spots: [
      { map: "overworld", at: [25, 15], facing: "n", note: "the meadow's heart, the windmill's road" },
      { map: "overworld", at: [38, 6], facing: "n", note: "under the windmill" },
      { map: "square", at: [26, 12], facing: "s", note: "the plaza and its fountain" },
      { map: "square", at: [26, 28], facing: "s", note: "Mill Lane, toward the willows" },
    ],
  },
  ember: {
    hours: { day: 12 * 60, night: 22 * 60 },
    spots: [
      { map: "quarry", at: [16, 40], facing: "n", note: "the south approach, the headframe over the road" },
      { map: "quarry", at: [16, 12], facing: "n", note: "under the headframe" },
      { map: "cinderwick", at: [25, 30], facing: "n", note: "the high road in, the Great Kiln ahead" },
      { map: "cinderwick", at: [25, 15], facing: "n", note: "the kiln plaza" },
      { map: "kilnmouth", at: [20, 27], facing: "n", note: "the rim, the bowl below" },
      { map: "kilnmouth", at: [20, 16], facing: "n", note: "the bowl, the seal stone" },
    ],
  },
  grove: {
    hours: { day: 12 * 60, night: 22 * 60 },
    spots: [
      { map: "rootholm", at: [28, 16], facing: "n", note: "the Moot, under the standing tree" },
      { map: "rootholm", at: [1, 12], facing: "s", note: "the west lane toward the treehouse landmark" },
      { map: "rootholm", at: [26, 18], facing: "w", note: "the new link to the canopy ladder" },
      { map: "elder_ring", at: [22, 23], facing: "n", note: "the ring road, south of the maze" },
      { map: "elder_ring", at: [22, 27], facing: "n", note: "the approach, hedges ahead" },
    ],
  },
  stone: {
    hours: { day: 12 * 60, night: 22 * 60 },
    spots: [
      { map: "undermine", at: [3, 7], facing: "e", note: "the Scree Pass mouth, rails running east" },
      { map: "undermine", at: [29, 9], facing: "n", note: "the crystal bed, the cave's landmark" },
      { map: "screepass", at: [21, 34], facing: "n", note: "the foot of the pass, the cave mouth" },
      { map: "screepass", at: [22, 22], facing: "w", note: "the prospectors' camp" },
      { map: "anvilstead", at: [25, 30], facing: "n", note: "the plaza and its fountain, the headframe beyond" },
      { map: "anvilstead", at: [24, 17], facing: "n", note: "the rail street under the headframe" },
      { map: "bastion", at: [22, 29], facing: "n", note: "the approach to the seal stone" },
      { map: "bastion", at: [19, 12], facing: "n", note: "under the menhir ring" },
    ],
  },
  storm: {
    hours: { day: 12 * 60, night: 22 * 60 },
    spots: [
      { map: "downs", at: [4, 12], facing: "e", note: "the west gate, the chime ring ahead" },
      { map: "downs", at: [40, 10], facing: "n", note: "the clockmaker's workshop, the landmark" },
      { map: "stormwatch", at: [25, 9], facing: "s", note: "the square, the observatory above it" },
      { map: "stormwatch", at: [24, 26], facing: "s", note: "the harbour road and the pier" },
      { map: "rodspire", at: [3, 12], facing: "e", note: "the causeway, the lift tower beyond" },
      { map: "rodspire", at: [20, 9], facing: "n", note: "under the seal stone, Quill's post" },
    ],
  },
  tide: {
    hours: { day: 12 * 60, night: 22 * 60 },
    spots: [
      { map: "seaside", at: [30, 10], facing: "e", note: "the boardwalk, the lighthouse far off" },
      { map: "seaside", at: [44, 10], facing: "n", note: "the lighthouse steps" },
      { map: "gullhaven", at: [33, 9], facing: "s", note: "the quay and the waymark" },
      { map: "gullhaven", at: [27, 13], facing: "s", note: "the harbour: pier, boats, nets" },
      { map: "bellflats", at: [14, 9], facing: "e", note: "the flats and the bell tower" },
      { map: "bellflats", at: [22, 18], facing: "n", note: "the seal stone under the tower" },
    ],
  },
  dream: {
    hours: { night: 22 * 60, day: 12 * 60 },
    spots: [
      { map: "hushlane", at: [9, 9], facing: "w", note: "the stairs up to the wishing tree on its lawn" },
      { map: "hushlane", at: [19, 21], facing: "e", note: "the moonflowers opening toward the old willow" },
      { map: "hushlane", at: [13, 33], facing: "s", note: "the wisteria arch, Lanternmere beyond" },
      { map: "lanternmere", at: [26, 10], facing: "s", note: "the lake road, the lake house on its islet" },
      { map: "lanternmere", at: [27, 9], facing: "n", note: "beside Ruben at his first lamp (28,9 from 21:00), the moths at night" },
      { map: "moonwell", at: [19, 9], facing: "s", note: "the walled garden, the moonwell and the seal stone" },
      { map: "moonwell", at: [31, 12], facing: "w", note: "the east arch, looking across the garden" },
    ],
  },
};

// The spots of one region ("all": every one), each with its region and its number there, so a retake with
// ONLY=<map,map> keeps the file names. An ONLY name with no spot there is an error, not a run with no shot (#581).
export function pick(region, only) {
  const names = region === "all" ? Object.keys(REGIONS) : [region];
  const spots = names.flatMap((name) => {
    if (!Object.hasOwn(REGIONS, name)) throw new Error(`unknown region "${name}": all, ${Object.keys(REGIONS).join(", ")}`);
    return REGIONS[name].spots.map((s, i) => ({ ...s, region: name, i }));
  });
  if (!only) return spots;
  const maps = only.split(",").map((m) => m.trim());
  const unknown = maps.filter((m) => !spots.some((s) => s.map === m));
  if (unknown.length) throw new Error(`ONLY: no spot of ${region} on "${unknown.join('", "')}"`);
  return spots.filter((s) => maps.includes(s.map));
}

// Whether `sixfoldStats()` shows the spot: its map, the hero on its tile facing its way, no authored shot live.
export const onSpot = (stats, s) => stats.area === s.map && String(stats.at) === String([...s.at, s.facing]) && !stats.camera.shot;

export const outPath = (out, spot, hour, device) => join(out, `${spot.map}-${spot.i}-${hour}-${device}.jpg`);

// fileURLToPath, not .pathname: a checkout path with a space stays a space.
export const defaultOut = () => fileURLToPath(new URL("./shots/", import.meta.url));
