import { atlasHitAt } from "./atlasHitAt.mjs";

// The hit under stage point (sx, sy) in CSS px, or null. No GPU picking: the
// pointer ray is sampled at descending heights (denser near the ground, where
// most blocks are) and the first sample inside a block at or below that
// block's top is the hit. No layout is read, so the label pass can call it per label.
export function atlasPick(a, sx, sy) {
  if (sx < 0 || sy < 0 || sx >= a.width || sy >= a.height) return null;
  a.ndc.set((sx / a.width) * 2 - 1, -(sy / a.height) * 2 + 1);
  a.raycaster.setFromCamera(a.ndc, a.camera);
  const o = a.raycaster.ray.origin, d = a.raycaster.ray.direction;
  if (d.y > -1e-6) return null;
  const t = a.u.uTime.value;
  const top = a.maxTop + 0.25;
  const steps = 64;
  for (let s = 0; s <= steps; s++) {
    const f = 1 - s / steps;
    const h = top * f * f;
    const k = (h - o.y) / d.y;
    if (k < 0) continue;
    const hit = atlasHitAt(a, o.x + k * d.x, o.z + k * d.z, t);
    if (hit && hit.top >= h) return hit;
  }
  return null;
}
