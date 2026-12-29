import { atlasProject } from "./atlasProject.mjs";

// Screen width in CSS px of rect's top face at height y (its four corners
// projected), 0 when a corner is off the depth range.
export function atlasScreenWidth(a, rect, y) {
  const p = a.proj;
  let x0 = Infinity, x1 = -Infinity, ok = 1;
  for (let c = 0; c < 4; c++) {
    atlasProject(a, rect.x + (c & 1 ? rect.w : 0), y, rect.z + (c & 2 ? rect.d : 0), p);
    ok &= p[2];
    x0 = Math.min(x0, p[0]);
    x1 = Math.max(x1, p[0]);
  }
  return ok ? x1 - x0 : 0;
}
