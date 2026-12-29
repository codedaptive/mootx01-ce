import { AtlasRectIndex } from "./AtlasRectIndex.mjs";
import { atlasBridges } from "./atlasBridges.mjs";
import { atlasConfig } from "./atlasConfig.mjs";
import { atlasCoverage } from "./atlasCoverage.mjs";
import { atlasFocusWing } from "./atlasFocusWing.mjs";
import { atlasLayoutChildren } from "./atlasLayoutChildren.mjs";
import { atlasLinkHeight } from "./atlasLinkHeight.mjs";
import { atlasOpenAndFly } from "./atlasOpenAndFly.mjs";
import { atlasPumpWings } from "./atlasPumpWings.mjs";
import { atlasRecency } from "./atlasRecency.mjs";
import { atlasRecencyColor } from "./atlasRecencyColor.mjs";
import { atlasRenderInspector } from "./atlasRenderInspector.mjs";
import { atlasSelect } from "./atlasSelect.mjs";
import { atlasSensClass } from "./atlasSensClass.mjs";
import { atlasWingLoadOrder } from "./atlasWingLoadOrder.mjs";

// The place a mount asked for: once its wing's island has loaded, focus the
// wing, then select and open the room. A wing no selected island has is dropped.
function arrive(a, I) {
  const p = a.pending;
  const W = p && I.wingById.get(p.wing);
  if (!W) {
    if (p && [...a.islands.values()].every((x) => x.ready)) a.pending = null;
    return;
  }
  a.pending = null;
  atlasSelect(a, { kind: "wing", I, W });
  atlasFocusWing(a, W).then(() => {
    const R = p.room && W.roomById ? W.roomById.get(p.room) : null;
    if (!R || !a.alive) return;
    atlasSelect(a, { kind: "room", I, W, R });
    atlasOpenAndFly(a, R);
  });
}

// Draws island I's level=wings payload: one aggregate block per wing (area its
// drawers, height its links, colour its recency against the snapshot's
// generatedTs), rising district by district, largest first; then queues the
// wings' level=wing loads in that order.
export function atlasApplyWings(a, I, g) {
  I.snapshotMs = Date.parse(g.generatedTs);
  const wings = Array.isArray(g.wings) ? g.wings : [];
  const keyed = wings.map((w) => ({ key: w.id, drawerCount: w.drawerCount }));
  const rects = atlasLayoutChildren(keyed, I.rect, { mode: a.sizeMode, ...atlasConfig.wingLayout });
  const L = a.wingLayer;
  L.ensure(L.count + wings.length);
  const t = a.u.uTime.value;
  const order = atlasWingLoadOrder(keyed);
  const rank = new Map(order.map((id, i) => [id, i]));
  for (const data of wings) {
    const W = { island: I, data, id: data.id, rect: rects.get(data.id), slot: L.count++, rooms: null, roomById: null,
      roomIndex: null, roomStart: 0, roomBridges: [], sortedRooms: null, state: "aggregate", focusAt: 0, waiters: [],
      maxRoomH: 0, forced: false, height: atlasLinkHeight((data.tunnelCount || 0) + (data.kgFactCount || 0)),
      recency: atlasRecency(Date.parse(data.lastActiveTs), I.snapshotMs) };
    const delay = 0.35 * rank.get(W.id) / Math.max(1, wings.length);
    L.write(W.slot, W.rect, 0.02, W.height, t + delay, atlasConfig.riseS, atlasRecencyColor(W.recency), W.recency,
      atlasSensClass(data), 0, 0);
    I.wings.push(W);
    I.wingById.set(W.id, W);
    a.maxTop = Math.max(a.maxTop, W.height);
  }
  a.animUntil = Math.max(a.animUntil, t + atlasConfig.riseS + 0.35);
  I.wingIndex = new AtlasRectIndex(I.wings.map((W) => ({ key: W.id, ...W.rect })));
  I.wingBridges = Array.isArray(g.wingBridges) ? g.wingBridges : [];
  I.ready = true;
  a.wingsLoaded += wings.length;
  for (const id of order) a.wingQueue.push(I.wingById.get(id));
  atlasBridges(a);
  atlasPumpWings(a);
  atlasCoverage(a);
  atlasRenderInspector(a);
  arrive(a, I);
  a.dirty = a.labelsDirty = true;
}
