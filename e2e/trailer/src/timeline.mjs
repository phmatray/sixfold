// The storyboard in frames. Pure JS, no imports, so `node --test` runs it and Remotion reads it.
// Start frames are rounded from cumulative seconds, so rounding never drifts.
/** @param {typeof import("../storyboard.json")} sb */
export function timeline(sb) {
  const { fps } = sb;
  const f = (s) => Math.round(s * fps);
  const total = f(sb.seconds);
  let at = 0;
  const shots = sb.shots.map((s) => {
    const startFrame = f(at);
    at += s.seconds;
    return { take: s.take, from: s.from, startFrame, durationInFrames: f(at) - startFrame, section: s.section, caption: s.caption };
  });
  const startFrame = f(at);
  const close = { ...sb.close, startFrame, durationInFrames: f(at + sb.close.seconds) - startFrame };
  if (close.startFrame + close.durationInFrames !== total) {
    throw new Error(`the cut is ${close.startFrame + close.durationInFrames} frames, want ${total}`);
  }
  const music = sb.music.map((m, i) => {
    const s = f(m.at);
    return { track: m.track, startFrame: s, durationInFrames: (i + 1 < sb.music.length ? f(sb.music[i + 1].at) : total) - s };
  });
  const sfx = sb.sfx.map((x) => ({ name: x.name, startFrame: f(x.at) }));
  return { fps, durationInFrames: total, shots, close, music, sfx };
}
