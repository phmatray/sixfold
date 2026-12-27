import { AbsoluteFill, interpolate, useCurrentFrame, useVideoConfig } from "remotion";

const FADE = 8;

// Lower-third caption, fading over 8 frames each way; the size follows the width so 4K and 1080p match.
export const Caption = ({ text }: { text: string }) => {
  const frame = useCurrentFrame();
  const { width, durationInFrames } = useVideoConfig();
  const opacity = interpolate(frame, [0, FADE, durationInFrames - FADE, durationInFrames], [0, 1, 1, 0], { extrapolateLeft: "clamp", extrapolateRight: "clamp" });
  const size = width / 30;
  return (
    <AbsoluteFill style={{ justifyContent: "flex-end", alignItems: "center", paddingBottom: size * 2.2, opacity }}>
      <div style={{ fontFamily: "Bricolage Grotesque", fontWeight: 700, fontSize: size, color: "#fff", textShadow: `0 ${size / 12}px ${size / 3}px rgba(0,0,0,.65)` }}>{text}</div>
    </AbsoluteFill>
  );
};
