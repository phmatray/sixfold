// The placement DSL (tools/placement.mjs): it parses, its predicates read a map the way the rules mean, and the
// fixes it proposes hold, and the shipped rules (tools/placement.rules) name only assets that exist.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, readdirSync, mkdtempSync, mkdirSync, symlinkSync, unlinkSync, writeFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { resolve } from "node:path";
import { spawn } from "node:child_process";
import { fileURLToPath } from "node:url";
import { parseRules, world, check, evaluate, tables, proposals, findingId, ridersOf, place } from "./placement.mjs";
import { desk } from "./placement-review.mjs";

test("the MCP server answers the handshake, lists its tools, and lists the findings (read only)", async () => {
  const srv = spawn(process.execPath, [fileURLToPath(new URL("./placement-mcp.mjs", import.meta.url)), "web/world"], { stdio: ["pipe", "pipe", "ignore"] });
  let buf = "";
  const replies = [];
  srv.stdout.on("data", (c) => { buf += c; let i; while ((i = buf.indexOf("\n")) >= 0) replies.push(JSON.parse(buf.slice(0, i))), (buf = buf.slice(i + 1)); });
  const ask = (id, method, params) => srv.stdin.write(JSON.stringify({ jsonrpc: "2.0", id, method, params }) + "\n");
  ask(1, "initialize", { protocolVersion: "2025-06-18", capabilities: {}, clientInfo: { name: "test", version: "0" } });
  ask(2, "tools/list", {});
  ask(3, "tools/call", { name: "placement_findings", arguments: { limit: 1 } });
  ask(4, "tools/call", { name: "placement_finding", arguments: { id: "nope0" } });
  for (let t = 0; replies.length < 4 && t < 200; t++) await new Promise((r) => setTimeout(r, 50));
  srv.kill();
  const by = Object.fromEntries(replies.map((r) => [r.id, r]));
  assert.equal(by[1].result.serverInfo.name, "sixfold-placement");
  assert.ok(by[2].result.tools.some((t) => t.name === "placement_fix"));
  assert.match(by[3].result.content[0].text, /finding\(s\) in \d+ block\(s\)/);
  assert.equal(by[4].result.isError, true);
});

const T = { FOOT: { house: [2, 2] }, DECK: { boardwalk: [0.1], pier: [0.3], dock: [0.3] }, WALKABLE: new Set(["rug"]), tall: (a) => ({ house: 4, crates: 0.9 })[a] ?? 1 };
// 6 x 5, a path down column 1, water in the east column, a 1 m ledge on the bottom row.
const MAP = {
  width: 6, height: 5, light: {}, kind: "town",
  tiles: [".p...~", ".p...~", ".p...~", ".p...~", "111111"],
  props: [
    { asset: "lantern", x: 2, z: 1, rot: 0 },
    { asset: "lantern", x: 3, z: 2, rot: 0 },
    { asset: "house", x: 3, z: 0, rot: 0 },
    { asset: "crates", x: 0, z: 4, rot: 0 },
    { asset: "crates", x: 2, z: 4, rot: 0, y: 1 },
  ],
  warps: [{ x: 4, z: 1, to: "inside" }],
};
const w = world("test", MAP, T);
const ask = (src, p) => evaluate(w, p, parseRules(`rule r warn "r"\n for *\n need ${src}`).rules[0].need[0].e);
const [lampA, lampB, house, sunk, ledge] = MAP.props;

test("tags expand and rules read their clauses", () => {
  const { tags, rules } = parseRules(`
    tag path = tile:p paint:p   # a comment
    tag lit  = #path | lantern
    rule lamp.path error "a lantern lights a path"
      for lantern
      when outdoor
      unless has(why)
      need near(2, #lit)
      need count(3, lantern) == 0`);
  assert.deepEqual(tags.lit, [{ tile: "p" }, { paint: "p" }, { asset: "lantern" }]);
  const r = rules[0];
  assert.equal(r.severity, "error");
  assert.deepEqual(r.for, [{ asset: "lantern" }]);
  assert.equal(r.when.length, 2);
  assert.deepEqual(r.need.map((n) => n.src), ["near(2, #lit)", "count(3, lantern) == 0"]);
});

test("a bad rule fails with its line", () => {
  assert.throws(() => parseRules(`rule a warn "x"\n for lantern\n need nearby(2, tile:p)`), /line 3: unknown predicate nearby/);
  assert.throws(() => parseRules(`rule a warn "x"\n for #nope\n need true`), /line 2: unknown tag #nope/);
  assert.throws(() => parseRules(`rule a fatal "x"`), /severity/);
  assert.throws(() => parseRules(`rule a warn "x"\n for lantern`), /needs a "for"/);
});

test("on, near, front and beside read tiles, props and builtins", () => {
  assert.equal(ask("near(1, tile:p)", lampA), true);
  assert.equal(ask("near(1, tile:p)", lampB), false);
  assert.equal(ask("near(2, tile:p)", lampB), true);
  assert.equal(ask("near(1, lantern)", lampA), true, "the other lantern is diagonal to it");
  assert.equal(ask("on(tile:p)", lampA), false);
  assert.equal(ask("front(house)", lampA), false);
  assert.equal(ask("beside(house)", lampA), true, "the house's west column is beside it");
  assert.equal(ask("front(door)", house), false);
  assert.equal(ask("near(0, door)", house), true, "the door is on its footprint");
  assert.equal(ask("touches(tile:~) or near(1, edge)", house), true);
  assert.equal(ask("front(open)", lampB), true);
  assert.equal(ask("is(lantern | crates)", house), false);
  // cliff: ground a metre or more above the prop's own, so a rock face counts as a wall and a ledge's top does not.
  assert.equal(ask("front(cliff)", { asset: "crates", x: 2, z: 3, rot: 0 }), true, "the 1 m ledge rises in front of it");
  assert.equal(ask("near(1, cliff)", ledge), false, "on the ledge, nothing rises over it");
  // blocking: it stands on the row in front of another prop's face (a chair barring the way to a workbench).
  assert.equal(ask("blocking(house)", lampB), true, "the lantern stands on the house's front row");
  assert.equal(ask("blocking(house)", lampA), false, "beside the house is not in front of it");
  assert.equal(ask("blocking(house except house)", lampB), false, "except takes props out");
});

test("banded: a prop in a transition band whose scatter lists it", () => {
  const m = { ...structuredClone(MAP), exits: [{ side: "s", span: [1, 3], to: "coast" }], transitions: [{ to: "coast", depth: 4, scatter: ["reeds"] }] };
  m.props.push({ asset: "reeds", x: 2, z: 3, rot: 0 }, { asset: "reeds", x: 2, z: 0, rot: 0 }, { asset: "crates", x: 1, z: 3, rot: 0 });
  const v = world("test", m, T), on = (p) => evaluate(v, p, parseRules(`rule r warn "r"\n for *\n need banded`).rules[0].need[0].e);
  assert.equal(on(m.props[5]), true, "by the south exit, in the band");
  assert.equal(on(m.props[6]), false, "beyond the band's depth");
  assert.equal(on(m.props[7]), false, "crates are not in its scatter");
});

test("what rests on a prop goes with it, and a trial puts everything back", () => {
  const m = structuredClone(MAP);
  m.props.push({ asset: "locker", x: 4, z: 3, rot: 0 }, { asset: "crates", x: 4, z: 3, rot: 0, y: 1 });
  const v = world("test", m, T), [locker, onTop] = m.props.slice(-2);
  assert.deepEqual(ridersOf(m.props, locker, T), [onTop]);
  const { rules } = parseRules(`rule r warn "r"\n for locker\n need near(0, tile:p)`);
  const before = structuredClone(m);
  proposals(v, locker, rules);
  assert.deepEqual(m, before, "trying moves leaves both where they were");
  place(v, locker, { x: 1, z: 3 });
  assert.deepEqual([onTop.x, onTop.z, onTop.y], [1, 3, 1], "the crates moved with the locker");
});

test("toward: an edge exit within r tiles leads to a map of that region", () => {
  const m = { ...structuredClone(MAP), exits: [{ side: "s", span: [1, 3], to: "lake" }] };
  m.props.push({ asset: "willow", x: 2, z: 3, rot: 0 });
  const v = world("test", m, { ...T, REGION: { lake: "dream" } }), ask = (src) => evaluate(v, m.props[5], parseRules(`rule r warn "r"\n for *\n need ${src}`).rules[0].need[0].e);
  assert.equal(ask("toward(1, dream)"), true, "the south exit's edge tiles are a tile away");
  assert.equal(ask("toward(1, ember)"), false);
  assert.equal(ask("toward(0, dream)"), false, "not on the exit itself");
});

test("count counts a prop once, dist measures to the nearest", () => {
  assert.equal(ask("count(1, house) == 1", lampA), true);
  assert.equal(ask("count(2, lantern) == 1", lampA), true, "itself excluded");
  assert.equal(ask("dist(tile:~) == 2", lampB), true);
  assert.equal(ask("dist(tile:~) == 0", house), false);
});

test("grounded: a prop rests on the floor under it", () => {
  assert.equal(ask("grounded", lampA), true);
  assert.equal(ask("grounded", sunk), false, "y 0 on a 1 m ledge is buried");
  assert.equal(ask("grounded", ledge), true);
  assert.equal(ask("flat", house), true);
});

test("check names the first need that fails", () => {
  const { rules } = parseRules(`rule lamp.water warn "by the water"\n for lantern\n need near(1, tile:p)\n need near(1, tile:~)`);
  const found = check(w, rules);
  assert.deepEqual(found.map((f) => [f.prop.x, f.prop.z, f.need]), [[2, 1, "near(1, tile:~)"], [3, 2, "near(1, tile:p)"]]);
});

test("fixes: swap gives the place another model, fill lays the land round it under the prop", () => {
  const { rules } = parseRules(`
    rule wet warn "by the water"
      for reeds
      need near(1, tile:~)
      swap reeds -> rock | bush
    rule dry warn "out of the water"
      for crates
      need not touches(tile:~)
      fill ~`);
  const m = structuredClone(MAP);
  m.props.push({ asset: "reeds", x: 0, z: 0, rot: 0 }, { asset: "crates", x: 4, z: 2, rot: 0 });
  m.tiles[2] = ".p..~~"; // the crates' tile is water now, the tile west of it grass
  const v = world("test", m, T);
  const reeds = proposals(v, m.props[5], rules);
  assert.deepEqual([reeds[0].kind, reeds[0].patch], ["swap", { asset: "rock" }]);
  const crates = proposals(v, m.props[6], rules);
  assert.deepEqual([crates[0].kind, crates[0].patch], ["fill", { tiles: [[4, 2, "."]] }]);
  assert.equal(m.tiles[2], ".p..~~", "trying a fill leaves the ground as it was");
  assert.equal(m.props[5].asset, "reeds", "trying a swap leaves the model as it was");
  assert.throws(() => parseRules(`rule a warn "x"\n for reeds\n need true\n swap reeds`), /swap is/);
});

test("fixes: a sunk prop is lifted, a stray one moved to the nearest place its rules hold", () => {
  const { rules } = parseRules(`
    rule ground warn "rests"
      for *
      need grounded
    rule lamp warn "by a path"
      for lantern
      need near(1, tile:p)`);
  const m = structuredClone(MAP), v = world("test", m, T);
  const [lift] = proposals(v, m.props[3], rules);
  assert.deepEqual([lift.kind, lift.patch.y], ["lift", 1]);
  const lamp = proposals(v, m.props[1], rules);
  assert.equal(lamp[0].kind, "move");
  assert.deepEqual([lamp[0].patch.x, lamp[0].patch.z], [2, 2], "one tile west, beside the path");
  assert.ok(lamp.every((p) => p.kind !== "remove"), "nothing is ever taken out");
  assert.deepEqual(m, MAP, "trying fixes leaves the map as it was");
  assert.deepEqual(proposals(v, m.props[2], rules).map((p) => p.kind), [], "the house breaks nothing");
});

test("a finding's id is short, the same every run, and follows its prop", () => {
  const p = { asset: "lantern", x: 2, z: 1 };
  assert.match(findingId("square", "lamp.path", p), /^[0-9a-z]{5}$/);
  assert.equal(findingId("square", "lamp.path", p), findingId("square", "lamp.path", { ...p }));
  assert.notEqual(findingId("square", "lamp.path", p), findingId("square", "lamp.path", { ...p, x: 3 }));
  const { rules } = parseRules(`rule lamp warn "x"\n for lantern\n need near(1, tile:~)`);
  assert.deepEqual(check(w, rules).map((f) => f.id), [findingId("test", "lamp", lampA), findingId("test", "lamp", lampB)]);
});

// Every asset a parsed rules file names: in its tags, its `for`, `when` and `need` clauses, and its `swap` targets.
function assetsNamed({ tags, rules }) {
  const named = new Set();
  const walk = (e) => { if (Array.isArray(e)) e.forEach(walk); else if (e && typeof e === "object") { if (typeof e.asset === "string") named.add(e.asset); Object.values(e).forEach(walk); } };
  walk([Object.values(tags), rules.map((r) => [r.for, r.when, r.need])]);
  for (const r of rules) for (const [from, to] of Object.entries(r.swap ?? {})) named.add(from), to.forEach((a) => named.add(a));
  return named;
}

test("the shipped rules parse and name only assets that exist", () => {
  const parsed = parseRules(readFileSync(new URL("./placement.rules", import.meta.url), "utf8"));
  const names = new Set(Object.keys(tables().FOOT));
  for (const f of readdirSync(new URL("../web/world/maps/", import.meta.url)))
    for (const p of JSON.parse(readFileSync(new URL(`../web/world/maps/${f}`, import.meta.url), "utf8")).props) names.add(p.asset);
  const unknown = [...assetsNamed(parsed)].filter((a) => !names.has(a));
  assert.deepEqual(unknown, [], `placement.rules names assets no map uses: ${unknown.join(", ")}`);
});

test("the asset check reads swap targets (-> asset)", () => {
  const named = assetsNamed(parseRules(`rule r warn "x"\n for reeds\n need true\n swap reeds -> rock_typo | bush`));
  assert.ok(named.has("rock_typo") && named.has("bush"), "a typo after -> is walked, so the test above would fail on it");
});

// ----- The fix planner: twins, spots, except, the floor (#351) -----

// A copy of web/world (links, and one map copied and edited) where the review desk can write and check-maps still runs.
function tmpWorld(map, edit) {
  const src = "web/world", dir = mkdtempSync(`${tmpdir()}/placement-test-`);
  mkdirSync(`${dir}/maps`);
  for (const f of readdirSync(src)) if (f !== "maps") symlinkSync(resolve(src, f), `${dir}/${f}`);
  for (const f of readdirSync(`${src}/maps`)) if (f !== `${map}.json`) symlinkSync(resolve(src, "maps", f), `${dir}/maps/${f}`);
  const m = JSON.parse(readFileSync(`${src}/maps/${map}.json`, "utf8"));
  edit(m);
  writeFileSync(`${dir}/maps/${map}.json`, JSON.stringify(m, null, 2));
  return { dir, m, read: () => JSON.parse(readFileSync(`${dir}/maps/${map}.json`, "utf8")), done: () => rmSync(dir, { recursive: true, force: true }) };
}
const twins = (x, z, y) => [{ asset: "crates", x, z, rot: 0, ...(y && { y }), if: "!flag:aa" }, { asset: "crates_open", x, z, rot: 0, ...(y && { y }), if: "flag:aa" }];

test("twin if props: a lift is offered in place, and a fix moves both", () => {
  const m = structuredClone(MAP);
  m.props[3] = { ...m.props[3], if: "a" }; // the sunk crates, and its twin on the same tile
  m.props.push({ asset: "crates_open", x: 0, z: 4, rot: 0, if: "b" });
  const v = world("test", m, T), { rules } = parseRules(`rule ground warn "rests"\n for crates | crates_open\n need grounded`);
  const before = structuredClone(m);
  const [lift] = proposals(v, m.props[3], rules);
  assert.deepEqual([lift?.kind, lift?.patch.y], ["lift", 1], "its twin on the tile no longer blocks the lift");
  assert.deepEqual(m, before, "trying fixes puts the twin back too");
  m.props.push({ asset: "house", x: 0, z: 4, rot: 0 }); // a standing prop that is not its twin still blocks it
  assert.deepEqual(proposals(world("test", m, T), m.props[3], rules).filter((p) => p.kind === "lift"), []);
  m.props.pop();
  place(v, m.props[3], { x: 0, z: 3 });
  assert.deepEqual(m.props[5], { asset: "crates_open", x: 0, z: 3, rot: 0, if: "b" }, "the twin went with it");
  assert.deepEqual(v.at.get("0,3")?.map((p) => p.asset), ["crates", "crates_open"], "and the index follows both");
});

test("a block plan keeps twins together, and a block fix through MCP applies with riders", async () => {
  const rules = `${tmpdir()}/placement-test-${process.pid}.rules`;
  writeFileSync(rules, `rule t.stack warn "x"\n  for counter | crates_open\n  need near(1, lantern)\n`);
  // Twin crates set on a counter: a fix of the counter carries them, and they still break the rule where they land.
  const fx = tmpWorld("rodspire", (m) => m.props.push({ asset: "counter", x: 16, z: 19, rot: 0 }, ...twins(18, 19, 1)));
  try {
    const d = desk(fx.dir, rules), [b] = d.blocks().filter((b) => b.map === "rodspire" && b.rule === "t.stack");
    assert.deepEqual(b.members.map((q) => q.asset), ["counter", "crates_open"]);
    const { items } = d.plan("rodspire", b.members.map((q) => q.index));
    assert.ok(items.every((i) => i.fix), "both props get a fix");
    // Through MCP: the plan's coordinates for the crates follow the counter's move; the file still holds them where they were.
    const srv = spawn(process.execPath, [fileURLToPath(new URL("./placement-mcp.mjs", import.meta.url)), fx.dir, rules], { stdio: ["pipe", "pipe", "ignore"] });
    let buf = "";
    const replies = [];
    srv.stdout.on("data", (c) => { buf += c; let i; while ((i = buf.indexOf("\n")) >= 0) replies.push(JSON.parse(buf.slice(0, i))), (buf = buf.slice(i + 1)); });
    srv.stdin.write(JSON.stringify({ jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "placement_fix", arguments: { id: findingId("rodspire", "t.stack", b.members[0]), block: true } } }) + "\n");
    for (let t = 0; !replies.length && t < 400; t++) await new Promise((r) => setTimeout(r, 50));
    srv.kill();
    const text = replies[0].result.content[0].text;
    assert.ok(!replies[0].result.isError && !/changed since/.test(text), text);
    assert.match(text, /^Applied 2 fix/);
    const [c, k, o] = fx.read().props.slice(-3);
    assert.ok(k.x === o.x && k.z === o.z && k.y === o.y, "the twins stand on one tile after the block is applied");
    assert.notEqual(`${c.x},${c.z}`, "16,19", "and the counter moved");
  } finally { fx.done(); rmSync(rules); }
});

test("a plan for twins alone moves both to one tile", () => {
  const fx = tmpWorld("rodspire", (m) => m.props.push(...twins(16, 19)));
  try {
    const d = desk(fx.dir), [b] = d.blocks().filter((b) => b.map === "rodspire" && b.rule === "crates.purpose" && b.members.some((q) => q.x === 16 && q.z === 19));
    d.apply({ map: "rodspire", items: d.plan("rodspire", b.members.map((q) => q.index)).items.filter((i) => i.fix).map((i) => ({ index: i.index, asset: i.asset, x: i.x, z: i.z, patch: i.fix.patch })) });
    const [a, o] = fx.read().props.slice(-2);
    assert.ok(a.x === o.x && a.z === o.z && (a.x !== 16 || a.z !== 19), `twins on ${a.x},${a.z} and ${o.x},${o.z}`);
  } finally { fx.done(); }
});

test("a spot two interactions share survives a prop crossing it and coming back", () => {
  const m = structuredClone(MAP);
  m.interactions = [{ x: 3, z: 2, kind: "sign" }, { x: 2, z: 2, kind: "sign" }]; // the first under lampB, the second where it would go
  const v = world("test", m, T), { rules } = parseRules(`rule lamp warn "by a path"\n for lantern\n need near(1, tile:p)`);
  const keys = () => [...v.spots].sort(), before = keys();
  const moves = proposals(v, m.props[1], rules);
  assert.equal(moves[0].kind, "move");
  assert.deepEqual(keys(), before, "a trial leaves every spot's key as it was");
  place(v, m.props[1], { x: 2, z: 2, spots: [0] });
  assert.equal(v.spots.get("2,2"), 2, "both stand on the tile now");
  place(v, m.props[1], { x: 3, z: 2, spots: [0] });
  assert.ok(v.spots.has("2,2") && v.spots.has("3,2"), "moving one off leaves the other");
});

test("except stays on a target when count and is split it", () => {
  const m = structuredClone(MAP);
  m.props.push({ asset: "stairs", x: 1, z: 1, rot: 0 });
  const v = world("test", m, T), at = (src, p) => evaluate(v, p, parseRules(`rule r warn "r"\n for *\n need ${src}`).rules[0].need[0].e);
  assert.equal(at("count(1, tile:p) == 3", lampA), true, "three path tiles round the lantern");
  assert.equal(at("count(1, tile:p except stairs) == 2", lampA), true, "the stairs' tile is not counted");
  m.props.push({ asset: "crates", x: 3, z: 1, rot: 0 }, { asset: "lantern", x: 4, z: 1, rot: 0 }); // crates by lampA, a lantern by the crates
  const v2 = world("test", m, T), at2 = (src, p) => evaluate(v2, p, parseRules(`rule r warn "r"\n for *\n need ${src}`).rules[0].need[0].e);
  assert.equal(at2("count(1, crates) == 1", lampA), true);
  assert.equal(at2("count(1, crates except lantern) == 1", lampA), true, "except tests the prop, not the tiles round it");
  assert.equal(at2("count(1, crates except crates) == 0", lampA), true);
  assert.equal(at("is(lantern except lantern)", lampA), false);
  assert.equal(at("is(* except house)", lampA), true);
});

test("a dragged prop stands on the highest tile of its footprint", () => {
  // A 2 x 2 tree dragged so one of its tiles rests on the 1 m terrace at 14,3.
  const fx = tmpWorld("rodspire", (m) => m.props.push({ asset: "tree", x: 12, z: 4, rot: 0 }));
  try {
    const d = desk(fx.dir), index = fx.m.props.length - 1;
    assert.equal(fx.m.tiles[3][14], "1");
    const r = d.tryFix("rodspire", { index, asset: "tree", x: 12, z: 4 }, { x: 13, z: 3 });
    assert.equal(r.patch.y, 1);
  } finally { fx.done(); }
});
