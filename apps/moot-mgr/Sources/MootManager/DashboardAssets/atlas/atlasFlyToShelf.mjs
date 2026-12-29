import { atlasCameraFor } from "./atlasCameraFor.mjs";
import { atlasConfig } from "./atlasConfig.mjs";
import { atlasFlyToRect } from "./atlasFlyToRect.mjs";
import { atlasHitAt } from "./atlasHitAt.mjs";

// True when no block but R rises above the line from rect's centre on the
// ground to pos (48 samples).
function clearView(a, rect, R, pos) {
  const cx = rect.x + rect.w / 2, cz = rect.z + rect.d / 2, t = a.u.uTime.value;
  for (let s = 1; s <= 48; s++) {
    const f = s / 48;
    const hit = atlasHitAt(a, cx + (pos.x - cx) * f, cz + (pos.z - cz) * f, t);
    if (hit && hit.R !== R && hit.top >= pos.y * f) return false;
  }
  return true;
}

// Frames open room R's shelves, the long side across the screen: one region's
// loaded shelf, or the whole floor when it has chest groups. When framing all
// of it would draw a cell under atlasConfig.shelfCellPx, the middle is framed
// at that cell size and the rest is a drag away. The view is the first steep
// one in atlasConfig.shelfPolars from which no other block stands between the
// camera and the centre; failing all of them, from straight above.
export function atlasFlyToShelf(a, R) {
  const { regions } = R.open.shelves;
  const g = regions.length === 1 ? regions[0].grid : regions.reduce((box, r) => union(box, r.tile), null);
  const alongX = g.w >= g.d;
  const cell = Math.min(...regions.map((r) => Math.min(r.grid.cellW, r.grid.cellD) || Infinity));
  const long = Math.min(alongX ? g.w : g.d, (Number.isFinite(cell) ? cell : 0.1) * 0.9 * a.width / atlasConfig.shelfCellPx);
  const rect = alongX ? { x: g.x + (g.w - long) / 2, z: g.z, w: long, d: g.d }
    : { x: g.x, z: g.z + (g.d - long) / 2, w: g.w, d: long };
  const base = alongX ? 0 : Math.PI / 2;
  for (const polar of atlasConfig.shelfPolars) {
    for (const az of [base, base + Math.PI]) {
      if (clearView(a, rect, R, atlasCameraFor(a, rect, atlasConfig.shelfH, polar, az).pos)) {
        return atlasFlyToRect(a, rect, atlasConfig.shelfH, polar, az);
      }
    }
  }
  return atlasFlyToRect(a, rect, atlasConfig.shelfH, atlasConfig.topPolar, base);
}

function union(box, r) {
  if (!box) return { x: r.x, z: r.z, w: r.w, d: r.d };
  const x = Math.min(box.x, r.x), z = Math.min(box.z, r.z);
  return { x, z, w: Math.max(box.x + box.w, r.x + r.w) - x, d: Math.max(box.z + box.d, r.z + r.d) - z };
}
