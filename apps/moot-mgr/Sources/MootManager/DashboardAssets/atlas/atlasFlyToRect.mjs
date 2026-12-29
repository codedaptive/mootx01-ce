import { atlasCameraFor } from "./atlasCameraFor.mjs";
import { atlasWake } from "./atlasWake.mjs";

// Flies the camera to frame rect's box (up to height) from polar, at azimuth
// az (null: the current one); resolves when the flight ends or another
// replaces it.
export function atlasFlyToRect(a, rect, height, polar, az) {
  const off = a.tmp.copy(a.camera.position).sub(a.controls.target);
  const to = atlasCameraFor(a, rect, height, polar, az == null ? Math.atan2(off.x, off.z) : az);
  if (a.fly) for (const resolve of a.fly.waiters.splice(0)) resolve();
  const fly = { t0: performance.now(), fromP: a.camera.position.clone(), fromT: a.controls.target.clone(), to, waiters: [] };
  a.fly = fly;
  a.flyDone = new Promise((resolve) => fly.waiters.push(resolve));
  atlasWake(a);
  return a.flyDone;
}
