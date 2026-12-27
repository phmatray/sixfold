// Phone night frame time on the Dream maps (#273, AC4): 390 x 844, the CPU slowed 4x, 22:00, the hero on each map's
// spawn. Dream is one region, so all three maps are measured. Same sampling, options and exit code as
// perf-night-tide-storm.mjs (itself modeled on perf-walkers.mjs); this only names the maps.
//
//   cd web && trunk build --release
//   cd ../e2e && npm ci && node perf-night-dream.mjs [url] [--runs 3] [--throttle 4] [--budget 16.7]
process.argv.push("--maps", "hushlane,lanternmere,moonwell"); // a --maps given by hand comes first and wins
await import("./perf-night-tide-storm.mjs");
