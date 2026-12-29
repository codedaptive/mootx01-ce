// Fits the renderer and camera to the stage. kCss turns a world radius at
// clip depth w into r * kCss / w css px; the orb shaders' shared uScale is the
// same in device pixels.
export function areaResize(s) {
  const W = Math.max(1, s.el.stage.clientWidth), H = Math.max(1, s.el.stage.clientHeight);
  s.W = W;
  s.H = H;
  s.renderer.setSize(W, H, false);
  s.renderer.domElement.style.width = W + "px";
  s.renderer.domElement.style.height = H + "px";
  s.camera.aspect = W / H;
  s.camera.updateProjectionMatrix();
  s.kCss = H / (2 * Math.tan(s.camera.fov * Math.PI / 360));
  s.u.uScale.value = s.kCss * s.renderer.getPixelRatio();
  s.lodDirty = s.labelsDirty = true;
}
