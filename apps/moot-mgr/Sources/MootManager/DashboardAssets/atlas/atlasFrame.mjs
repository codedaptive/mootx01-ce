import { atlasApplyNext } from "./atlasApplyNext.mjs";
import { atlasAutoOpen } from "./atlasAutoOpen.mjs";
import { atlasConfig } from "./atlasConfig.mjs";
import { atlasFlyStep } from "./atlasFlyStep.mjs";
import { atlasLabels } from "./atlasLabels.mjs";
import { atlasPick } from "./atlasPick.mjs";
import { atlasSetHover } from "./atlasSetHover.mjs";
import { atlasWake } from "./atlasWake.mjs";

// Near and far planes and fog follow the camera's distance to its target.
function clip(a) {
  const dist = a.camera.position.distanceTo(a.controls.target);
  a.camera.near = Math.max(0.02, dist * 0.01);
  a.camera.far = dist * 12 + 600;
  a.camera.updateProjectionMatrix();
  a.u.uFog.value.set(dist * 0.9, dist * 3.4);
}

// One animation frame: apply at most one queued payload, step the camera,
// update hover and labels, draw when something changed or an animation runs,
// and schedule the auto-open after the camera comes to rest.
export function atlasFrame(a, now) {
  if (!a.alive) return;
  a.raf = 0;
  const t = (now - a.t0) / 1000;
  a.u.uTime.value = t;
  if (a.applyQueue.length && a.compiled) atlasApplyNext(a);
  let moved;
  if (a.fly) { atlasFlyStep(a, now); moved = true; }
  else moved = a.controls.update();
  moved = moved || a.camMoved;
  a.camMoved = false;
  if (moved) { clip(a); a.labelsDirty = a.dirty = true; }
  if ((a.pointerDirty || moved) && !a.down) {
    a.pointerDirty = false;
    atlasSetHover(a, a.pointer ? atlasPick(a, a.pointer.x, a.pointer.y) : null);
  }
  if (a.labelsDirty && now - a.labelsAt >= atlasConfig.labelIntervalMs) {
    a.labelsDirty = false;
    a.labelsAt = now;
    atlasLabels(a);
  }
  const contested = a.contested > 0 && a.u.uKindMask.value !== 0;
  const animating = t < a.animUntil || t < a.rings.until || contested;
  if ((a.dirty || animating) && a.compiled) {
    a.wingLayer.flush();
    a.roomLayer.flush();
    a.bridgeArcs.flush();
    for (const R of a.openRooms) if (R.open.arcs) R.open.arcs.flush();
    a.renderer.render(a.scene, a.camera);
    a.dirty = false;
    for (const resolve of a.afterRender.splice(0)) resolve();
  }
  const cameraActive = moved || !!a.fly;
  if (a.wasMoving && !cameraActive && !a.down) {
    clearTimeout(a.autoTimer);
    a.autoTimer = setTimeout(() => atlasAutoOpen(a), atlasConfig.autoOpen.restMs);
  }
  a.wasMoving = cameraActive;
  if (cameraActive || animating || a.applyQueue.length || a.labelsDirty || !a.compiled || a.dirty) atlasWake(a);
}
