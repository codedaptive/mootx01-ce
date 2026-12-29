import { areaConfig } from "./areaConfig.mjs";

// Places the shown estates (areaLayoutEstate models) in a row, left to right
// in the order given, estateGap * the largest radius apart, the row centred on
// the origin. Sets each estate's ox (oz = 0) and each wing's world x, z.
// Returns { halfWidth, maxR }: the row's half width and the largest radius (at
// least 1), which frame the home view.
export function areaLayoutRow(estates) {
  const maxR = Math.max(1, ...estates.map((e) => e.radius));
  const gap = areaConfig.estateGap * maxR;
  let cursor = 0;
  for (const e of estates) {
    e.ox = cursor + e.radius;
    cursor += 2 * e.radius + gap;
  }
  const total = Math.max(0, cursor - gap);
  for (const e of estates) {
    e.ox -= total / 2;
    e.oz = 0;
    for (const w of e.wings) { w.x = e.ox + w.px; w.z = e.oz + w.pz; }
  }
  return { halfWidth: total / 2, maxR };
}
