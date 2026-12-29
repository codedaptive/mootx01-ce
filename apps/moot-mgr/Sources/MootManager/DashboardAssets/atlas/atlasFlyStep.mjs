import { atlasConfig } from "./atlasConfig.mjs";

// One frame of the running flight (cubic ease in and out over
// atlasConfig.flyMs); at the end it hands the camera back to the controls.
export function atlasFlyStep(a, now) {
  const f = a.fly;
  let k = Math.min(1, (now - f.t0) / atlasConfig.flyMs);
  k = k < 0.5 ? 4 * k * k * k : 1 - Math.pow(-2 * k + 2, 3) / 2;
  a.controls.target.lerpVectors(f.fromT, f.to.target, k);
  a.camera.position.lerpVectors(f.fromP, f.to.pos, k);
  a.camera.lookAt(a.controls.target);
  if (k < 1) return;
  a.fly = null;
  a.controls.update();
  for (const resolve of f.waiters.splice(0)) resolve();
}
