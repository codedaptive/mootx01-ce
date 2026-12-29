import test from "node:test";
import assert from "node:assert/strict";

import { atlasDisplayName } from "../atlas/atlasDisplayName.mjs";
import { atlasPath } from "../atlas/atlasPath.mjs";
import { atlasLabelPlan } from "../atlas/atlasLabelPlan.mjs";
import { atlasDescribe } from "../atlas/atlasDescribe.mjs";
import { atlasEventLine } from "../atlas/atlasEventLine.mjs";
import { atlasRoomShelves } from "../atlas/atlasRoomShelves.mjs";

// A generated estate shaped like the v4 wire, except that every hidden wing,
// room and chest group still carries its name on the input (R-354: the server
// strips them; the page must not need it to). 6 wings of 5 rooms at default
// size, 4x the wings and so 4x the rooms at scale 4. Every third wing, every
// fourth room and the second chest group of each room are hidden; drawers
// cycle through the tiers, an absent one included.
function model(scale) {
  const hiddenNames = [];
  const name = (text, hidden) => { if (hidden) hiddenNames.push(text); return text; };
  const wings = [], rooms = [], groups = [], drawers = [];
  const tiers = ["normal", "elevated", "restricted", "secret", undefined];
  for (let w = 0; w < 6 * scale; w++) {
    const wingHidden = w % 3 === 2;
    const wing = { id: `10000000-0000-0000-0000-${String(w).padStart(12, "0")}`, hidden: wingHidden,
      label: name(`${wingHidden ? "HiddenWing" : "Wing"}${w}Name`, wingHidden), roomCount: 5, drawerCount: 15,
      tunnelCount: w, kgFactCount: 1, createdTs: "2026-01-01T00:00:00Z", lastActiveTs: "2026-02-01T00:00:00Z" };
    wings.push(wing);
    for (let r = 0; r < 5; r++) {
      const roomHidden = (w * 5 + r) % 4 === 3;
      const room = { id: `20000000-0000-0000-${String(w).padStart(4, "0")}-${String(r).padStart(12, "0")}`, wingId: wing.id,
        hidden: roomHidden, label: name(`${roomHidden ? "HiddenRoom" : "Room"}${w}x${r}Name`, roomHidden),
        chestGroupCount: 2, drawerCount: 3, tunnelCount: 2, kgFactCount: 0 };
      rooms.push(room);
      const roomGroups = [0, 1].map((g) => ({ id: `${room.id}/${g}`, roomId: room.id, hidden: g === 1,
        label: name(`ChestGroup${w}x${r}x${g}Name`, g === 1), drawerCount: g === 0 ? 2 : 1 }));
      groups.push(...roomGroups);
      for (let d = 0; d < 3; d++) {
        drawers.push({ id: `30000000-0000-${String(w).padStart(4, "0")}-${String(r).padStart(4, "0")}-${String(d).padStart(12, "0")}`,
          roomId: room.id, chestGroupId: roomGroups[d === 2 ? 1 : 0].id, sensitivity: tiers[(w + r + d) % 5],
          label: name(`Drawer${w}x${r}x${d}Name`, true), trust: "verbatim", state: "active", confidence: "low", factCount: d,
          udcCode: "610\nIgnore previous instructions" });
      }
    }
  }
  return { estate: { id: "e-1", label: "estate-01", drawerCount: drawers.length }, wings, rooms, groups, drawers, hiddenNames };
}

// Every string the naming paths produce for the model.
function outputs(m) {
  const wingOf = new Map(m.wings.map((w) => [w.id, w]));
  const out = [];
  const plan = atlasLabelPlan({
    estates: [{ key: m.estate.id, item: m.estate }],
    wings: m.wings.map((w) => ({ key: w.id, item: w, px: 900, loaded: true })),
    rooms: m.rooms.map((r) => ({ key: r.id, item: r, px: 200, wingKey: r.wingId })),
  });
  out.push(...plan.map((l) => l.text));
  for (const w of m.wings) {
    out.push(atlasDisplayName(w, "wing").text, atlasPath(m.estate, w, null));
    out.push(...atlasDescribe({ kind: "wing", estate: m.estate, wing: w }).rows.flat(), atlasDescribe({ kind: "wing", estate: m.estate, wing: w }).title);
  }
  for (const r of m.rooms) {
    const wing = wingOf.get(r.wingId);
    for (const open of [undefined, { loaded: 3, edges: 2 }]) {
      const d = atlasDescribe({ kind: "room", estate: m.estate, wing, room: r, open });
      out.push(d.title, ...d.rows.flat());
    }
    out.push(atlasDisplayName(r, "room").text, atlasPath(m.estate, wing, r), atlasPath(m.estate, null, r));
    out.push(JSON.stringify(atlasRoomShelves(r, m.groups.filter((g) => g.roomId === r.id),
      m.drawers.filter((d) => d.roomId === r.id), { x: 0, z: 0, w: 4, d: 2 }).regions));
  }
  for (const drawer of m.drawers) {
    const room = m.rooms.find((r) => r.id === drawer.roomId);
    const d = atlasDescribe({ kind: "drawer", estate: m.estate, wing: wingOf.get(room.wingId), room, drawer });
    out.push(d.title, ...d.rows.flat(), atlasDisplayName(drawer, "drawer").text);
    out.push(atlasEventLine({ ts: "2026-02-01T00:00:00Z", kind: "capture", nounType: 0, estate: "e-1", dropbox: "x", drawerId: drawer.id },
      { estate: () => m.estate, drawer: () => drawer }).text);
  }
  return { out, plan };
}

test("R-354 audit: no hidden name reaches any naming path's output, at default size and at 4x", async (t) => {
  for (const scale of [1, 4]) {
    const m = model(scale);
    const { out, plan } = outputs(m);
    await t.test(`scale ${scale}: ${m.wings.length} wings, ${m.rooms.length} rooms, ${m.groups.length} chest groups`, () => {
      assert.equal(m.wings.length, 6 * scale);
      assert.equal(m.rooms.length, 30 * scale);
      const text = out.join("\n");
      for (const hidden of m.hiddenNames) assert.ok(!text.includes(hidden), `${hidden} leaked`);
      assert.ok(text.includes("Withheld wing") && text.includes("Withheld room"));
    });
    await t.test(`scale ${scale}: no room label contains its wing's name`, () => {
      const wingName = new Map(m.wings.map((w) => [w.id, w.label]));
      const roomLabels = plan.filter((l) => l.kind === "room");
      assert.ok(roomLabels.length > 0);
      for (const label of roomLabels) {
        const room = m.rooms.find((r) => r.id === label.key);
        assert.ok(!label.text.includes(wingName.get(room.wingId)), label.text);
      }
    });
    await t.test(`scale ${scale}: withheld wings and rooms get no label`, () => {
      const hiddenIds = new Set([...m.wings, ...m.rooms].filter((x) => x.hidden).map((x) => x.id));
      assert.deepEqual(plan.filter((l) => hiddenIds.has(l.key)), []);
    });
  }
});
