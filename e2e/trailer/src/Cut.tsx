import { AbsoluteFill, Audio, interpolate, OffthreadVideo, Sequence, staticFile, useCurrentFrame } from "remotion";
import storyboard from "../storyboard.json";
import { Caption } from "./Caption";
import { EndCard } from "./EndCard";
import { Slate } from "./Slate";
import { timeline } from "./timeline.mjs";

const t = timeline(storyboard);
const XFADE = 12; // a section fades in over this many frames, on top of the shot before it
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
      const fade = i > 0 && t.shots[i - 1].section !== s.section;
      const lead = fade ? XFADE : 0;
      return (
        <Sequence key={i} from={s.startFrame - lead} durationInFrames={s.durationInFrames + lead}>
          <Fade fade={fade}>
            {footage ? <OffthreadVideo src={staticFile(takePath(s.take))} startFrom={Math.max(0, Math.round(s.from * t.fps) - lead)} muted /> : <Slate take={s.take} section={s.section} />}
          </Fade>
          {s.caption && (
            <Sequence from={lead} durationInFrames={s.durationInFrames}>
              <Caption text={s.caption} />
            </Sequence>
          )}
        </Sequence>
      );
    })}
    <Sequence from={t.close.startFrame - XFADE} durationInFrames={t.close.durationInFrames + XFADE}>
      <Fade fade>
        <EndCard close={t.close as typeof storyboard.close} />
      </Fade>
    </Sequence>
    {footage && t.music.map((m, i) => (
      <Sequence key={`m${i}`} from={m.startFrame} durationInFrames={m.durationInFrames}>
        <Audio src={staticFile(`trailer/audio/music-${m.track}.wav`)} volume={(f) => interpolate(f, [0, 30, m.durationInFrames - 30, m.durationInFrames], [0, 1, 1, 0], { extrapolateLeft: "clamp", extrapolateRight: "clamp" })} />
      </Sequence>
    ))}
    {footage && t.sfx.map((x, i) => (
      <Sequence key={`s${i}`} from={x.startFrame} durationInFrames={180}>
        <Audio src={staticFile(`trailer/audio/sfx-${x.name}.wav`)} />
      </Sequence>
    ))}
  </AbsoluteFill>
);
