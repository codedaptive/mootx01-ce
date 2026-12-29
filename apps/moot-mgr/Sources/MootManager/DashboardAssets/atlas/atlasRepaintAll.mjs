import { atlasPaintRoom } from "./atlasPaintRoom.mjs";
import { atlasWake } from "./atlasWake.mjs";

// Repaints every open room. In community colour mode the community ids are
// counted over every loaded drawer first; an id seen once stays grey.
export function atlasRepaintAll(a) {
  a.communityCounts.clear();
  if (a.colourMode === "community") {
    for (const R of a.openRooms) {
      for (const drawer of R.open.drawers) {
        a.communityCounts.set(drawer.communityId, (a.communityCounts.get(drawer.communityId) || 0) + 1);
      }
    }
  }
  for (const R of a.openRooms) atlasPaintRoom(a, R.open);
  a.dirty = true;
  atlasWake(a);
}
