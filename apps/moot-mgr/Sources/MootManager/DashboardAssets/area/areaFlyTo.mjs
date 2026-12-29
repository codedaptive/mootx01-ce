import * as THREE from "three";

// Frames the disc of `radius` at (x, y, z): keeps the current view direction
// (or takes the elevation `tilt` in radians), never flatter than about 30°,
// and backs off far enough for the disc to fit the stage's narrower side.
// instant jumps; otherwise areaFrame eases there over 800 ms.
export function areaFlyTo(s, x, y, z, radius, instant, tilt) {
  const cam = s.camera, ctl = s.controls;
  let dir = cam.position.clone().sub(ctl.target);
  if (tilt != null || dir.lengthSq() < 1e-9) dir = new THREE.Vector3(0, Math.sin(tilt || 0.95), Math.cos(tilt || 0.95));
  dir.normalize();
  if (dir.y < 0.5) { dir.y = 0.5; dir.normalize(); }
  const fit = Math.max(1, 1 / Math.max(0.2, cam.aspect));
  const dist = radius * fit / Math.sin(cam.fov * Math.PI / 360) * 1.08;
  const toT = new THREE.Vector3(x, y, z);
  const toP = toT.clone().add(dir.multiplyScalar(dist));
  if (instant) {
    ctl.target.copy(toT);
    cam.position.copy(toP);
    ctl.update();
    s.fly = null;
  } else {
    s.fly = { t0: performance.now(), ms: 800, fromT: ctl.target.clone(), fromP: cam.position.clone(), toT, toP };
  }
  s.lodDirty = s.labelsDirty = true;
}
