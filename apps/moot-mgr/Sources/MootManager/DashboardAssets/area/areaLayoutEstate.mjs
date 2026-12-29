import { atlasRecency } from "../atlas/atlasRecency.mjs";
import { areaConfig } from "./areaConfig.mjs";
import { areaPack } from "./areaPack.mjs";

// One estate's disc from its estates row and its level=wings payload. Each
// wing is a floor of radius sqrt(max(1, drawers) / packDensity), so its area
// is proportional to its drawers before its rooms arrive. Floors are packed
// largest first (ties by id) with a margin that grows with the wing, so
// neighbours read as separate. px, pz are a wing's centre in the estate's own
// frame; x, z its world centre once areaLayoutRow places the estate (until
// then the estate sits at the origin). u is the wing's recency against the
// payload's generatedTs (else now). Every wing carries the estate's lift, the
// room float height at recency 1, for areaLayoutRooms.
export function areaLayoutEstate(row, wingsPayload) {
  const nowMs = Date.parse(wingsPayload.generatedTs) || Date.now();
  const wings = (wingsPayload.wings || []).map((w) => ({
    id: w.id, data: w,
    r: Math.sqrt(Math.max(1, w.drawerCount | 0) / areaConfig.packDensity),
    px: 0, pz: 0, x: 0, z: 0, lift: 0,
    u: atlasRecency(Date.parse(w.lastActiveTs), nowMs),
    roomCount: w.roomCount | 0, drawerCount: w.drawerCount | 0,
  }));
  const circles = wings.map((wing) => ({ wing, r: wing.r * 1.05 + 0.8 }))
    .sort((a, b) => (b.r - a.r) || (a.wing.id < b.wing.id ? -1 : a.wing.id > b.wing.id ? 1 : 0));
  const radius = areaPack(circles) + 2;
  const lift = radius * areaConfig.lift;
  for (const { wing, x, y } of circles) {
    wing.px = wing.x = x;
    wing.pz = wing.z = y;
    wing.lift = lift;
  }
  return {
    id: row.id, row, nowMs, wings,
    wingById: new Map(wings.map((w) => [w.id, w])),
    wingBridges: Array.isArray(wingsPayload.wingBridges) ? wingsPayload.wingBridges : [],
    radius, lift, ox: 0, oz: 0,
  };
}
