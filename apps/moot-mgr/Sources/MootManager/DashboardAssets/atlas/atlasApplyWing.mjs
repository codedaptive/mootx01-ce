import { AtlasRectIndex } from "./AtlasRectIndex.mjs";
import { atlasBridges } from "./atlasBridges.mjs";
import { atlasCheckRoomsDone } from "./atlasCheckRoomsDone.mjs";
import { atlasConfig } from "./atlasConfig.mjs";
import { atlasCoverage } from "./atlasCoverage.mjs";
import { atlasLayoutChildren } from "./atlasLayoutChildren.mjs";
import { atlasLinkHeight } from "./atlasLinkHeight.mjs";
import { atlasNum } from "./atlasNum.mjs";
import { atlasRecency } from "./atlasRecency.mjs";
import { atlasRecencyColor } from "./atlasRecencyColor.mjs";
import { atlasSensClass } from "./atlasSensClass.mjs";
import { atlasStatus } from "./atlasStatus.mjs";
import { atlasTotals } from "./atlasTotals.mjs";

// Draws wing W's level=wing payload: its rooms as blocks on its plot (area
// their drawers, height their links, colour their recency), easing up while
// the aggregate eases down to a flat plot. Past the room cap an unfocused wing
// stays whole ("deferred").
export function atlasApplyWing(a, W, g) {
  if (W.state === "loaded") return;
  const rooms = (Array.isArray(g.rooms) ? g.rooms : []).filter((r) => r.wingId === W.id);
  if (!W.forced && a.roomLayer.count + rooms.length > atlasConfig.roomCap) {
    W.state = "deferred";
    atlasCheckRoomsDone(a);
    return;
  }
  const I = W.island;
  const keyed = rooms.map((r) => ({ key: r.id, drawerCount: r.drawerCount }));
  const rects = atlasLayoutChildren(keyed, W.rect, { mode: a.sizeMode, ...atlasConfig.roomLayout });
  const L = a.roomLayer;
  L.ensure(L.count + rooms.length);
  const t = a.u.uTime.value;
  W.roomStart = L.count;
  W.rooms = [];
  W.roomById = new Map();
  rooms.forEach((data, k) => {
    const R = { wing: W, data, id: data.id, rect: rects.get(data.id), local: k, open: null, opening: false,
      waiters: [], flyOnOpen: false, budgetKey: I.id + "\u0000" + data.id,
      height: atlasLinkHeight((data.tunnelCount || 0) + (data.kgFactCount || 0)),
      recency: atlasRecency(Date.parse(data.lastActiveTs), I.snapshotMs) };
    L.write(W.roomStart + k, R.rect, 0.02, R.height, t, atlasConfig.easeS, atlasRecencyColor(R.recency), R.recency,
      atlasSensClass(data), 0, atlasConfig.plotH);
    W.rooms.push(R);
    W.roomById.set(R.id, R);
    I.roomById.set(R.id, R);
    a.maxTop = Math.max(a.maxTop, R.height);
    W.maxRoomH = Math.max(W.maxRoomH, R.height);
  });
  L.count += rooms.length;
  W.roomIndex = new AtlasRectIndex(W.rooms.map((R) => ({ key: R.id, ...R.rect })));
  W.sortedRooms = [...W.rooms].sort((p, q) => q.rect.w * q.rect.d - p.rect.w * p.rect.d);
  W.roomBridges = Array.isArray(g.roomBridges) ? g.roomBridges : [];
  W.state = "loaded";
  a.wingLayer.animate(W.slot, atlasConfig.plotH, 1, t, atlasConfig.easeS);
  a.animUntil = Math.max(a.animUntil, t + atlasConfig.easeS);
  a.roomsLoaded += rooms.length;
  for (const resolve of W.waiters.splice(0)) resolve();
  if (a.focused === W) atlasBridges(a);
  atlasCoverage(a);
  atlasCheckRoomsDone(a);
  if (!a.roomsDone) {
    const total = atlasTotals([...a.islands.values()].map((x) => x.info)).rooms;
    atlasStatus(a, "Rooms " + atlasNum(a.roomsLoaded) + " / " + atlasNum(total) + " drawn…");
  }
  a.dirty = a.labelsDirty = true;
}
