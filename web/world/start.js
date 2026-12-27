// Where the hero starts on a map just built: the asked (saved) tile when it is free and has a way out, else the
// map's own `spawn`. A tile can be open ground and still sealed in (an Undermine pocket behind rubble whose flag
// the save lacks, #338). `world` is build.js's: blocked, npcAt, climb, drop, exitAt, warps. Imports nothing.

const SIDES = [[1, 0], [-1, 0], [0, 1], [0, -1]];

export function startTile(world, saved, map) {
  if (!saved || world.blocked(saved.x, saved.z) || world.npcAt(saved.x, saved.z)) return map.spawn;
  // A way out beside (x, z): an edge exit, a door, a lift, a spot whose dialogue warps (a rope down).
  const ropes = [...(map.interactions ?? []), ...(map.npcs ?? [])].filter((i) => JSON.stringify(i.dialogue ?? []).includes('"warp:'));
  const spots = new Set([...(map.lifts ?? []), ...ropes].map((t) => `${t.x},${t.z}`));
  const out = (x, z) =>
    (x === map.spawn.x && z === map.spawn.z) ||
    SIDES.some(([dx, dz]) => world.exitAt(x + dx, z + dz) || world.warps.has(`${x + dx},${z + dz}`) || spots.has(`${x + dx},${z + dz}`));
  const seen = new Set([`${saved.x},${saved.z}`]), queue = [[saved.x, saved.z]];
  for (const [x, z] of queue) {
    if (out(x, z)) return saved;
    for (const [dx, dz] of SIDES) {
      const nx = x + dx, nz = z + dz, k = `${nx},${nz}`;
      // People are walked round in time, so only the map holds a tile shut.
      if (seen.has(k) || world.blocked(nx, nz) || !(world.climb(x, z, nx, nz) || world.drop(x, z, nx, nz))) continue;
      seen.add(k);
      queue.push([nx, nz]);
    }
  }
  return map.spawn;
}
