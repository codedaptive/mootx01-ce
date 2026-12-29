import { areaCrumbs } from "./areaCrumbs.mjs";
import { areaFlyTo } from "./areaFlyTo.mjs";
import { areaInspector } from "./areaInspector.mjs";
import { areaRoomBridges } from "./areaRoomBridges.mjs";

function floorEmphasis(s, wing, value) {
  const st = s.floors.geometry.getAttribute("iStyle");
  st.setY(wing.floorIdx, value);
  st.needsUpdate = true;
}

function liftEdges(layer, i) {
  layer.tunnels.material.uniforms.uSel.value = i;
  layer.kg.material.uniforms.uSel.value = i;
}

// Selects item (an areaChain item, or null for none); fly says whether the
// camera follows. A wing lights its floor and draws its room bridges; a room
// is pinned, so the room plan opens it whatever its size on screen; a drawer
// lifts its own tunnels and fact bonds and dims the rest of its room. The
// inspector and breadcrumb follow.
export function areaSelect(s, item, fly) {
  const prev = s.sel;
  if (prev && prev.kind === "wing" && s.floors) floorEmphasis(s, prev.wing, 0);
  for (const layer of s.layers.values()) liftEdges(layer, -1);
  s.sel = item;
  if ((!item || item.kind !== "wing") && s.roomBridgesWing) areaRoomBridges(s, null);
  if (item && item.kind === "wing") {
    const w = item.wing;
    floorEmphasis(s, w, 1);
    areaRoomBridges(s, w);
    if (fly) areaFlyTo(s, w.x, 0, w.z, w.r * 1.1, false);
  } else if (item && item.kind === "room") {
    const r = item.room;
    s.pinned = r;
    s.lodDirty = true;
    if (fly) areaFlyTo(s, r.x, r.y, r.z, Math.max(r.r * 1.25, 1.5), false);
  } else if (item && item.kind === "drawer") {
    liftEdges(item.layer, item.i);
    item.layer.lastUsed = performance.now();
  } else if (item && item.kind === "estate") {
    const e = item.estate;
    if (fly) areaFlyTo(s, e.ox, 0, e.oz, e.radius, false);
  }
  s.labelsDirty = true;
  areaInspector(s);
  areaCrumbs(s);
}
