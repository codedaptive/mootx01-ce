import { atlasCloseRoom } from "./atlasCloseRoom.mjs";
import { atlasConfig } from "./atlasConfig.mjs";
import { atlasLoadWing } from "./atlasLoadWing.mjs";

// Takes a loaded wing's rooms out of the room layer and turns its plot back
// into an aggregate block.
function evict(a, W) {
  for (const R of W.rooms) if (R.open) atlasCloseRoom(a, R);
  const n = W.rooms.length, start = W.roomStart;
  a.roomLayer.remove(start, n);
  for (const I of a.islands.values()) for (const X of I.wings) if (X.state === "loaded" && X.roomStart > start) X.roomStart -= n;
  for (const R of W.rooms) W.island.roomById.delete(R.id);
  if (a.hover && a.hover.W === W) a.hover = null;
  if (a.sel && a.sel.W === W) a.sel = null;
  W.rooms = W.roomById = W.roomIndex = W.sortedRooms = null;
  W.state = "deferred";
  a.roomsLoaded -= n;
  a.wingLayer.animate(W.slot, W.height, 0, a.u.uTime.value, atlasConfig.easeS);
}

// Loads a focused wing even past the room cap, evicting the rooms of the
// least recently focused loaded wings until its rooms fit.
export function atlasForceWing(a, W) {
  const need = W.data.roomCount || 0;
  const loaded = [];
  for (const I of a.islands.values()) for (const X of I.wings) if (X.state === "loaded" && X !== W) loaded.push(X);
  loaded.sort((p, q) => p.focusAt - q.focusAt);
  while (a.roomLayer.count + need > atlasConfig.roomCap && loaded.length) evict(a, loaded.shift());
  W.forced = true;
  atlasLoadWing(a, W);
}
