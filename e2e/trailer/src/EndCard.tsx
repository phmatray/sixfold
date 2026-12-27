import { AbsoluteFill, useVideoConfig } from "remotion";

type Close = { title: string; badge: string; where: string; studio: string };

// The end card, on the game's dark ground (--felt-deep in web/style.css).
export const EndCard = ({ close }: { close: Close }) => {
  const { width } = useVideoConfig();
  const u = width / 100;
  return (
    <AbsoluteFill style={{ background: "#0b1729", alignItems: "center", justifyContent: "center", color: "#edf1f7", fontFamily: "Bricolage Grotesque" }}>
      <div style={{ fontSize: u * 11, fontWeight: 800, lineHeight: 1 }}>{close.title}</div>
      <div style={{ marginTop: u * 2, padding: `${u * 0.4}px ${u * 1.6}px`, border: `${u * 0.2}px solid #edf1f7`, borderRadius: u * 2, fontSize: u * 2.4, fontWeight: 700 }}>{close.badge}</div>
      <div style={{ marginTop: u * 5, fontSize: u * 3 }}>{close.where}</div>
      <div style={{ marginTop: u * 1.5, fontSize: u * 2, opacity: 0.7 }}>{close.studio}</div>
    </AbsoluteFill>
  );
};
