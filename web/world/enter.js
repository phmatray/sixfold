// Which `on: "enter"` script a map plays on arrival. Imports nothing: node runs
// its test (script.test.mjs).

// A reveal (`reveal_<map>`) introduces the keeper its camera visits; with that keeper
// already beaten (a save older than the reveal), there is nothing left to introduce.
const stale = (s, holds) =>
  s.id?.startsWith("reveal_") &&
  (s.steps ?? []).some((st) => st.do?.some((d) => /^cam:[a-z]/.test(d) && d !== "cam:hero" && holds(`beat:${d.slice(4)}`)));

// The first one that holds (one with `at` tiles: only arriving there; a `walk_in` one: only after walking off a
// neighbour's edge, never on a load or a warp).
export const pickEnterScript = (map, hero, holds, walked = false) =>
  (map.scripts ?? []).find((s) => s.on === "enter" && (!s.at || s.at.some(([x, z]) => x === hero.x && z === hero.z)) && holds(s.if) && (!s.walk_in || walked) && !stale(s, holds));
