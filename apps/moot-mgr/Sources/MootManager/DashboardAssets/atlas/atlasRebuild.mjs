import * as THREE from "three";
import { atlasBridges } from "./atlasBridges.mjs";
import { atlasCloseRoom } from "./atlasCloseRoom.mjs";
import { atlasCoverage } from "./atlasCoverage.mjs";
import { atlasFetchWings } from "./atlasFetchWings.mjs";
import { atlasLayoutEstates } from "./atlasLayoutEstates.mjs";
import { atlasRenderCrumbs } from "./atlasRenderCrumbs.mjs";
import { atlasRenderInspector } from "./atlasRenderInspector.mjs";
import { atlasResetView } from "./atlasResetView.mjs";
import { atlasStatus } from "./atlasStatus.mjs";
import { atlasWake } from "./atlasWake.mjs";

// An island's slab under its districts, drawn by the ground shader's island mode.
function slab(a, rect) {
  const m = a.mat.ground.clone();
  m.uniforms = { uFogColor: a.u.uFogColor, uFog: a.u.uFog,
    uRect: { value: new THREE.Vector4(rect.x, rect.z, rect.w, rect.d) }, uIsland: { value: 1 } };
  const mesh = new THREE.Mesh(new THREE.BoxGeometry(rect.w, 0.5, rect.d).translate(rect.x + rect.w / 2, -0.25, rect.z + rect.d / 2), m);
  mesh.renderOrder = 1;
  a.scene.add(mesh);
  return mesh;
}

// Clears every layer and lays the selected estates out again (the selection or
// the size mode changed). Payloads already fetched are applied again from the
// island's cache through the per-frame queue; nothing is fetched twice.
export function atlasRebuild(a) {
  a.generation++;
  for (const I of a.islands.values()) {
    I.abort.abort();
    a.scene.remove(I.slab);
    I.slab.geometry.dispose();
    I.slab.material.dispose();
  }
  for (const R of [...a.openRooms]) atlasCloseRoom(a, R);
  const old = a.islands;
  a.islands = new Map();
  a.wingQueue.length = a.applyQueue.length = 0;
  a.wingLayer.count = a.roomLayer.count = 0;
  a.roomsLoaded = a.wingsLoaded = a.inflight = 0;
  a.focused = a.sel = a.hover = null;
  a.maxTop = 1;
  a.roomsDone = false;
  const chosen = a.estates.filter((e) => a.selected.includes(e.id));
  const rects = atlasLayoutEstates(chosen, a.sizeMode);
  chosen.forEach((info, i) => {
    const prev = old.get(info.id);
    const I = { id: info.id, info, rect: rects[i], snapshotMs: NaN, wings: [], wingById: new Map(),
      roomById: new Map(), wingIndex: null, wingBridges: [], ready: false, abort: new AbortController(),
      cache: prev ? prev.cache : { wings: null, wing: new Map() } };
    I.slab = slab(a, I.rect);
    a.islands.set(I.id, I);
    if (I.cache.wings) a.applyQueue.push({ kind: "wings", I, g: I.cache.wings });
    else atlasFetchWings(a, I);
  });
  atlasBridges(a);
  atlasResetView(a, true);
  atlasRenderInspector(a);
  atlasRenderCrumbs(a);
  atlasCoverage(a);
  atlasStatus(a, "Loading districts…");
  a.dirty = a.labelsDirty = true;
  atlasWake(a);
}
