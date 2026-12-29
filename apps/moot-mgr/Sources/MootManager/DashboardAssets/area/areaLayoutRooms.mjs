import { atlasRecency } from "../atlas/atlasRecency.mjs";
import { areaPack } from "./areaPack.mjs";

// A wing's rooms (its level=wing payload's rows) packed inside its floor:
// each room a circle of radius sqrt(max(1, drawers)), largest at the centre
// (ties by id) and the single-drawer rooms as the outer halo, scaled so the
// pack fills wing.r * 0.94. A room floats at y = 0.3 + wing.lift * u, u its
// recency against nowMs, so recent rooms rise. Returns the rooms in packing
// order: [{ id, data, r, x, z, y, u }], x and z in world units.
export function areaLayoutRooms(wing, rooms, nowMs) {
  const circles = rooms.map((data) => ({ data, r: Math.sqrt(Math.max(1, data.drawerCount | 0)) }))
    .sort((a, b) => (b.r - a.r) || (a.data.id < b.data.id ? -1 : a.data.id > b.data.id ? 1 : 0));
  const scale = wing.r * 0.94 / (areaPack(circles) || 1);
  return circles.map(({ data, r, x, y }) => {
    const u = atlasRecency(Date.parse(data.lastActiveTs), nowMs);
    return { id: data.id, data, r: r * scale, x: wing.x + x * scale, z: wing.z + y * scale, y: 0.3 + wing.lift * u, u };
  });
}
