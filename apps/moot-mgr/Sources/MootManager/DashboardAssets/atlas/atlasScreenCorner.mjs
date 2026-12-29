import { atlasProject } from "./atlasProject.mjs";

// The corner of rect's top face at height y that is top-left on screen
// (smallest x + y), in stage px, or null when a corner is off the depth range.
export function atlasScreenCorner(a, rect, y) {
  const p = a.proj;
  let best = null;
  for (let c = 0; c < 4; c++) {
    atlasProject(a, rect.x + (c & 1 ? rect.w : 0), y, rect.z + (c & 2 ? rect.d : 0), p);
    if (!p[2]) return null;
    if (!best || p[0] + p[1] < best[0] + best[1]) best = [p[0], p[1]];
  }
  return best;
}
