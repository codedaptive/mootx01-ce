import * as THREE from "three";

// The plates of an open room's regions (atlasRoomShelves) at height y, one
// mesh in atlasPlateShader's layout: a withheld chest group is one hatched
// plate (mode 2); any other region is its shelf under the loaded drawers
// (mode 0) and, when only part of it is loaded, the not-loaded remainder (mode 1).
export function atlasRoomPlates(a, regions, y) {
  const quads = [];
  for (const { hidden, inner, grid } of regions) {
    if (hidden) { quads.push([inner.x, inner.z, inner.w, inner.d, 2]); continue; }
    if (grid.loaded > 0) quads.push([grid.x, grid.z, grid.w, grid.d, 0]);
    if (grid.fraction < 1) {
      if (grid.w < inner.w) quads.push([grid.x + grid.w, inner.z, inner.w - grid.w, inner.d, 1]);
      else if (grid.d < inner.d) quads.push([inner.x, grid.z + grid.d, inner.w, inner.d - grid.d, 1]);
    }
  }
  const pos = [], plate = [], mode = [], index = [];
  quads.forEach(([x, z, w, d, m], q) => {
    for (const [u, v] of [[0, 0], [1, 0], [1, 1], [0, 1]]) {
      pos.push(x + u * w, y, z + v * d);
      plate.push(u * w, v * d, (1 - u) * w, (1 - v) * d);
      mode.push(m);
    }
    index.push(q * 4, q * 4 + 2, q * 4 + 1, q * 4, q * 4 + 3, q * 4 + 2);
  });
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.setAttribute("aPlate", new THREE.Float32BufferAttribute(plate, 4));
  g.setAttribute("aMode", new THREE.Float32BufferAttribute(mode, 1));
  g.setIndex(index);
  const mesh = new THREE.Mesh(g, a.mat.plate);
  mesh.renderOrder = 3;
  return mesh;
}
