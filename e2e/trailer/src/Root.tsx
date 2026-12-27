import { Composition } from "remotion";
import storyboard from "../storyboard.json";
import { Cut } from "./Cut";
import { timeline } from "./timeline.mjs";
import "./fonts.css";

const t = timeline(storyboard);
const common = { component: Cut, fps: t.fps, durationInFrames: t.durationInFrames, defaultProps: { footage: false } };

export const Root = () => (
  <>
    <Composition id="Trailer" width={3840} height={2160} {...common} />
    <Composition id="Trailer1080" width={1920} height={1080} {...common} />
  </>
);
