import { areaDispose } from "./areaDispose.mjs";
import { areaRoomOrb } from "./areaRoomOrb.mjs";
import { areaSelect } from "./areaSelect.mjs";
import { areaStatus } from "./areaStatus.mjs";

// Closes an open room: frees its meshes, gives its orb back its resting
// opacity, and moves a selection or hover on one of its drawers up to the room.
export function areaCloseRoom(s, layer) {
  for (const mesh of layer.meshes) areaDispose(mesh);
  s.layers.delete(layer.room.key);
  areaRoomOrb(s, layer.room, false);
  if (s.hover && s.hover.layer === layer) s.hover = null;
  if (s.sel && s.sel.kind === "drawer" && s.sel.layer === layer) {
    areaSelect(s, { kind: "room", room: layer.room, wing: layer.room.wing }, false);
  }
  areaStatus(s);
  s.labelsDirty = true;
}
