// Pure helpers of the trailer QA (qa.mjs): flash counting and ffmpeg output parsing. No imports.

// Largest number of flashes starting inside any window of `fps` frames. `yavg` is the per-frame mean luma
// (0-255). A transition is a swing of >= 10% of full range between a local high and a local low (found
// by a zigzag over the series); a flash is two opposing transitions, so a window holding n transitions
// holds floor(n / 2) flashes. WCAG 2.3.1 simplified to whole-frame luma: stricter than its area rule.
export function flashes(yavg, fps) {
  const T = 25.5;
  const starts = []; // frame where each transition begins
  let pivot = yavg[0], pivotAt = 0, dir = 0, cand = 0, candAt = 0;
  for (let i = 1; i < yavg.length; i++) {
    const y = yavg[i];
    if (dir === 0) {
      if (Math.abs(y - pivot) >= T) { dir = Math.sign(y - pivot); cand = y; candAt = i; starts.push(pivotAt); }
    } else if ((y - cand) * dir > 0) { cand = y; candAt = i; }
    else if ((cand - y) * dir >= T) { pivotAt = candAt; dir = -dir; cand = y; candAt = i; starts.push(pivotAt); }
  }
  let best = 0;
  for (let a = 0; a < starts.length; a++) {
    let n = 0;
    while (a + n < starts.length && starts[a + n] < starts[a] + fps) n++;
    best = Math.max(best, Math.floor(n / 2));
  }
  return best;
}

const num = (s) => (s === "-inf" ? -Infinity : Number(s));

// ffmpeg's `ebur128=peak=true` summary (stderr) -> { I (LUFS), peak (dBTP) }; NaN where absent.
export function parseEbur128(stderr) {
  const tail = stderr.slice(stderr.lastIndexOf("Summary:"));
  const I = /Integrated loudness:\s*\n\s*I:\s*(-?[\d.]+|-inf)/.exec(tail)?.[1];
  const peak = /True peak:\s*\n\s*Peak:\s*(-?[\d.]+|-inf)/.exec(tail)?.[1];
  return { I: I === undefined ? NaN : num(I), peak: peak === undefined ? NaN : num(peak) };
}

// `metadata=print` output -> the YAVG of each frame.
export function parseYavg(text) {
  return [...text.matchAll(/lavfi\.signalstats\.YAVG=(-?[\d.]+)/g)].map((m) => Number(m[1]));
}
