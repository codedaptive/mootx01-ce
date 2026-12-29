import * as THREE from "three";
import { areaChestPlates } from "./areaChestPlates.mjs";
import { areaDrawerBuffers } from "./areaDrawerBuffers.mjs";
import { areaInspector } from "./areaInspector.mjs";
import { areaLayoutChests } from "./areaLayoutChests.mjs";
import { areaOrbMaterial } from "./areaOrbMaterial.mjs";
import { areaRoomEdges } from "./areaRoomEdges.mjs";
import { areaRoomOrb } from "./areaRoomOrb.mjs";
import { areaRoomStats } from "./areaRoomStats.mjs";
import { areaStatus } from "./areaStatus.mjs";

// Opens one room from its level=room payload (R-361): its plate holds its
// chest groups as unnamed packed regions (areaLayoutChests), a withheld group
// hatched, and each drawer sits in a sunflower inside its own group's region,
// the newest nearest the centre; drawers with no known group share one more region.
// Each drawer's glyph follows its own tier and state (areaDrawerBuffers);
// tunnels, fact bonds and lattice are arcs (areaRoomEdges). The layer fades in
// (areaFrame) and the room's orb turns into a faint shell. The layer keeps
// the wire drawers for the inspector, tooltip and live events; their ids stay
// in memory (idIndex), never in the page.
export function areaOpenRoom(s, room, p) {
  const drawers = Array.isArray(p.drawers) ? p.drawers : [];
  const plan = areaLayoutChests(room, Array.isArray(p.chestGroups) ? p.chestGroups : [], drawers);
  const buf = areaDrawerBuffers(room, drawers, plan);
  const geo = new THREE.BufferGeometry();
  geo.setAttribute("position", new THREE.BufferAttribute(buf.pos, 3));
  geo.setAttribute("aSize", new THREE.BufferAttribute(buf.size, 1));
  geo.setAttribute("aColor", new THREE.BufferAttribute((s.showCommunities ? buf.commCol : buf.col).slice(), 3));
  geo.setAttribute("aStyle", new THREE.BufferAttribute(buf.style, 2));
  const points = new THREE.Points(geo, areaOrbMaterial(s));
  points.frustumCulled = false;
  points.renderOrder = 5;
  const edges = Array.isArray(p.edges) ? p.edges : [];
  const layer = { room, n: drawers.length, drawers, ...buf, points, fade: 0, lastUsed: performance.now(),
    truncated: p.truncated === true || drawers.length < (room.data.drawerCount | 0),
    stats: areaRoomStats(drawers, edges) };
  Object.assign(layer, areaRoomEdges(s, layer, edges, plan.spacing));
  layer.plate = areaChestPlates(room, plan.regions);
  layer.meshes = [layer.plate, layer.lattice, layer.kg, layer.tunnels, points];
  for (const mesh of layer.meshes) {
    mesh.material.uniforms.uOpacity.value = 0;
    s.scene.add(mesh);
  }
  s.layers.set(room.key, layer);
  areaRoomOrb(s, room, true);
  areaStatus(s);
  s.labelsDirty = true;
  if (s.sel && s.sel.kind === "room" && s.sel.room === room) areaInspector(s);
}
