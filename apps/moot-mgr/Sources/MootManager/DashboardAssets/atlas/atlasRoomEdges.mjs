import * as THREE from "three";
import { AtlasArcLayer } from "./AtlasArcLayer.mjs";
import { atlasConfig } from "./atlasConfig.mjs";
import { atlasDecodeEdges } from "./atlasDecodeEdges.mjs";
import { atlasEncoding } from "./atlasEncoding.mjs";
import { atlasHex } from "./atlasHex.mjs";

const KIND_RGB = atlasEncoding.tunnelKind.map((k) => atlasHex(k.color));
const GREY = atlasHex(atlasEncoding.grey);
// Retired and superseded tunnels are drawn grey whatever their kind.
const FADED_RGB = atlasHex("#8d939e");
const FADED = new Set(["retired", "superseded"].map((name) => atlasEncoding.lifecycle.findIndex((l) => l.name === name)));

// Open room O's edges (wire rows): tunnels as fat arcs (hue kind, dash
// lifecycle, width strength, contested pulse), kgFact and lattice (nmf_bond)
// edges as lines near the floor; the lattice lines show only with the toggle.
export function atlasRoomEdges(a, O, wireEdges) {
  const E = atlasDecodeEdges(wireEdges, O.idIndex);
  O.edges = E;
  for (let j = 0; j < E.count; j++) {
    if (E.type[j] === 0) O.tunnels++;
    else if (E.type[j] === 1) O.kgFacts++;
    else O.lattice++;
  }
  const pos = O.pos;
  const at = (i, lift) => [pos[i * 3], pos[i * 3 + 1] + lift, pos[i * 3 + 2]];
  if (O.tunnels) {
    const L = new AtlasArcLayer(a, O.tunnels, 8);
    const gain = AtlasArcLayer.gain(O.tunnels);
    // In-room arcs rise at most 0.35 of the room's shorter side, so they arch
    // over the shelf instead of hazing the whole view above it.
    const apexCap = Math.max(0.05, 0.35 * Math.min(O.R.rect.w, O.R.rect.d));
    let k = 0;
    for (let j = 0; j < E.count; j++) {
      if (E.type[j] !== 0) continue;
      const life = E.lifecycle[j] >= 0 ? E.lifecycle[j] : 0;
      const kind = E.kind[j] >= 0 ? E.kind[j] : atlasConfig.noKind;
      const ls = atlasEncoding.lifecycle[life];
      const st = atlasEncoding.strength[E.strength[j]] || atlasEncoding.strength[1];
      const rgb = FADED.has(life) ? FADED_RGB : kind < atlasConfig.noKind ? KIND_RGB[kind] : GREY;
      O.contested += E.contested[j];
      L.write(k++, at(E.src[j], 0.02), at(E.dst[j], 0.02), { rgb, alpha: ls.alpha * gain, width: st.width * ls.widthScale,
        dash: ls.dash, gap: ls.gap, kind, life, contested: E.contested[j] }, apexCap);
    }
    L.count = k;
    O.arcs = L;
  }
  // Thousands of fact lines overlap on one shelf, so their opacity takes a
  // density gain steeper than the arcs': a faint web under the glyphs.
  const lines = (type, count, base, lift) => {
    if (!count) return null;
    const material = base.clone();
    material.opacity = base.opacity * Math.min(1, Math.max(0.04, 5 / Math.sqrt(count)));
    O.materials.push(material);
    const arr = new Float32Array(count * 6);
    let k = 0;
    for (let j = 0; j < E.count; j++) {
      if (E.type[j] !== type) continue;
      arr.set([...at(E.src[j], lift), ...at(E.dst[j], lift)], k);
      k += 6;
    }
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.BufferAttribute(arr, 3));
    const mesh = new THREE.LineSegments(g, material);
    mesh.renderOrder = 6;
    O.meshes.push(mesh);
    return mesh;
  };
  lines(1, O.kgFacts, a.mat.kg, 0.004);
  O.latMesh = lines(2, O.lattice, a.mat.lattice, 0.002);
  if (O.latMesh) O.latMesh.visible = a.lattice;
}
