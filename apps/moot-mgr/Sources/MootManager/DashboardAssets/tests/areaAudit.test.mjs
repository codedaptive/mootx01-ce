import test from "node:test";
import assert from "node:assert/strict";

import { atlasDisplayName } from "../atlas/atlasDisplayName.mjs";
import { atlasPath } from "../atlas/atlasPath.mjs";
import { atlasLabelPlan } from "../atlas/atlasLabelPlan.mjs";
import { atlasDescribe } from "../atlas/atlasDescribe.mjs";
import { atlasEventLine } from "../atlas/atlasEventLine.mjs";
import { areaLayoutEstate } from "../area/areaLayoutEstate.mjs";
import { areaLayoutRow } from "../area/areaLayoutRow.mjs";
import { areaLayoutRooms } from "../area/areaLayoutRooms.mjs";
import { areaLayoutChests } from "../area/areaLayoutChests.mjs";
import { areaLabelInput } from "../area/areaLabelInput.mjs";
import { areaRoomStats } from "../area/areaRoomStats.mjs";
import { areaDescribe } from "../area/areaDescribe.mjs";

// A generated estate shaped like the v4 wire, except that every hidden wing,
// room and chest group still carries its name on the input (R-354: the server
// strips them; the page must not need it to). 6 wings of 5 rooms at default
// size, 4x the wings and so 4x the rooms at scale 4. Every third wing, every
// fourth room and the second chest group of each room are hidden; drawers
// cycle through the tiers, an absent one included. secret collects the names
// and ids that no text may hold: every hidden name, and the id of every
// withheld wing, room, chest group and drawer.
function model(scale) {
  const secret = [];
  const hide = (text, hidden) => { if (hidden) secret.push(text); return text; };
  const wings = [], rooms = [], groups = [], drawers = [], edges = [];
  const tiers = ["normal", "elevated", "restricted", "secret", undefined];
  const ts = "2026-02-01T00:00:00Z";
  for (let w = 0; w < 6 * scale; w++) {
    const hidden = w % 3 === 2;
    const wing = { id: hide(`10000000-0000-0000-0000-${String(w).padStart(12, "0")}`, hidden), hidden,
      label: hide(`${hidden ? "HiddenWing" : "Wing"}${w}Name`, hidden), roomCount: 5, drawerCount: 15,
      tunnelCount: w, kgFactCount: 1, createdTs: ts, lastActiveTs: ts };
    wings.push(wing);
    for (let r = 0; r < 5; r++) {
      const roomHidden = (w * 5 + r) % 4 === 3;
      const id = `20000000-0000-0000-${String(w).padStart(4, "0")}-${String(r).padStart(12, "0")}`;
      const room = { id: hide(id, roomHidden), wingId: wing.id, hidden: roomHidden,
        label: hide(`${roomHidden ? "HiddenRoom" : "Room"}${w}x${r}Name`, roomHidden),
        chestGroupCount: 2, drawerCount: 3, tunnelCount: 2, kgFactCount: 0, lastActiveTs: ts };
      rooms.push(room);
      const roomGroups = [0, 1].map((g) => ({ id: hide(`${id}/${g}`, g === 1), roomId: id, hidden: g === 1,
        label: hide(`ChestGroup${w}x${r}x${g}Name`, g === 1), drawerCount: g === 0 ? 2 : 1 }));
      groups.push(...roomGroups);
      const ids = [0, 1, 2].map((d) => `30000000-0000-${String(w).padStart(4, "0")}-${String(r).padStart(4, "0")}-${String(d).padStart(12, "0")}`);
      ids.forEach((drawerId, d) => {
        const drawer = { id: drawerId, roomId: id, chestGroupId: roomGroups[d === 2 ? 1 : 0].id, sensitivity: tiers[(w + r + d) % 5],
          label: hide(`Drawer${w}x${r}x${d}Name`, true), trust: "verbatim", state: "active", confidence: "low",
          factCount: d, communityId: d, lastActiveTs: ts };
        if (atlasDisplayName(drawer, "drawer").withheld) secret.push(drawerId);
        drawers.push(drawer);
      });
      edges.push({ source: ids[0], target: ids[1], edgeType: "tunnel", kind: "validates", lifecycle: "active" },
        { source: ids[1], target: ids[2], edgeType: "kgFact" });
    }
  }
  const estate = { id: "e-1", label: "estate-01", primary: true, drawerCount: drawers.length };
  return { estate, wings, rooms, groups, drawers, edges, secret };
}

// The model laid out as the area map does, linked as the run links it (wing to
// estate, room to wing, estate and run key).
function layout(m) {
  const e = areaLayoutEstate(m.estate, { generatedTs: "2026-03-01T00:00:00Z", wings: m.wings });
  areaLayoutRow([e]);
  for (const wing of e.wings) {
    wing.estate = e;
    wing.rooms = areaLayoutRooms(wing, m.rooms.filter((r) => r.wingId === wing.id), e.nowMs)
      .map((room) => Object.assign(room, { wing, estate: e, key: e.id + "|" + room.id }));
  }
  return e;
}

// Lays the model out and returns every string its text paths produce, with
// the label plan.
function outputs(m) {
  const e = layout(m);
  const plan = atlasLabelPlan(areaLabelInput([e], (kind) => (kind === "wing" ? 900 : 200)));
  const out = plan.map((l) => l.text);
  const of = (rows, key, value) => rows.filter((row) => row[key] === value);
  for (const wing of e.wings) {
    const d = atlasDescribe({ kind: "wing", estate: m.estate, wing: wing.data });
    out.push(d.title, ...d.rows.flat(), atlasPath(m.estate, wing.data, null));
    for (const room of wing.rooms) {
      const drawers = of(m.drawers, "roomId", room.id);
      const roomEdges = m.edges.filter((x) => drawers.some((dr) => dr.id === x.source));
      const stats = areaRoomStats(drawers, roomEdges);
      out.push(JSON.stringify(Object.entries(stats).map(([k, v]) => [k, v instanceof Map ? [...v] : v])));
      for (const open of [undefined, { loaded: drawers.length, edges: roomEdges.length }]) {
        const r = atlasDescribe({ kind: "room", estate: m.estate, wing: wing.data, room: room.data, open });
        out.push(r.title, ...r.rows.flat());
      }
      const chests = areaLayoutChests(room, of(m.groups, "roomId", room.id), drawers);
      for (const region of chests.regions) assert.deepEqual(Object.keys(region).sort(), ["hidden", "id", "r", "x", "z"]);
      for (const drawer of drawers) {
        const d = atlasDescribe({ kind: "drawer", estate: m.estate, wing: wing.data, room: room.data, drawer });
        out.push(d.title, ...d.rows.flat());
        const lookup = { estate: () => m.estate, drawer: () => drawer };
        out.push(atlasEventLine({ ts: "2026-03-01T00:00:00Z", kind: "capture", estate: "e-1", drawerId: drawer.id }, lookup).text);
      }
    }
  }
  return { out, plan, e };
}

test("R-354 audit: no hidden name and no withheld id reaches the area map's text, at default size and at 4x", async (t) => {
  for (const scale of [1, 4]) {
    const m = model(scale);
    const { out, plan, e } = outputs(m);
    await t.test(`scale ${scale}: ${m.wings.length} wings, ${m.rooms.length} rooms, ${m.drawers.length} drawers`, () => {
      assert.equal(e.wings.length, 6 * scale);
      assert.equal(e.wings.reduce((n, w) => n + w.rooms.length, 0), 30 * scale);
      const text = out.join("\n");
      for (const hidden of m.secret) assert.ok(!text.includes(hidden), `${hidden} leaked`);
      assert.ok(text.includes("Withheld wing") && text.includes("Withheld room") && text.includes("Secret drawer"));
    });
    await t.test(`scale ${scale}: no room text contains its wing's name`, () => {
      const wingName = new Map(m.wings.map((w) => [w.id, w.label]));
      const roomLabels = plan.filter((l) => l.kind === "room");
      assert.ok(roomLabels.length > 0);
      for (const room of m.rooms) {
        const texts = [atlasDisplayName(room, "room").text, ...roomLabels.filter((l) => l.key === room.id).map((l) => l.text)];
        for (const text of texts) assert.ok(!text.includes(wingName.get(room.wingId)), text);
      }
    });
    await t.test(`scale ${scale}: withheld wings and rooms get no label`, () => {
      const hiddenIds = new Set([...m.wings, ...m.rooms].filter((x) => x.hidden).map((x) => x.id));
      assert.ok(hiddenIds.size > 0);
      assert.deepEqual(plan.filter((l) => hiddenIds.has(l.key)), []);
    });
  }
});

test("R-354 audit: areaDescribe shows no id of any item and no hidden name, at default size and at 4x", async (t) => {
  for (const scale of [1, 4]) {
    const m = model(scale);
    const e = layout(m);
    // Every room open, as an open layer the run keeps, so each drawer can be described.
    const layers = new Map();
    for (const wing of e.wings) for (const room of wing.rooms) {
      const drawers = m.drawers.filter((d) => d.roomId === room.id);
      layers.set(room.key, { room, n: drawers.length, drawers, edgeCount: 2, tunnelDeg: [1, 1, 0], kgDeg: [0, 1, 1] });
    }
    const ids = [m.estate.id, ...m.wings.map((w) => w.id), ...m.rooms.map((r) => r.id), ...m.groups.map((g) => g.id), ...m.drawers.map((d) => d.id)];
    const forbidden = [...new Set([...ids, ...m.secret])];
    const pick = (kind, hidden) => e.wings.flatMap((w) => (kind === "wing" ? [w] : w.rooms)).find((x) => x.data.hidden === hidden);
    const drawerHit = (withheld) => [...layers.values()].flatMap((layer) => layer.drawers.map((d, i) => ({ layer, i, d })))
      .find(({ d }) => atlasDisplayName(d, "drawer").withheld === withheld);
    const rows = [
      ["estate", { kind: "estate", estate: e }, "estate-01"],
      ["visible wing", { kind: "wing", wing: pick("wing", false) }, null],
      ["hidden wing", { kind: "wing", wing: pick("wing", true) }, "Withheld wing"],
      ["visible room", { kind: "room", room: pick("room", false), wing: pick("room", false).wing }, null],
      ["hidden room", { kind: "room", room: pick("room", true), wing: pick("room", true).wing }, "Withheld room"],
      ["visible drawer", { kind: "drawer", ...drawerHit(false) }, "Drawer"],
      ["withheld drawer", { kind: "drawer", ...drawerHit(true) }, null],
    ];
    for (const [name, item, title] of rows) {
      await t.test(`scale ${scale}: ${name}`, () => {
        for (const open of [new Map(), layers]) {
          const d = areaDescribe({ layers: open }, item);
          if (title) assert.equal(d.title, title);
          assert.deepEqual(d.rows.filter(([key]) => key === "id"), []);
          const text = [d.title, ...d.rows.flat()].join("\n");
          for (const s of forbidden) assert.ok(!text.includes(s), `${s} shown`);
        }
      });
    }
  }
});
