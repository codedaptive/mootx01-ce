import * as THREE from "three";
import { atlasConfig } from "./atlasConfig.mjs";

// The camera { target, pos } that frames rect's box (ground to height) from
// polar angle polar and azimuth az: the smallest distance at which all eight
// corners project inside the viewport margins, found by bisection against a
// copy of the real camera (near corners of a tilted view spread wider than the
// target plane, so a plane-only fit clips them).
export function atlasCameraFor(a, rect, height, polar, az) {
  const target = new THREE.Vector3(rect.x + rect.w / 2, 0, rect.z + rect.d / 2);
  const dir = new THREE.Vector3(Math.sin(polar) * Math.sin(az), Math.cos(polar), Math.sin(polar) * Math.cos(az));
  const cam = a.fitCamera || (a.fitCamera = new THREE.PerspectiveCamera(atlasConfig.fov, 1, 0.01, 1e5));
  cam.aspect = a.camera.aspect;
  cam.updateProjectionMatrix();
  let lo = 0.2, hi = 5000;
  for (let k = 0; k < 32; k++) {
    const mid = (lo + hi) / 2;
    cam.position.copy(dir).multiplyScalar(mid).add(target);
    cam.lookAt(target);
    cam.updateMatrixWorld();
    let fits = true;
    for (let c = 0; c < 8 && fits; c++) {
      const v = a.tmp.set(rect.x + (c & 1 ? rect.w : 0), c & 4 ? height : 0, rect.z + (c & 2 ? rect.d : 0)).project(cam);
      fits = v.z < 1 && Math.abs(v.x) <= 0.9 && Math.abs(v.y) <= 0.86;
    }
    if (fits) hi = mid; else lo = mid;
  }
  return { target, pos: dir.multiplyScalar(hi).add(target) };
}
