// The trailer's cut (storyboard.json) held to its rules. check() returns the list of
// problems, empty when the storyboard is valid. Plain ESM, no dependencies.

const SECTIONS = ["hook", "core", "collection", "journey", "close"];
const TEXT = /^[\x20-\x7E·—]*$/;
const PROTECTED = /pok[eé]mon|pikachu|nintendo|game ?freak|creatures inc/i;
const LENGTH = 60;

// The top-level keys of `const <constName> = { … };` in a JS source text.
export function keysOf(src, constName) {
  const start = src.indexOf(`const ${constName} = {`);
  if (start < 0) return [];
  const end = src.indexOf("\n};", start);
  const block = src.slice(start, end < 0 ? undefined : end);
  return [...block.matchAll(/^ {2}([A-Za-z_]\w*)\s*:/gm)].map((m) => m[1]);
}

export function check(sb, { audioSrc, lifeClipsSrc }) {
  const problems = [];
  const bad = (msg) => problems.push(msg);

  if (sb.fps !== 60) bad(`fps is ${sb.fps}, want 60`);
  if (sb.seconds !== LENGTH) bad(`seconds is ${sb.seconds}, want ${LENGTH}`);
  const total = sb.shots.reduce((t, s) => t + s.seconds, 0) + sb.close.seconds;
  // Written so that NaN (a shot with no seconds) fails too: NaN > 1e-9 is false.
  if (!(Math.abs(total - LENGTH) <= 1e-9)) bad(`the shots and the close card add up to ${total} s, want ${LENGTH}`);

  const names = sb.takes.map((t) => t.name);
  for (const n of new Set(names.filter((n, i) => names.indexOf(n) !== i))) bad(`take "${n}" is declared twice`);
  for (const t of sb.takes) {
    if (!["trailer", "life-clips"].includes(t.by)) bad(`take "${t.name}" has by "${t.by}", want trailer or life-clips`);
    if (t.by === "life-clips" && !lifeClipsSrc.includes(`name: "${t.name}"`)) {
      bad(`take "${t.name}" is not a clip in e2e/life-clips.mjs`);
    }
  }
  for (const s of sb.shots) if (!names.includes(s.take)) bad(`a shot uses take "${s.take}", which is not in takes`);
  for (const n of names) if (!sb.shots.some((s) => s.take === n)) bad(`take "${n}" is used by no shot`);

  let last = -1;
  for (const s of sb.shots) {
    const i = SECTIONS.indexOf(s.section);
    if (i < 0) bad(`a shot of take "${s.take}" has section "${s.section}"`);
    else if (i < last) bad(`a shot of take "${s.take}" is in section "${s.section}", after a later section`);
    else last = i;
  }
  for (const sec of SECTIONS) if (!sb.shots.some((s) => s.section === sec)) bad(`no shot in section "${sec}"`);

  const texts = [
    ...sb.shots.filter((s) => s.caption !== undefined).map((s) => s.caption),
    sb.close.title,
    sb.close.badge,
    sb.close.where,
    sb.close.studio,
  ];
  for (const str of texts) {
    if (str.length > 32) bad(`"${str}" is ${str.length} characters, want 32 or fewer`);
    if (!TEXT.test(str)) bad(`"${str}" has characters outside printable ASCII, · and —`);
  }
  if (sb.close.studio !== "Atypical Play") bad(`close.studio is "${sb.close.studio}", want "Atypical Play"`);
  if (sb.close.badge !== "Beta") bad(`close.badge is "${sb.close.badge}", want "Beta"`);

  const tracks = keysOf(audioSrc, "TRACKS");
  const sfx = keysOf(audioSrc, "SFX");
  for (const m of sb.music) {
    if (!tracks.includes(m.track)) bad(`music track "${m.track}" is not in TRACKS in web/audio/audio.js`);
    if (!(m.at >= 0 && m.at < LENGTH)) bad(`music "${m.track}" at ${m.at} is outside [0, ${LENGTH})`);
  }
  for (let i = 1; i < sb.music.length; i++) {
    if (sb.music[i].at < sb.music[i - 1].at) bad(`music is not sorted: "${sb.music[i].track}" at ${sb.music[i].at}`);
  }
  for (const f of sb.sfx) {
    if (!sfx.includes(f.name)) bad(`sfx "${f.name}" is not in SFX in web/audio/audio.js`);
    if (!(f.at >= 0 && f.at < LENGTH)) bad(`sfx "${f.name}" at ${f.at} is outside [0, ${LENGTH})`);
  }

  const text = JSON.stringify(sb);
  const hit = text.match(PROTECTED);
  if (hit) bad(`the storyboard names a protected term: "${hit[0]}"`);

  return problems;
}
