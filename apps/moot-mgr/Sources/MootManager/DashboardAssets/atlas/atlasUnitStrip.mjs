import * as THREE from "three";

// The fat-arc strip: segments + 1 pairs of vertices along t in [0, 1], one on
// each side (aSide -1 and +1), the shader placing them; position is unused.
export function atlasUnitStrip(segments) {
  const n = segments + 1;
  const t = new Float32Array(n * 2), side = new Float32Array(n * 2), pos = new Float32Array(n * 6);
  const index = [];
  for (let i = 0; i < n; i++) {
    t[i * 2] = t[i * 2 + 1] = i / segments;
    side[i * 2] = -1;
    side[i * 2 + 1] = 1;
    if (i < segments) index.push(i * 2, i * 2 + 1, i * 2 + 2, i * 2 + 1, i * 2 + 3, i * 2 + 2);
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.BufferAttribute(pos, 3));
  g.setAttribute("aT", new THREE.BufferAttribute(t, 1));
  g.setAttribute("aSide", new THREE.BufferAttribute(side, 1));
  g.setIndex(index);
  return g;
}
