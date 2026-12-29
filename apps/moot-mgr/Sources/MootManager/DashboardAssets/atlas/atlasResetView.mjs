import { atlasCameraFor } from "./atlasCameraFor.mjs";
import { atlasConfig } from "./atlasConfig.mjs";
import { atlasFlyToRect } from "./atlasFlyToRect.mjs";
import { atlasWake } from "./atlasWake.mjs";

// The rect around every island (a 100-unit square around the origin when there is none).
function allRect(a) {
  let x0 = Infinity, z0 = Infinity, x1 = -Infinity, z1 = -Infinity;
  for (const I of a.islands.values()) {
    x0 = Math.min(x0, I.rect.x); z0 = Math.min(z0, I.rect.z);
    x1 = Math.max(x1, I.rect.x + I.rect.w); z1 = Math.max(z1, I.rect.z + I.rect.d);
  }
  return x0 === Infinity ? { x: -50, z: -50, w: 100, d: 100 } : { x: x0, z: z0, w: x1 - x0, d: z1 - z0 };
}

// Frames every island from the default tilt, by flight or (instant) at once.
export function atlasResetView(a, instant) {
  const rect = allRect(a);
  if (!instant) return atlasFlyToRect(a, rect, 4, atlasConfig.polar, 0);
  const to = atlasCameraFor(a, rect, 4, atlasConfig.polar, 0);
  a.controls.target.copy(to.target);
  a.camera.position.copy(to.pos);
  a.camera.lookAt(to.target);
  a.controls.update();
  a.dirty = a.labelsDirty = true;
  atlasWake(a);
  return Promise.resolve();
}
