import { Config } from "@remotion/cli/config";

// The recorded takes and WAVs (git-ignored). TRAILER_CLIPS=out/standins renders from the stand-ins.
Config.setPublicDir(process.env.TRAILER_CLIPS ?? "../clips");
