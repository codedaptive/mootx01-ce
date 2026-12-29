import { areaPalette } from "./areaPalette.mjs";

// The recency heat colour [r, g, b] of u in [0, 1] (atlasRecency), mixed
// linearly between the two palette stops around it; u outside [0, 1] reads as
// the nearer end.
export function areaHeat(u) {
  const stops = areaPalette.heat;
  const v = Math.max(0, Math.min(1, u));
  for (let i = 1; i < stops.length; i++) {
    const [u1, b] = stops[i];
    if (v > u1) continue;
    const [u0, a] = stops[i - 1];
    const t = (v - u0) / (u1 - u0);
    return [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
  }
  return stops[stops.length - 1][1];
}
