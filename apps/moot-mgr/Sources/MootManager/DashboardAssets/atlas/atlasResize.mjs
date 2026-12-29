import { atlasConfig } from "./atlasConfig.mjs";
import { atlasWake } from "./atlasWake.mjs";

// Fits the renderer, camera and screen-space uniforms to the stage's size.
export function atlasResize(a) {
  const w = Math.max(1, a.el.stage.clientWidth), h = Math.max(1, a.el.stage.clientHeight);
  a.width = w;
  a.height = h;
  a.renderer.setSize(w, h);
  a.camera.aspect = w / h;
  a.camera.updateProjectionMatrix();
  const pr = a.renderer.getPixelRatio();
  a.u.uViewport.value.set(w * pr, h * pr);
  a.u.uScale.value = h * pr / (2 * Math.tan(atlasConfig.fov * Math.PI / 360));
  a.dirty = a.labelsDirty = true;
  atlasWake(a);
}
