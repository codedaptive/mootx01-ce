import { areaApplyRooms } from "./areaApplyRooms.mjs";
import { areaLabels } from "./areaLabels.mjs";
import { areaLod } from "./areaLod.mjs";
import { areaTip } from "./areaTip.mjs";

// Wing payloads applied per frame, so a burst of cached wings never blocks the page.
const APPLY_PER_FRAME = 4;
// The room plan is looked at again at most this often while the camera moves.
const LOD_MS = 200;

// One animation frame: step the camera (its flight, or the damped controls),
// fade open rooms in, apply queued wing payloads, refresh the room plan,
// labels and hover, and draw. The loop runs while the run lives (ripples,
// contested pulses and marching dashes animate on the shared clock).
export function areaFrame(s) {
  if (!s.alive) return;
  s.raf = requestAnimationFrame(() => areaFrame(s));
  const now = performance.now();
  const cam = s.camera, ctl = s.controls;
  if (s.fly) {
    const f = s.fly;
    const t = Math.min(1, (now - f.t0) / f.ms);
    const e = t < 0.5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2;
    ctl.target.lerpVectors(f.fromT, f.toT, e);
    cam.position.lerpVectors(f.fromP, f.toP, e);
    if (t >= 1) s.fly = null;
    s.lodDirty = s.labelsDirty = true;
  }
  ctl.update();
  const near = Math.max(0.01, cam.position.distanceTo(ctl.target) / 2000);
  if (Math.abs(cam.near - near) / near > 0.25) { cam.near = near; cam.updateProjectionMatrix(); }
  s.u.uTime.value = (now - s.timeBase) / 1000;
  for (const layer of s.layers.values()) {
    if (layer.fade >= 1) continue;
    layer.fade = Math.min(1, layer.fade + 0.06);
    for (const mesh of layer.meshes) mesh.material.uniforms.uOpacity.value = layer.fade;
  }
  for (let k = 0; k < APPLY_PER_FRAME && s.applyQueue.length && !s.compiling; k++) {
    const job = s.applyQueue.shift();
    areaApplyRooms(s, job.wing, job.data);
  }
  cam.updateMatrixWorld();
  s.pv.multiplyMatrices(cam.projectionMatrix, cam.matrixWorldInverse);
  if (s.lodDirty && now - s.lastLod > LOD_MS) { s.lodDirty = false; s.lastLod = now; areaLod(s, now); }
  if (s.labelsDirty) { s.labelsDirty = false; areaLabels(s); }
  if (s.pointer.dirty && s.pointer.inside && !s.down) {
    s.pointer.dirty = false;
    s.hover = s.pick(s.pointer.x, s.pointer.y);
    s.renderer.domElement.style.cursor = s.hover ? "pointer" : "";
    areaTip(s);
  }
  if (!s.compiling) s.renderer.render(s.scene, cam);
}
