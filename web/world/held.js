// Two held directions that cross (north and east) step in turn, so the hero goes
// diagonally. Imports nothing: node runs its test (held.test.mjs).
const axis = (d) => (d === "n" || d === "s" ? "z" : "x");

// `dirs`: the held directions, newest last; `last`: the direction of the last step taken.
// Returns [what to step next, what to try if that way is shut].
export function nextDirs(dirs, last) {
  const a = dirs[dirs.length - 1];
  if (!a) return [];
  const b = dirs.findLast((d) => axis(d) !== axis(a));
  if (!b) return [a];
  return last && axis(last) === axis(a) ? [b, a] : [a, b];
}
