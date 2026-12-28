import { Config } from "@remotion/cli/config";

// The recorded takes and WAVs (git-ignored). TRAILER_CLIPS=out/standins renders from the stand-ins.
Config.setPublicDir(process.env.TRAILER_CLIPS ?? "../clips");

// Remotion's default headless shell never loads the root on macOS (Darwin 27): use Chrome for Testing (#499).
Config.setChromeMode("chrome-for-testing");
