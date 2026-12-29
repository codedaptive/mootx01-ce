import * as THREE from "three";
import { atlasCloseRoom } from "./atlasCloseRoom.mjs";
import { atlasConfig } from "./atlasConfig.mjs";
import { atlasCoverage } from "./atlasCoverage.mjs";
import { atlasFlyToShelf } from "./atlasFlyToShelf.mjs";
import { atlasInset } from "./atlasInset.mjs";
import { atlasPaintRoom } from "./atlasPaintRoom.mjs";
import { atlasRenderInspector } from "./atlasRenderInspector.mjs";
import { atlasRepaintAll } from "./atlasRepaintAll.mjs";
import { atlasRoomEdges } from "./atlasRoomEdges.mjs";
import { atlasRoomPlates } from "./atlasRoomPlates.mjs";
import { atlasRoomShelves } from "./atlasRoomShelves.mjs";
import { atlasStatus } from "./atlasStatus.mjs";

// Builds open room R from its level=room payload: the block eases down to a
// floor plate laid out by atlasRoomShelves (chest groups as unnamed regions,
// a withheld group hatched), each drawer a point on its region's shelf, and
// the room's edges. Opening evicts the least recently used open rooms past the
// budget (the selected room is pinned).
export function atlasBuildRoom(a, R, g) {
  R.opening = false;
  if (R.open || R.wing.state !== "loaded" || R.wing.rooms[R.local] !== R) {
    for (const resolve of R.waiters.splice(0)) resolve();
    return;
  }
  const drawers = Array.isArray(g.drawers) ? g.drawers : [];
  const n = drawers.length;
  const pinned = a.sel && a.sel.R ? [a.sel.R.budgetKey] : [];
  for (const key of a.budget.open(R.budgetKey, n, pinned)) {
    const X = [...a.openRooms].find((r) => r.budgetKey === key);
    if (X) atlasCloseRoom(a, X);
  }
  const floor = atlasConfig.plotH + atlasConfig.floorH;
  const shelves = atlasRoomShelves(R.data, Array.isArray(g.chestGroups) ? g.chestGroups : [], drawers,
    atlasInset(R.rect, 0.05, 0.05));
  const O = { R, g, n, drawers, shelves, y: floor + 0.012, snapshotMs: Date.parse(g.generatedTs), idIndex: new Map(),
    pos: new Float32Array(n * 3), colour: new Float32Array(n * 3), glyph: new Float32Array(n * 4),
    meshes: [], materials: [], arcs: null, contested: 0, tunnels: 0, kgFacts: 0, lattice: 0, latMesh: null };
  drawers.forEach((drawer, i) => {
    O.pos.set([shelves.pos[i * 2], O.y, shelves.pos[i * 2 + 1]], i * 3);
    O.idIndex.set(drawer.id, i);
  });
  const pg = new THREE.BufferGeometry();
  pg.setAttribute("position", new THREE.BufferAttribute(O.pos, 3));
  O.colourAttr = new THREE.BufferAttribute(O.colour, 3);
  O.glyphAttr = new THREE.BufferAttribute(O.glyph, 4);
  pg.setAttribute("aColor", O.colourAttr);
  pg.setAttribute("aGlyph", O.glyphAttr);
  pg.setAttribute("aCell", new THREE.BufferAttribute(Float32Array.from(shelves.cell, (c) => c || 0.1), 1));
  const points = new THREE.Points(pg, a.mat.points);
  // Drawn after the room's arcs (8) so the drawer glyphs sit on top of the additive arc light.
  points.renderOrder = 8.5;
  O.meshes.push(points, atlasRoomPlates(a, shelves.regions, floor + 0.003));
  atlasRoomEdges(a, O, Array.isArray(g.edges) ? g.edges : []);
  for (const m of O.meshes) { m.frustumCulled = false; a.scene.add(m); }
  R.open = O;
  a.openRooms.add(R);
  a.drawersLoaded += n;
  a.contested += O.contested;
  a.roomLayer.animate(R.wing.roomStart + R.local, atlasConfig.floorH, 2, a.u.uTime.value, atlasConfig.easeS);
  a.animUntil = Math.max(a.animUntil, a.u.uTime.value + atlasConfig.easeS);
  if (a.colourMode === "community") atlasRepaintAll(a);
  else atlasPaintRoom(a, O);
  a.afterRender.push(...R.waiters.splice(0));
  if (R.flyOnOpen) {
    R.flyOnOpen = false;
    atlasFlyToShelf(a, R);
  }
  if (a.roomsDone) atlasStatus(a, "");
  atlasCoverage(a);
  if (a.sel && a.sel.R === R) atlasRenderInspector(a);
  a.dirty = a.labelsDirty = true;
}
