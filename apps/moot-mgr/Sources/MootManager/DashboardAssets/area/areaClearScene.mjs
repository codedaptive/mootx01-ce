import { areaDispose } from "./areaDispose.mjs";

// Drops every shown estate's geometry and load state (an estate-chip change or
// teardown) and aborts every room fetch. The wings and wing payload caches
// stay, so showing an estate again fetches nothing twice.
export function areaClearScene(s) {
  for (const ctl of s.roomInflight.values()) ctl.abort();
  s.roomInflight.clear();
  for (const layer of s.layers.values()) for (const mesh of layer.meshes) areaDispose(mesh);
  s.layers.clear();
  for (const obj of [s.floors, s.bridges, s.roomBridges, s.roomPoints, s.ripples]) areaDispose(obj);
  Object.assign(s, {
    floors: null, bridges: null, roomBridges: null, roomPoints: null, ripples: null, roomBridgesWing: null,
    estates: [], extent: null, wingList: [], roomCap: 0, roomsFilled: 0, wingQueue: [], applyQueue: [],
    wingInflight: 0, wingsSettled: 0, wingsTotal: 0, sel: null, hover: null, pinned: null, fly: null,
  });
}
