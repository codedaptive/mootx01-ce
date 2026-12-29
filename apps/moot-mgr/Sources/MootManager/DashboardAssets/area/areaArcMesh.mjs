import * as THREE from "three";
import { areaLineMaterial } from "./areaLineMaterial.mjs";

// One line-segments mesh over the vertices written so far in buf (areaArcBuffer).
export function areaArcMesh(s, buf) {
  const geo = new THREE.BufferGeometry();
  const n = buf.n;
  geo.setAttribute("position", new THREE.BufferAttribute(buf.pos.subarray(0, n * 3), 3));
  geo.setAttribute("aColor", new THREE.BufferAttribute(buf.col.subarray(0, n * 4), 4));
  geo.setAttribute("aDash", new THREE.BufferAttribute(buf.dash.subarray(0, n), 1));
  geo.setAttribute("aStyle", new THREE.BufferAttribute(buf.style.subarray(0, n), 1));
  geo.setAttribute("aEnds", new THREE.BufferAttribute(buf.ends.subarray(0, n * 2), 2));
  const mesh = new THREE.LineSegments(geo, areaLineMaterial(s));
  mesh.frustumCulled = false;
  return mesh;
}
