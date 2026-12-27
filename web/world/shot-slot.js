// The camera's shot slot (#253, #382, #401): the one shot on screen (a scene's, or a debug hold's pose) and the
// pose it was last drawn at. Every way a shot ends, a hold's release included, goes through `over`.
// `play(s, hold)` resolves when the scene may go on: a shot's own end (`s.done`) also waits until it has been on screen
// for `hold` ms since the first frame that drew it (#466), so a slow or stalled page never ends a shot nobody saw.
// The wait is always a timer, so every callback of that first frame still finds the shot live. One that will never
// have a pose (it failed to load) or that leaves the slot first (skipped, replaced by a hold) is not waited for.
export function shotSlot(handOff) {
  let live = null, last = null, draw = () => {}, free = () => {};
  const drop = () => (free(), (draw = free = () => {}));
  const slot = {
    pose: () => live?.pose(),
    drawn: (p) => ((last = p), draw()),
    play: (s, hold = 0) => {
      drop();
      (live = s), (last = null);
      const shown = new Promise((r) => {
        let timer;
        (free = r), (draw = () => (timer ??= setTimeout(r, hold)));
      });
      return s.done.then(() => s.pose() && shown);
    },
    hold: (pose) => (pose ? (drop(), (live = { held: true, pose: () => pose }), (last = null)) : live?.held && slot.over(live)),
    // Live means drawn as a shot: a shot still loading has no pose yet, so the hero's framing is not reported as one (#432).
    isLive: () => !!live?.pose(),
    // The usual framing takes over from where `s` stopped; a no-op unless `s` is still the live one.
    over: (s) => {
      if (live !== s) return;
      live = null;
      drop();
      if (last) handOff(last);
    },
  };
  return slot;
}
