import { AbsoluteFill, Audio, interpolate, OffthreadVideo, Sequence, staticFile, useCurrentFrame } from "remotion";
import storyboard from "../storyboard.json";
import { Caption } from "./Caption";
import { EndCard } from "./EndCard";
import { Slate } from "./Slate";
import { timeline } from "./timeline.mjs";

const t = timeline(storyboard);
const XFADE = 12; // a section fades in over this many frames, on top of the shot before it
const SFX_LEAD = 6; // audio.mjs records 100 ms of silence before it fires each effect
const by = Object.fromEntries(storyboard.takes.map((k) => [k.name, k.by]));
const takePath = (take: string) => (by[take] === "trailer" ? `trailer/${take}.mp4` : `${take}.mp4`);

// Fades its children in over XFADE frames when `fade`; a hard cut otherwise.
const Fade = ({ fade, children }: { fade: boolean; children: React.ReactNode }) => {
  const frame = useCurrentFrame();
  const opacity = fade ? interpolate(frame, [0, XFADE], [0, 1], { extrapolateRight: "clamp" }) : 1;
  return <AbsoluteFill style={{ opacity }}>{children}</AbsoluteFill>;
};

export const Cut = ({ footage }: { footage: boolean }) => (
  <AbsoluteFill style={{ background: "#000" }}>
    {t.shots.map((s, i) => {
      const changes = (j: number) => j > 0 && j < t.shots.length && t.shots[j - 1].section !== t.shots[j].section;
      // The next section fades in over this shot's last frame(s), so it stays mounted that much longer.
      const tail = changes(i + 1) ? XFADE : 0;
      return (
        <Sequence key={i} from={s.startFrame} durationInFrames={s.durationInFrames + tail}>
          <Fade fade={changes(i)}>
            {footage ? <OffthreadVideo src={staticFile(takePath(s.take))} startFrom={Math.round(s.from * t.fps)} muted /> : <Slate take={s.take} section={s.section} />}
          </Fade>
          {s.caption && (
            <Sequence durationInFrames={s.durationInFrames}>
              <Caption text={s.caption} />
            </Sequence>
          )}
        </Sequence>
      );
    })}
    <Sequence from={t.close.startFrame} durationInFrames={t.close.durationInFrames}>
      <EndCard close={t.close as typeof storyboard.close} />
    </Sequence>
    {footage && t.music.map((m, i) => (
      <Sequence key={`m${i}`} from={m.startFrame} durationInFrames={m.durationInFrames}>
        <Audio src={staticFile(`trailer/audio/music-${m.track}.wav`)} volume={(f) => interpolate(f, [0, 30, m.durationInFrames - 30, m.durationInFrames], [0, 1, 1, 0], { extrapolateLeft: "clamp", extrapolateRight: "clamp" })} />
      </Sequence>
    ))}
    {footage && t.sfx.map((x, i) => (
      <Sequence key={`s${i}`} from={x.startFrame} durationInFrames={180}>
        <Audio src={staticFile(`trailer/audio/sfx-${x.name}.wav`)} startFrom={SFX_LEAD} />
      </Sequence>
    ))}
  </AbsoluteFill>
);
