// The camera's shot slot (#253, #382, #401): the one shot on screen (a scene's, or a debug hold's pose) and the
// pose it was last drawn at. Every way a shot ends, a hold's release included, goes through `over`.
export function shotSlot(handOff) {
  let live = null, last = null;
  const slot = {
    pose: () => live?.pose(),
    drawn: (p) => (last = p),
    play: (s) => ((live = s), (last = null)),
    hold: (pose) => (pose ? ((live = { held: true, pose: () => pose }), (last = null)) : live?.held && slot.over(live)),
    // Live means drawn as a shot: a shot still loading has no pose yet, so the hero's framing is not reported as one (#432).
    isLive: () => !!live?.pose(),
    // The usual framing takes over from where `s` stopped; a no-op unless `s` is still the live one.
    over: (s) => {
      if (live !== s) return;
      live = null;
      if (last) handOff(last);
    },
  };
  return slot;
}
