import { atlasFrame } from "./atlasFrame.mjs";

// Asks for one animation frame for a live run, unless one is already asked
// for. Frames are drawn on demand: nothing runs while nothing changes.
export function atlasWake(a) {
  if (a.alive && !a.raf) a.raf = requestAnimationFrame((now) => atlasFrame(a, now));
}
