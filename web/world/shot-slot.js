// The camera's shot slot (#253, #382, #401): the one shot on screen (a scene's, or a debug hold's pose) and the
// pose it was last drawn at. Every way a shot ends, a hold's release included, goes through `over`.
// `play(s)` resolves when the scene may go on: a shot's own end (`s.done`) also waits for a frame that drew it, so a
// slow or stalled page never ends a shot nobody saw (#466). One that will never have a pose (it failed to load) or
// that leaves the slot first (skipped, replaced by a hold) is not waited for.
export function shotSlot(handOff) {
  let live = null, last = null, seen = () => {};
  const slot = {
    pose: () => live?.pose(),
    drawn: (p) => ((last = p), seen()),
    play: (s) => {
      seen();
      (live = s), (last = null);
      const drawn = new Promise((r) => (seen = r));
      return s.done.then(() => s.pose() && drawn);
    },
    hold: (pose) => (pose ? (seen(), (live = { held: true, pose: () => pose }), (last = null)) : live?.held && slot.over(live)),
    // Live means drawn as a shot: a shot still loading has no pose yet, so the hero's framing is not reported as one (#432).
    isLive: () => !!live?.pose(),
    // The usual framing takes over from where `s` stopped; a no-op unless `s` is still the live one.
    over: (s) => {
      if (live !== s) return;
      live = null;
      seen();
      if (last) handOff(last);
    },
  };
  return slot;
}
