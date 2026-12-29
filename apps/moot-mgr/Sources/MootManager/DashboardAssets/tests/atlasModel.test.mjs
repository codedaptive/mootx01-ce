import test from "node:test";
import assert from "node:assert/strict";

import { atlasRoomShelves } from "../atlas/atlasRoomShelves.mjs";
import { atlasTotals } from "../atlas/atlasTotals.mjs";
import { atlasSameHit } from "../atlas/atlasSameHit.mjs";
import { atlasSubject } from "../atlas/atlasSubject.mjs";

function near(actual, expected, tolerance = 1e-9) {
  assert.ok(Math.abs(actual - expected) <= tolerance, `${actual} != ${expected}`);
}

const inside = (x, z, r) => x >= r.x && x < r.x + r.w && z >= r.z && z < r.z + r.d;
const ts = (day) => `2026-01-0${day}T00:00:00Z`;

test("atlasRoomShelves lays chest groups as regions by drawerCount and shelves drawers by createdTs (R-361)", async (t) => {
  await t.test("no groups: one region, the whole floor, filing order", () => {
    // 4 of 4 drawers on a 4 × 1 floor: ceil(√(4·4/1)) = 4 columns of 1 × 1 cells.
    const drawers = [4, 3, 2, 1].map((day, i) => ({ id: `d${i}`, createdTs: ts(day) }));
    const rect = { x: 0, z: 0, w: 4, d: 1 };
    const { regions, pos, cell } = atlasRoomShelves({ drawerCount: 4 }, [], drawers, rect);
    assert.equal(regions.length, 1);
    assert.deepEqual([regions[0].groupId, regions[0].hidden, regions[0].tile, regions[0].inner], [null, false, rect, rect]);
    assert.deepEqual([...regions[0].members], [3, 2, 1, 0]);
    assert.deepEqual([...pos], [3.5, 0.5, 2.5, 0.5, 1.5, 0.5, 0.5, 0.5]);
    assert.deepEqual([...cell], [1, 1, 1, 1]);
  });
  // Groups of 3 and 1 (hidden) drawers, and 2 drawers outside them (one names a
  // group the payload does not list): weights 3, 1, 2 on a 6 × 1 floor.
  const groups = [{ id: "r/0", roomId: "r", hidden: false, drawerCount: 3 }, { id: "r/1", roomId: "r", hidden: true, drawerCount: 1 }];
  const drawers = [{ chestGroupId: "r/0", createdTs: ts(2) }, { chestGroupId: "r/0", createdTs: ts(1) },
    { chestGroupId: "r/1", createdTs: ts(3) }, { createdTs: ts(4) }, { chestGroupId: "r/9", createdTs: ts(5) }];
  const plan = atlasRoomShelves({ drawerCount: 6 }, groups, drawers, { x: 0, z: 0, w: 6, d: 1 });
  const rows = [
    ["one region per group, then the room's own", plan.regions.map((r) => r.groupId), ["r/0", "r/1", null]],
    ["a hidden group is withheld", plan.regions.map((r) => r.hidden), [false, true, false]],
    ["tile area is the drawerCount share", plan.regions.map((r) => Math.round(r.tile.w * r.tile.d * 1e9) / 1e9), [3, 1, 2]],
    ["members in createdTs order", plan.regions.map((r) => [...r.members]), [[1, 0], [2], [3, 4]]],
    ["shelf totals are the weights", plan.regions.map((r) => [r.grid.loaded, r.grid.total]), [[2, 3], [1, 1], [2, 2]]],
  ];
  for (const [label, actual, expected] of rows) await t.test(label, () => assert.deepEqual(actual, expected));
  await t.test("each drawer sits inside its region's shelf rect, inset from its tile", () => {
    plan.regions.forEach((r) => {
      assert.ok(r.inner.w * r.inner.d < r.tile.w * r.tile.d);
      for (const i of r.members) assert.ok(inside(plan.pos[i * 2], plan.pos[i * 2 + 1], r.inner), `drawer ${i}`);
    });
  });
  await t.test("an empty group still gets a region of weight 1; no own region when every drawer is grouped", () => {
    const empty = atlasRoomShelves({ drawerCount: 2 }, [{ id: "g/0", hidden: false, drawerCount: 2 }, { id: "g/1", hidden: false, drawerCount: 0 }],
      [{ chestGroupId: "g/0" }, { chestGroupId: "g/0" }], { x: 0, z: 0, w: 3, d: 1 });
    assert.deepEqual(empty.regions.map((r) => [r.groupId, r.grid.total]), [["g/0", 2], ["g/1", 1]]);
    near(empty.regions[1].tile.w * empty.regions[1].tile.d, 1);
  });
});

test("atlasTotals sums the estate rows' counts, a pending row adding nothing", async (t) => {
  const rows = [
    [[{ drawerCount: 5, roomCount: 2, wingCount: 1 }, { structurePending: true }, { drawerCount: 10, roomCount: 3, wingCount: 2 }],
      { drawers: 15, rooms: 5, wings: 3 }],
    [[], { drawers: 0, rooms: 0, wings: 0 }],
  ];
  for (const [estates, expected] of rows) await t.test(JSON.stringify(expected), () => assert.deepEqual(atlasTotals(estates), expected));
});

test("atlasSameHit matches kind, place and drawer index", async (t) => {
  const I = {}, W = {}, R = {};
  const rows = [
    [null, null, true], [{ kind: "wing", I, W }, null, false],
    [{ kind: "wing", I, W }, { kind: "wing", I, W, top: 3 }, true], [{ kind: "wing", I, W }, { kind: "room", I, W, R }, false],
    [{ kind: "drawer", I, W, R, i: 1 }, { kind: "drawer", I, W, R, i: 2 }, false],
    [{ kind: "room", I, W, R }, { kind: "room", I, W: {}, R }, false],
  ];
  for (const [p, q, expected] of rows) await t.test(`${p?.kind} ${q?.kind} ${expected}`, () => assert.equal(atlasSameHit(p, q), expected));
});

test("atlasSubject hands atlasDescribe the rows a pick lies in", async (t) => {
  const info = { id: "e-1", label: "estate-01" };
  const wing = { id: "w-1" }, room = { id: "r-1" }, drawer = { id: "d-1" };
  const none = { count: 0, src: [], dst: [], type: [], kind: [], lifecycle: [], contested: [], endorsed: [] };
  const I = { info };
  const W = { data: wing, state: "deferred" };
  const R = { data: room, open: { n: 1, edges: none, drawers: [drawer] } };
  const lines = [["tunnels", "none loaded"], ["contested", "0"], ["endorsed", "0"], ["fact edges", "0"], ["lattice", "0"]];
  const rows = [
    ["estate", { kind: "estate", I }, { kind: "estate", estate: info, wing: null, room: null }],
    ["deferred wing", { kind: "wing", I, W }, { kind: "wing", estate: info, wing, room: null, deferred: true }],
    ["closed room", { kind: "room", I, W, R: { data: room, open: null } }, { kind: "room", estate: info, wing, room }],
    ["open room", { kind: "room", I, W, R }, { kind: "room", estate: info, wing, room, open: { loaded: 1, edges: 0 } }],
    ["drawer", { kind: "drawer", I, W, R, i: 0 }, { kind: "drawer", estate: info, wing, room, drawer, edgeLines: lines }],
  ];
  for (const [label, hit, expected] of rows) await t.test(label, () => assert.deepEqual(atlasSubject(hit), expected));
});
