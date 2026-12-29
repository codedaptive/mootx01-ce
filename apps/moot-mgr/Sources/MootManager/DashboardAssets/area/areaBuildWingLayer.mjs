import * as THREE from "three";
import { atlasDisplayName } from "../atlas/atlasDisplayName.mjs";
import { areaArc } from "./areaArc.mjs";
import { areaArcBuffer } from "./areaArcBuffer.mjs";
import { areaArcMesh } from "./areaArcMesh.mjs";
import { areaConfig } from "./areaConfig.mjs";
import { areaDiscMesh } from "./areaDiscMesh.mjs";
import { areaDiscSet } from "./areaDiscSet.mjs";
import { areaHeat } from "./areaHeat.mjs";
import { areaLivePools } from "./areaLivePools.mjs";
import { areaOrbMaterial } from "./areaOrbMaterial.mjs";
import { areaPalette } from "./areaPalette.mjs";

const mix = (a, b, t) => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];

// Wing bridges: one arc between two wing centres per (pair, edge type),
// brighter with more edges (log), tunnels higher than fact bridges.
function bridges(s) {
  let segs = 0, maxCount = 1;
  for (const E of s.estates) for (const b of E.wingBridges) { segs += areaConfig.arcSegs; maxCount = Math.max(maxCount, b.edgeCount | 0); }
  const buf = areaArcBuffer(Math.max(1, segs));
  for (const E of s.estates) {
    for (const b of E.wingBridges) {
      const a = E.wingById.get(b.source), c = E.wingById.get(b.target);
      if (!a || !c || a === c) continue;
      const f = Math.log1p(b.edgeCount | 0) / Math.log1p(maxCount);
      const tunnel = b.edgeType === "tunnel";
      const d = Math.hypot(c.x - a.x, c.z - a.z);
      areaArc(buf, [a.x, 0, a.z], [c.x, 0, c.z], d * (tunnel ? 0.42 : 0.30) + 1, areaConfig.arcSegs,
        tunnel ? areaPalette.tunnel : areaPalette.kgFact, tunnel ? 0.10 + 0.55 * f : 0.05 + 0.30 * f, 0, [-1, -1], 0);
    }
  }
  const mesh = areaArcMesh(s, buf);
  mesh.renderOrder = 1;
  return mesh;
}

// The room orbs: one points buffer sized from the wings' roomCount, each wing
// owning a run of slots its level=wing payload fills (areaApplyRooms).
function roomOrbs(s) {
  let offset = 0;
  for (const w of s.wingList) { w.roomOffset = offset; offset += w.roomCount; }
  s.roomCap = offset;
  const cap = Math.max(1, offset);
  const geo = new THREE.BufferGeometry();
  geo.setAttribute("position", new THREE.BufferAttribute(new Float32Array(cap * 3), 3));
  geo.setAttribute("aSize", new THREE.BufferAttribute(new Float32Array(cap), 1));
  geo.setAttribute("aColor", new THREE.BufferAttribute(new Float32Array(cap * 3), 3));
  geo.setAttribute("aStyle", new THREE.BufferAttribute(new Float32Array(cap * 2), 2));
  const points = new THREE.Points(geo, areaOrbMaterial(s));
  points.frustumCulled = false;
  points.renderOrder = 2;
  return points;
}

// The first layer of the shown estates, before any room is known: a floor
// disc per wing (area its drawers, tint its recency, hatched when its name is
// withheld), the wing bridges, the empty room-orb buffer and the live ripple
// pool. Each wing model gains what the run reads: its estate, its floor slot,
// whether it is withheld, and room fields areaApplyRooms fills.
export function areaBuildWingLayer(s) {
  s.wingList = [];
  for (const E of s.estates) {
    for (const w of E.wings) {
      Object.assign(w, { estate: E, floorIdx: s.wingList.length, withheld: atlasDisplayName(w.data, "wing").withheld,
        rooms: null, roomById: null, roomBridges: [], largest: [], roomOffset: 0 });
      s.wingList.push(w);
    }
  }
  s.floors = areaDiscMesh(s.wingList.length);
  for (const w of s.wingList) {
    areaDiscSet(s.floors, w.floorIdx, w.x, 0, w.z, w.r, mix(areaPalette.floor, areaHeat(w.u), 0.45), w.withheld, 0);
  }
  s.floors.renderOrder = 0;
  s.bridges = bridges(s);
  s.roomPoints = roomOrbs(s);
  for (const obj of [s.floors, s.bridges, s.roomPoints]) s.scene.add(obj);
  areaLivePools(s);
  s.lodDirty = s.labelsDirty = true;
}
