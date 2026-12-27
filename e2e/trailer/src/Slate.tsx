import { AbsoluteFill, useVideoConfig } from "remotion";

const HUE: Record<string, number> = { hook: 205, core: 350, collection: 40, journey: 150, close: 270 };

// A placeholder card for a shot: the take's name on a coloured ground.
export const Slate = ({ take, section }: { take: string; section: string }) => {
  const { width } = useVideoConfig();
  return (
    <AbsoluteFill style={{ background: `hsl(${HUE[section] ?? 0} 45% 22%)`, alignItems: "center", justifyContent: "center", color: "#edf1f7", fontFamily: "Atkinson Hyperlegible", textAlign: "center" }}>
      <div style={{ fontSize: width / 22, fontWeight: 700 }}>{take}</div>
      <div style={{ fontSize: width / 50, opacity: 0.7, marginTop: width / 100 }}>{section}</div>
    </AbsoluteFill>
  );
};
