// The spot planner of the whole-world overlay pass (#366): node --test e2e/ld-pass-plan.test.mjs
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { arrivals, outdoorMaps, parseArgv, plan } from "./ld-pass-plan.mjs";

const DIR = fileURLToPath(new URL("../web/world/", import.meta.url));
const map = (id) => JSON.parse(readFileSync(new URL(`../web/world/maps/${id}.json`, import.meta.url)));

test("the outdoor maps are the atlas's 21, sorted", () => {
  const ids = outdoorMaps(DIR);
  assert.equal(ids.length, 21);
  assert.deepEqual(ids, [...ids].sort());
  assert.deepEqual(ids, JSON.parse(readFileSync(DIR + "atlas.json")).maps.map((m) => m.id).sort());
});

test("every arrival is an in-bounds tile facing into the map", () => {
  for (const id of outdoorMaps(DIR)) {
    const m = map(id), list = arrivals(m);
    assert.equal(list.length, 1 + (m.exits ?? []).length, id);
    assert.equal(list[0].what, "spawn");
    for (const a of list) {
      assert.ok(Number.isInteger(a.x) && a.x >= 0 && a.x < m.width, `${id} ${a.what} x ${a.x}`);
      assert.ok(Number.isInteger(a.z) && a.z >= 0 && a.z < m.height, `${id} ${a.what} z ${a.z}`);
      assert.ok("nsew".includes(a.facing), `${id} ${a.what} facing`);
    }
  }
});

test("parseArgv refuses a duplicate --maps, a second URL, an empty argument and an unknown flag", () => {
  assert.throws(() => parseArgv(["--maps", "a", "--maps", "b", "/tmp/out"]), /given once/);
  assert.throws(() => parseArgv(["http://a", "http://b"]), /at most one URL/);
  assert.throws(() => parseArgv(["", "/tmp/out"]), /empty argument/);
  assert.throws(() => parseArgv(["--out=/x"]), /unknown option --out=\/x/);
  assert.throws(() => parseArgv(["--maps", "--verbose", "/tmp/out"]), /takes a comma-separated/);
  assert.throws(() => parseArgv(["HTTP://a", "http://b"]), /at most one URL/);
  assert.throws(() => parseArgv(["--maps", "a,,b", "/tmp/out"]), /comma-separated/);
});

test("exit arrivals face away from their edge", () => {
  const a = arrivals({ width: 10, height: 8, spawn: { x: 1, z: 1, facing: "s" }, exits: [{ side: "n", span: [2, 4], to: "x" }, { side: "e", span: [1, 2], to: "y" }] });
  assert.deepEqual(a.map((s) => [s.x, s.z, s.facing]), [[1, 1, "s"], [3, 0, "s"], [9, 1, "w"]]);
});

test("the plan is maps x arrivals x 2 hours x 2 viewports with distinct out-paths", () => {
  const p = plan(DIR), n = outdoorMaps(DIR).reduce((s, id) => s + arrivals(map(id)).length, 0);
  assert.equal(p.length, n * 4);
  const paths = p.flatMap((s) => [s.ld, s.clean]);
  assert.equal(new Set(paths).size, paths.length);
  assert.match(p[0].ld, /^[a-z_]+-0-1200-1440x900-ld\.jpg$/);
});

test("an out-dir is honoured with or without --maps, and --maps takes both spellings", () => {
  assert.deepEqual(parseArgv(["/tmp/out"]), { given: undefined, out: "/tmp/out", only: null });
  assert.deepEqual(parseArgv(["--maps", "a,b", "/tmp/out"]), { given: undefined, out: "/tmp/out", only: ["a", "b"] });
  assert.deepEqual(parseArgv(["--maps=a,b", "/tmp/out"]), { given: undefined, out: "/tmp/out", only: ["a", "b"] });
  assert.deepEqual(parseArgv(["http://127.0.0.1:4404/", "/tmp/out", "--maps=a"]), { given: "http://127.0.0.1:4404/", out: "/tmp/out", only: ["a"] });
  assert.deepEqual(parseArgv([]), { given: undefined, out: undefined, only: null });
});
