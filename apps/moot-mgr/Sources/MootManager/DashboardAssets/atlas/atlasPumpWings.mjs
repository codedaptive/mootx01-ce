import { atlasCheckRoomsDone } from "./atlasCheckRoomsDone.mjs";
import { atlasConfig } from "./atlasConfig.mjs";
import { atlasLoadWing } from "./atlasLoadWing.mjs";

// Background room loading: queued wings in atlasWingLoadOrder, at most
// atlasConfig.inflight requests at once, until the room instance cap; a wing
// past the cap stays an aggregate ("deferred") and loads when focused.
export function atlasPumpWings(a) {
  while (a.inflight < atlasConfig.inflight && a.wingQueue.length) {
    const W = a.wingQueue.shift();
    if (W.state !== "aggregate" || a.islands.get(W.island.id) !== W.island) continue;
    if (a.roomLayer.count + (W.data.roomCount || 0) > atlasConfig.roomCap) { W.state = "deferred"; continue; }
    atlasLoadWing(a, W);
  }
  atlasCheckRoomsDone(a);
}
