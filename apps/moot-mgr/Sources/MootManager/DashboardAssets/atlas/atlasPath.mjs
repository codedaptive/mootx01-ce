import { atlasDisplayName } from "./atlasDisplayName.mjs";

// "estate-01 › wing-011 › Restricted room": each present segment's display
// text; null and undefined segments are skipped.
export function atlasPath(estate, wing, room) {
  return [[estate, "estate"], [wing, "wing"], [room, "room"]]
    .filter(([item]) => item != null)
    .map(([item, kind]) => atlasDisplayName(item, kind).text)
    .join(" › ");
}
