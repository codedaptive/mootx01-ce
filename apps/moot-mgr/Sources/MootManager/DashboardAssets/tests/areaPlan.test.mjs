import test from "node:test";
import assert from "node:assert/strict";

import { areaRoomPlan } from "../area/areaRoomPlan.mjs";
import { areaPlace } from "../area/areaPlace.mjs";
import { areaProject } from "../area/areaProject.mjs";
import { areaArcBuffer } from "../area/areaArcBuffer.mjs";
import { areaArc } from "../area/areaArc.mjs";
import { areaPick } from "../area/areaPick.mjs";

function nearAll(actual, expected, tolerance = 1e-6) {
  assert.equal(actual.length, expected.length);
  Array.from(actual).forEach((v, i) => assert.ok(Math.abs(v - expected[i]) <= tolerance, `${Array.from(actual)} != ${expected}`));
}

test("areaRoomPlan holds the largest readable rooms inside the budget, pinned first", async (t) => {
  const room = (key, screenPx, cost, pinned = false) => ({ key, screenPx, cost, pinned });
  const tight = { maxRooms: 6, maxDrawers: 100, minScreenPx: 70, minSpacingPx: 0 };
  const rows = [
    // Default budget: 100 px over 2,000 drawers spaces them 3.96 px apart (under 7), 200 px 7.93.
    ["size and spacing rule", [room("k1", 100, 2000), room("k2", 200, 2000), room("k3", 69, 1), room("k4", 70, 1)], undefined, ["k2", "k4"]],
    ["largest on screen first", [room("a", 80, 10), room("b", 120, 10), room("c", 90, 10)], undefined, ["b", "c", "a"]],
    ["ties by key", [room("b", 80, 10), room("a", 80, 10)], undefined, ["a", "b"]],
    ["at most 6 rooms", "abcdefg".split("").map((k, i) => room(k, 100 + i, 1)), undefined, ["g", "f", "e", "d", "c", "b"]],
    ["drawer budget skips what does not fit", [room("a", 300, 60), room("b", 200, 50), room("c", 100, 40)], tight, ["a", "c"]],
    ["pinned first, whatever its size and the budget", [room("a", 300, 60), room("p", 10, 90, true)], tight, ["p"]],
    ["pinned counts against maxRooms", [room("a", 300, 1), room("p", 0, 1, true)], { ...tight, maxRooms: 1 }, ["p"]],
    ["none", [], undefined, []],
  ];
  for (const [name, candidates, budget, keys] of rows) {
    await t.test(name, () => assert.deepEqual(areaRoomPlan(candidates, budget), keys));
  }
});

test("areaPlace shows the place's hosted estates, else the primary", async (t) => {
  const rows3 = [{ id: "E1" }, { id: "E2", primary: true }, { id: "E3" }];
  const rows = [
    ["no place", rows3, null, { estates: ["E2"], wing: null, room: null }],
    ["hosted estates in row order, wing and room kept", rows3, { estates: ["E3", "E1"], wing: "w", room: "r" }, { estates: ["E1", "E3"], wing: "w", room: "r" }],
    ["one hosted of two", rows3, { estates: ["E3", "ZZ"], wing: "w", room: null }, { estates: ["E3"], wing: "w", room: null }],
    ["none hosted: primary, place dropped", rows3, { estates: ["ZZ"], wing: "w", room: "r" }, { estates: ["E2"], wing: null, room: null }],
    ["no primary: the first", [{ id: "E1" }, { id: "E2" }], { estates: [] }, { estates: ["E1"], wing: null, room: null }],
    ["wing and room absent", rows3, { estates: ["E1"] }, { estates: ["E1"], wing: null, room: null }],
    ["no rows", [], { estates: ["E1"], wing: "w", room: "r" }, { estates: [], wing: null, room: null }],
  ];
  for (const [name, hosted, place, expected] of rows) await t.test(name, () => assert.deepEqual(areaPlace(hosted, place), expected));
});

test("areaProject maps a point through the matrix to stage px", async (t) => {
  const identity = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];
  // Column-major: w = -z (element 11), x shifted by 1 (element 12).
  const perspective = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, -1, 1, 0, 0, 0];
  const rows = [
    ["origin at the centre", identity, [0, 0, 0], { x: 100, y: 50, w: 1 }],
    ["up and right", identity, [0.5, 0.5, 3], { x: 150, y: 25, w: 1 }],
    ["depth 4", perspective, [2, 1, -4], { x: 175, y: 37.5, w: 4 }],
    ["behind the camera", perspective, [0, 0, 2], { x: 50, y: 50, w: -2 }],
  ];
  for (const [name, e, [x, y, z], expected] of rows) {
    await t.test(name, () => {
      const out = {};
      assert.equal(areaProject(e, 200, 100, x, y, z, out), out);
      assert.deepEqual(out, expected);
    });
  }
});

test("areaArc appends a quadratic arc of 2 x segs vertices", async (t) => {
  await t.test("the buffer holds 2 vertices per segment", () => {
    const b = areaArcBuffer(3);
    assert.deepEqual([b.n, b.pos.length, b.col.length, b.dash.length, b.style.length, b.ends.length], [0, 18, 24, 6, 6, 12]);
  });
  await t.test("flat ends: the midpoint rises lift / 2", () => {
    const b = areaArcBuffer(2);
    areaArc(b, [0, 0, 0], [4, 0, 0], 2, 2, [1, 0.5, 0.25], 0.8, 1, [3, 7], 0);
    assert.equal(b.n, 4);
    nearAll(b.pos, [0, 0, 0, 2, 1, 0, 2, 1, 0, 4, 0, 0]);
    nearAll(b.col, [1, 0.5, 0.25, 0.8, 1, 0.5, 0.25, 0.8, 1, 0.5, 0.25, 0.8, 1, 0.5, 0.25, 0.8]);
    nearAll(b.style, [1, 1, 1, 1]); nearAll(b.ends, [3, 7, 3, 7, 3, 7, 3, 7]); nearAll(b.dash, [0, 0, 0, 0]);
  });
  await t.test("dash periods along chord plus lift", () => {
    const b = areaArcBuffer(2);
    areaArc(b, [0, 0, 0], [4, 0, 0], 2, 2, [1, 1, 1], 1, 0, [0, 0], 3);
    nearAll(b.dash, [0, 1, 1, 2]);
  });
  await t.test("lift is above the higher end, and arcs append", () => {
    const b = areaArcBuffer(4);
    areaArc(b, [0, 0, 0], [4, 0, 0], 2, 2, [1, 1, 1], 1, 0, [0, 0], 0);
    areaArc(b, [0, 1, 0], [2, 3, 0], 1, 2, [1, 1, 1], 1, 0, [0, 0], 0);
    assert.equal(b.n, 8);
    nearAll(b.pos.subarray(12, 24), [0, 1, 0, 1, 3, 0, 1, 3, 0, 2, 3, 0]);
  });
});

test("areaPick: open drawers first, then rooms over wings", async (t) => {
  // Top-down: stage x is world x, stage y is world z, depth 1.
  const flat = (x, y, z) => ({ x, y: z, w: 1 });
  const behind = () => ({ x: 0, y: 0, w: -1 });
  const big = { x: 100, y: 0, z: 100, r: 30 }, small = { x: 102, y: 0, z: 100, r: 5 }, side = { x: 140, y: 0, z: 100, r: 8 };
  const wing = { x: 100, z: 100, r: 50, rooms: [big, small, side] };
  const bare = { x: 400, z: 100, r: 50, rooms: null };
  const narrow = { x: 700, z: 100, r: 20, rooms: [{ x: 700, y: 0, z: 100, r: 5 }] };
  const layer = { fade: 1, n: 2, pos: Float32Array.from([140, 0, 100, 160, 0, 160]), size: Float32Array.from([1, 2]) };
  const model = (extra) => ({ kCss: 1, layers: [], wings: [wing, bare, narrow], ...extra });
  const rows = [
    ["a drawer over its room (4 px minimum)", model({ layers: [layer] }), flat, 143, 100, { kind: "drawer", layer, i: 0 }],
    ["a faded-in layer under 0.3 is skipped", model({ layers: [{ ...layer, fade: 0.2 }] }), flat, 143, 100, { kind: "room", room: side, wing }],
    ["the small near room over the big one", model(), flat, 102, 100, { kind: "room", room: small, wing }],
    ["the big room", model(), flat, 80, 100, { kind: "room", room: big, wing }],
    ["the wing outside its rooms", model(), flat, 100, 140, { kind: "wing", wing }],
    ["a wing with no rooms yet", model(), flat, 410, 100, { kind: "wing", wing: bare }],
    ["rooms of a narrow wing are not tried", model(), flat, 700, 100, { kind: "wing", wing: narrow }],
    ["a room wider than 4,000 px is skipped", { kCss: 100, layers: [], wings: [{ x: 0, z: 0, r: 50, rooms: [{ x: 0, y: 0, z: 0, r: 45 }] }] }, flat, 0, 0, "wing"],
    ["nothing there", model(), flat, 1000, 1000, null],
    ["behind the camera", model({ layers: [layer] }), behind, 0, 0, null],
  ];
  for (const [name, m, project, x, y, expected] of rows) {
    await t.test(name, () => {
      const hit = areaPick(m, project, x, y);
      if (expected === "wing") assert.deepEqual([hit.kind, hit.wing], ["wing", m.wings[0]]);
      else assert.deepEqual(hit, expected);
    });
  }
});
