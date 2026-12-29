import test from "node:test";
import assert from "node:assert/strict";

import { areaPack } from "../area/areaPack.mjs";
import { areaSunflower } from "../area/areaSunflower.mjs";
import { areaLayoutEstate } from "../area/areaLayoutEstate.mjs";
import { areaLayoutRow } from "../area/areaLayoutRow.mjs";
import { areaLayoutRooms } from "../area/areaLayoutRooms.mjs";
import { areaLayoutChests } from "../area/areaLayoutChests.mjs";
import { areaWingOrder } from "../area/areaWingOrder.mjs";

function near(actual, expected, tolerance = 1e-9) {
  assert.ok(Math.abs(actual - expected) <= tolerance, `${actual} != ${expected}`);
}

// A fixed pseudo-random sequence in [0, 1), so the property rows are repeatable.
function lcg(seed) {
  let s = seed >>> 0;
  return () => ((s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 4294967296);
}

// No two discs overlap (beyond rounding) and each lies inside the disc (cx, cz, R).
function assertPacked(discs, cx, cz, R, tolerance = 1e-6) {
  discs.forEach((a, i) => {
    assert.ok(Math.hypot(a.x - cx, a.z - cz) + a.r <= R + tolerance, `disc ${i} outside`);
    for (const b of discs.slice(0, i)) assert.ok(Math.hypot(a.x - b.x, a.z - b.z) >= a.r + b.r - tolerance, `discs overlap at ${i}`);
  });
}

test("areaPack packs without overlap inside the radius it returns", async (t) => {
  const rows = [
    ["none", [], 0, []],
    ["one", [3], 3, [[0, 0]]],
    ["two equal", [1, 1], 2, [[-1, 0], [1, 0]]],
    ["two unequal", [2, 1], 3, [[-1, 0], [2, 0]]],
    // An equilateral triangle of side 2, centred on its bounding box: the top
    // circle at sqrt(3)/2, the base pair at -sqrt(3)/2; the base pair reach
    // sqrt(1 + 3/4) + 1 from the centre.
    ["three equal", [1, 1, 1], 1 + Math.sqrt(7) / 2, [[-1, -Math.sqrt(3) / 2], [1, -Math.sqrt(3) / 2], [0, Math.sqrt(3) / 2]]],
  ];
  for (const [name, radii, radius, centres] of rows) {
    await t.test(name, () => {
      const circles = radii.map((r) => ({ r }));
      near(areaPack(circles), radius);
      circles.forEach((c, i) => { near(c.x, centres[i][0]); near(c.y, centres[i][1]); });
    });
  }
  await t.test("200 random sets: disjoint and enclosed", () => {
    const next = lcg(7);
    for (let s = 0; s < 200; s++) {
      const circles = Array.from({ length: 1 + Math.floor(next() * 40) }, () => ({ r: 0.1 + next() * 10 }))
        .sort((a, b) => b.r - a.r);
      const R = areaPack(circles);
      assertPacked(circles.map((c) => ({ x: c.x, z: c.y, r: c.r })), 0, 0, R);
    }
  });
});

test("areaSunflower spreads n points over the disc, index 0 nearest the centre", async (t) => {
  const golden = 2.399963229728653;
  const rows = [[0, 4, 2, Math.SQRT1_2, 0], [1, 4, 2, Math.sqrt(1.5), golden], [0, 0, 1, Math.SQRT1_2, 0]];
  for (const [i, n, radius, rho, angle] of rows) {
    await t.test(`${i} of ${n} in ${radius}`, () => {
      const p = areaSunflower(i, n, radius);
      near(Math.hypot(p.x, p.y), rho, 1e-12);
      if (rho > 0 && i > 0) near(Math.atan2(p.y, p.x), angle, 1e-12);
      else near(p.y, 0);
    });
  }
  await t.test("every point inside the radius, distance rising with the index", () => {
    for (const n of [1, 2, 7, 100, 2000]) {
      let last = -1;
      for (let i = 0; i < n; i++) {
        const p = areaSunflower(i, n, 5);
        const d = Math.hypot(p.x, p.y);
        assert.ok(d < 5 && d > last);
        last = d;
      }
    }
  });
});

test("areaLayoutEstate packs wing floors by drawers, largest first", async (t) => {
  const now = "2026-11-01T00:00:00Z";
  const payload = {
    generatedTs: now, wingBridges: [{ source: "s", target: "w", edgeType: "tunnel", edgeCount: 3 }],
    // r = sqrt(62 / 0.62) = 10 and sqrt(248 / 0.62) = 20; margins 11.3 and 21.8.
    wings: [{ id: "s", drawerCount: 62, roomCount: 2, lastActiveTs: now }, { id: "w", drawerCount: 248, roomCount: 7 }],
  };
  await t.test("two wings, worked by hand", () => {
    const e = areaLayoutEstate({ id: "E" }, payload);
    assert.equal(e.id, "E");
    assert.equal(e.nowMs, Date.UTC(2026, 10, 1));
    const [s, w] = e.wings;
    near(s.r, 10); near(w.r, 20);
    near(w.px, -11.3); near(s.px, 21.8); near(w.pz, 0); near(s.pz, 0);
    near(e.radius, 35.1); near(e.lift, 2.106); near(s.lift, 2.106);
    assert.equal(s.u, 1); assert.equal(w.u, 0);
    assert.deepEqual([s.roomCount, s.drawerCount, w.roomCount], [2, 62, 7]);
    assert.equal(e.wingById.get("w"), w);
    assert.equal(e.wingBridges, payload.wingBridges);
  });
  await t.test("equal wings in id order, a zero-drawer wing as one drawer", () => {
    const e = areaLayoutEstate({ id: "E" }, { wings: [{ id: "w2", drawerCount: 62 }, { id: "w1", drawerCount: 62 }, { id: "z", drawerCount: 0 }] });
    near(e.wingById.get("w1").px, -11.3); near(e.wingById.get("w2").px, 11.3);
    near(e.wingById.get("z").r, 1.270001, 1e-6);
  });
  await t.test("no wings", () => {
    const e = areaLayoutEstate({ id: "E" }, { wings: [] });
    assert.deepEqual([e.wings, e.wingBridges, e.radius], [[], [], 2]);
    near(e.lift, 0.12);
  });
});

test("areaLayoutRow places estates left to right, centred on the origin", async (t) => {
  const estate = (radius, wings = []) => ({ radius, wings });
  await t.test("two estates: gap 0.35 x 10, total 33.5", () => {
    const wing = { px: 2, pz: -1 };
    const a = estate(10, [wing]), b = estate(5);
    assert.deepEqual(areaLayoutRow([a, b]), { halfWidth: 16.75, maxR: 10 });
    near(a.ox, -6.75); near(b.ox, 11.75); assert.equal(a.oz, 0);
    near(wing.x, -4.75); near(wing.z, -1);
  });
  await t.test("one small estate, and none", () => {
    const a = estate(0.5);
    assert.deepEqual(areaLayoutRow([a]), { halfWidth: 0.5, maxR: 1 });
    assert.equal(a.ox, 0);
    assert.deepEqual(areaLayoutRow([]), { halfWidth: 0, maxR: 1 });
  });
});

test("areaLayoutRooms packs rooms into the wing and lifts them by recency", async (t) => {
  const now = Date.UTC(2026, 10, 1);
  const ts = new Date(now).toISOString();
  const wing = { x: 100, z: -50, r: 10, lift: 2 };
  await t.test("one room fills 0.94 of the wing, lifted fully when active now", () => {
    const data = { id: "r", drawerCount: 4, lastActiveTs: ts };
    const [room, ...rest] = areaLayoutRooms(wing, [data], now);
    assert.deepEqual([rest, room.id, room.data, room.x, room.z, room.u], [[], "r", data, 100, -50, 1]);
    near(room.r, 9.4); near(room.y, 2.3);
  });
  await t.test("radii 3 and 1, scale 9.4 / 4, largest first", () => {
    const [big, small] = areaLayoutRooms(wing, [{ id: "s", drawerCount: 0 }, { id: "b", drawerCount: 9 }], now);
    assert.deepEqual([big.id, small.id], ["b", "s"]);
    near(big.r, 7.05); near(big.x, 97.65); near(small.r, 2.35); near(small.x, 107.05);
    near(big.y, 0.3); assert.equal(big.u, 0);
  });
  await t.test("150 random wings: rooms disjoint inside 0.94 of the floor", () => {
    const next = lcg(11);
    for (let s = 0; s < 150; s++) {
      const rooms = Array.from({ length: 1 + Math.floor(next() * 60) }, (_, i) => ({ id: `r${i}`, drawerCount: Math.floor(next() * 500) }));
      assertPacked(areaLayoutRooms(wing, rooms, now), 100, -50, 9.4);
    }
  });
});

test("areaLayoutChests puts each drawer in its own chest group's region (R-361)", async (t) => {
  const room = { id: "R", r: 10, x: 5, z: 5 };
  const inside = (p, i, region) => Math.hypot(p[i * 2] - region.x, p[i * 2 + 1] - region.z) <= region.r + 1e-5;
  await t.test("one group: a region of 0.9 x 0.94 of the room, its drawer at the sunflower's first point", () => {
    const out = areaLayoutChests(room, [{ id: "g", roomId: "R", hidden: false, drawerCount: 1 }], [{ chestGroupId: "g" }]);
    const [region] = out.regions;
    assert.deepEqual([out.regions.length, region.id, region.hidden, region.x, region.z], [1, "g", false, 5, 5]);
    near(region.r, 8.46);
    near(out.pos[0], 5 + 8.46 * Math.SQRT1_2, 1e-5); near(out.pos[1], 5, 1e-5);
    near(out.spacing, 14.99496, 1e-4);
    assert.deepEqual(Object.keys(out.regions[0]).sort(), ["hidden", "id", "r", "x", "z"]);
  });
  await t.test("groups, a loose region, an empty group and another room's group", () => {
    const groups = [
      { id: "g1", roomId: "R", hidden: false, drawerCount: 4 }, { id: "g2", roomId: "R", drawerCount: 1 },
      { id: "g3", roomId: "other", hidden: false, drawerCount: 3 }, { id: "g4", roomId: "R", hidden: false, drawerCount: 9 },
    ];
    const drawers = [
      { chestGroupId: "g1", lastActiveTs: "2026-01-01T00:00:00Z" }, { chestGroupId: "g1", lastActiveTs: "2026-03-01T00:00:00Z" },
      { chestGroupId: "g2" }, {}, { chestGroupId: "g3" },
    ];
    const { regions, pos } = areaLayoutChests(room, groups, drawers);
    assert.deepEqual(regions.map((r) => [r.id, r.hidden]), [["g1", false], [null, false], ["g2", true]]);
    assertPacked(regions, 5, 5, 9);
    [0, 0, 2, 1, 1].forEach((k, i) => assert.ok(inside(pos, i, regions[k]), `drawer ${i}`));
    const g1 = regions[0];
    assert.ok(Math.hypot(pos[2] - g1.x, pos[3] - g1.z) < Math.hypot(pos[0] - g1.x, pos[1] - g1.z), "newest nearer the centre");
  });
  await t.test("no drawers: no region", () => {
    const out = areaLayoutChests(room, [{ id: "g", roomId: "R", drawerCount: 3 }], []);
    assert.deepEqual([out.regions, out.pos.length], [[], 0]);
    near(out.spacing, 15.95208, 1e-4);
  });
  await t.test("100 random rooms: regions disjoint in the plate, every drawer in its own", () => {
    const next = lcg(5);
    for (let s = 0; s < 100; s++) {
      const groups = Array.from({ length: Math.floor(next() * 12) }, (_, g) => ({ id: `g${g}`, roomId: "R", hidden: false, drawerCount: Math.floor(next() * 300) }));
      const drawers = Array.from({ length: 1 + Math.floor(next() * 200) }, () => ({ chestGroupId: next() < 0.9 ? `g${Math.floor(next() * 14)}` : undefined }));
      const { regions, pos } = areaLayoutChests(room, groups, drawers);
      assertPacked(regions, 5, 5, 9);
      const regionOf = new Map(regions.map((r) => [r.id, r]));
      drawers.forEach((d, i) => assert.ok(inside(pos, i, regionOf.get(d.chestGroupId) ?? regionOf.get(null)), `drawer ${i}`));
    }
  });
});

test("areaWingOrder takes the largest wing of each estate in turn", async (t) => {
  const wing = (id, drawerCount) => ({ id, drawerCount });
  const rows = [
    ["two estates, a tie by id", [[wing("a", 5), wing("c", 9), wing("b", 9)], [wing("x", 1), wing("y", 3)]], ["b", "y", "c", "x", "a"]],
    ["one estate", [[wing("a", 1), wing("b", 2)]], ["b", "a"]],
    ["none", [], []],
  ];
  for (const [name, estates, ids] of rows) {
    await t.test(name, () => assert.deepEqual(areaWingOrder(estates.map((wings) => ({ wings }))).map((w) => w.id), ids));
  }
});
