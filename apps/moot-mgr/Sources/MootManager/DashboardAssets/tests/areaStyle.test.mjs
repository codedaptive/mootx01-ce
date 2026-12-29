import test from "node:test";
import assert from "node:assert/strict";

import { areaHeat } from "../area/areaHeat.mjs";
import { areaDrawerStyle } from "../area/areaDrawerStyle.mjs";
import { areaTunnelStyle } from "../area/areaTunnelStyle.mjs";
import { areaRoomStats } from "../area/areaRoomStats.mjs";

function nearAll(actual, expected, tolerance = 1e-9) {
  assert.equal(actual.length, expected.length);
  actual.forEach((v, i) => assert.ok(Math.abs(v - expected[i]) <= tolerance, `${actual} != ${expected}`));
}

test("areaHeat runs deep blue, blue, white, orange between its stops", async (t) => {
  const rows = [
    [0, [0.16, 0.20, 0.40]], [0.55, [0.22, 0.58, 1.00]], [0.85, [0.92, 0.93, 0.96]], [1, [1.00, 0.55, 0.05]],
    [0.275, [0.19, 0.39, 0.70]], [0.7, [0.57, 0.755, 0.98]], [-1, [0.16, 0.20, 0.40]], [2, [1.00, 0.55, 0.05]],
  ];
  for (const [u, rgb] of rows) await t.test(`u ${u}`, () => nearAll(areaHeat(u), rgb));
});

test("areaDrawerStyle: withheld wins, then the state class; tombstoned is a faint ghost", async (t) => {
  const tomb = "2026-10-01T00:00:00Z";
  const rows = [
    ["secret and contested", { sensitivity: "secret", state: "contested" }, 1, 1],
    ["no tier (fail closed)", { state: "active" }, 1, 1],
    ["restricted and tombstoned", { sensitivity: "restricted", state: "active", tombstonedTs: tomb }, 1, 1],
    ["active", { sensitivity: "normal", state: "active" }, 0, 1],
    ["accepted, raw tier 16", { sensitivity: 16, state: "accepted" }, 0, 1],
    ["contested", { sensitivity: "elevated", state: "contested" }, 3, 1],
    ["pending", { sensitivity: "normal", state: "pending" }, 4, 1],
    ["superseded", { sensitivity: "normal", state: "superseded" }, 2, 1],
    ["no state", { sensitivity: "normal" }, 2, 1],
    ["unknown state", { sensitivity: "normal", state: "zzz" }, 2, 1],
    ["tombstoned", { sensitivity: "normal", state: "active", tombstonedTs: tomb }, 2, 0.25],
  ];
  for (const [name, drawer, mode, opacity] of rows) {
    await t.test(name, () => assert.deepEqual(areaDrawerStyle(drawer), { mode, opacity }));
  }
});

test("areaTunnelStyle colours by kind, lights by strength, styles by lifecycle", async (t) => {
  const tunnel = (extra) => ({ edgeType: "tunnel", kind: "references", ...extra });
  const references = [0.40, 0.86, 0.80];
  const rows = [
    ["strong validates", tunnel({ kind: "validates", strength: "strong" }), "tunnel", [0.42, 1.00, 0.52], 0.528, 0],
    ["unknown kind, no strength", tunnel({ kind: "zz" }), "tunnel", references, 0.42, 0],
    ["weak", tunnel({ strength: "weak" }), "tunnel", references, 0.27, 0],
    ["loadBearing", tunnel({ strength: "loadBearing" }), "tunnel", references, 0.6, 0],
    ["contested wins", tunnel({ contested: true, lifecycle: "proposed", retired: true }), "tunnel", [1.00, 0.22, 0.36], 0.95, 2],
    ["proposed", tunnel({ lifecycle: "proposed" }), "tunnel", references, 0.85, 1],
    ["withdrawn: half way to grey", tunnel({ lifecycle: "withdrawn" }), "tunnel", [0.45, 0.68, 0.675], 0.22, 3],
    ["retired flag over an active word", tunnel({ kind: "covers", retired: true, lifecycle: "active" }), "tunnel", [0.444, 0.524, 0.722], 0.10, 0],
    ["retired flag over withdrawn", tunnel({ kind: "covers", retired: true, lifecycle: "withdrawn" }), "tunnel", [0.444, 0.524, 0.722], 0.10, 0],
    ["retired word", tunnel({ kind: "covers", lifecycle: "retired" }), "tunnel", [0.444, 0.524, 0.722], 0.10, 0],
    ["kgFact", { edgeType: "kgFact" }, "kgFact", [0.23, 0.66, 1.00], 1, 0],
    ["nmf_bond", { edgeType: "nmf_bond" }, "lattice", [1.00, 0.72, 0.30], 1, 0],
  ];
  for (const [name, edge, family, rgb, alpha, style] of rows) {
    await t.test(name, () => {
      const s = areaTunnelStyle(edge);
      assert.deepEqual([s.family, s.style], [family, style]);
      nearAll(s.rgb, rgb);
      nearAll([s.alpha], [alpha]);
    });
  }
  await t.test("another edge type draws nothing", () => {
    const s = areaTunnelStyle({ edgeType: "other" });
    assert.deepEqual([s.family, s.alpha], [null, 0]);
  });
});

test("areaRoomStats tallies wire words only, unknown as n/a", () => {
  const drawers = [
    { id: "a", trust: "verbatim", state: "active", sensitivity: "normal", communityId: 7 },
    { id: "b", trust: "zzz", state: "contested", sensitivity: "secret", communityId: 7 },
    { id: "c", sensitivity: 32, communityId: 9 },
    { id: "d", trust: "verbatim", state: "pending", sensitivity: "bogus", communityId: 0 },
  ];
  const edges = [
    { source: "a", target: "b", edgeType: "tunnel", kind: "validates", lifecycle: "active" },
    { source: "b", target: "c", edgeType: "tunnel", kind: "zz", lifecycle: "proposed", contested: true },
    { source: "a", target: "c", edgeType: "tunnel", kind: "validates", lifecycle: "active", retired: true },
    { source: "a", target: "d", edgeType: "tunnel", kind: "covers", lifecycle: "bogus" },
    { source: "a", target: "d", edgeType: "kgFact" },
    { source: "c", target: "d", edgeType: "nmf_bond" },
    { source: "a", target: "z", edgeType: "tunnel", kind: "covers" },
    { source: "a", target: "b", edgeType: "other" },
  ];
  assert.deepEqual(areaRoomStats(drawers, edges), {
    trust: new Map([["verbatim", 2], ["n/a", 2]]),
    state: new Map([["active", 1], ["contested", 1], ["n/a", 1], ["pending", 1]]),
    sensitivity: new Map([["normal", 1], ["secret", 1], ["restricted", 1], ["n/a", 1]]),
    kinds: new Map([["validates", 2], ["n/a", 1], ["covers", 1]]),
    lifecycle: new Map([["active", 1], ["contested", 1], ["retired", 1], ["n/a", 1]]),
    contested: 1, tunnels: 4, kgFacts: 1, lattice: 1, communities: 2, singletons: 1,
  });
});
