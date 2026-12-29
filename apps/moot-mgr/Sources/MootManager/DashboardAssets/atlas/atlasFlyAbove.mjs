import { atlasConfig } from "./atlasConfig.mjs";
import { atlasFlyToRect } from "./atlasFlyToRect.mjs";

// The tallest block within rect grown by its own size: a camera framed above
// that height is never inside a neighbouring tower.
function localTop(a, rect) {
  const x0 = rect.x - rect.w, x1 = rect.x + 2 * rect.w, z0 = rect.z - rect.d, z1 = rect.z + 2 * rect.d;
  const outside = (r) => r.x > x1 || r.x + r.w < x0 || r.z > z1 || r.z + r.d < z0;
  const t = a.u.uTime.value;
  let top = 0;
  for (const I of a.islands.values()) {
    for (const W of I.wings) {
      if (outside(W.rect)) continue;
      if (W.state !== "loaded") { top = Math.max(top, W.height); continue; }
      for (const R of W.rooms) {
        if (!outside(R.rect)) top = Math.max(top, atlasConfig.plotH + a.roomLayer.heightAt(W.roomStart + R.local, t));
      }
    }
  }
  return top;
}

// Frames rect so the camera never ends inside a neighbouring tower: from above
// everything around it, or, among towers much taller than the rect is wide,
// almost straight down over the rect itself (no neighbour stands in a vertical
// line of sight, so the camera may drop between their walls).
export function atlasFlyAbove(a, rect, minTop, polar, az) {
  const top = Math.max(minTop, localTop(a, rect));
  if (top > 2 * Math.max(rect.w, rect.d)) return atlasFlyToRect(a, rect, minTop, atlasConfig.topPolar, az);
  return atlasFlyToRect(a, rect, top, polar, az);
}
