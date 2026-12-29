import { areaDiscMesh } from "./areaDiscMesh.mjs";
import { areaDiscSet } from "./areaDiscSet.mjs";
import { areaHeat } from "./areaHeat.mjs";

// A chest-group region's rim: a quiet blue-grey, so regions read as parts of
// the plate rather than as rooms of their own.
const REGION_RGB = [0.42, 0.48, 0.66];

// An open room's plate and its chest-group regions (areaLayoutChests) as one
// disc mesh: the plate first, tinted by the room's recency and hatched when
// the room is withheld, then one unlabelled disc per region, hatched when its
// group is hidden (R-354, R-361).
export function areaChestPlates(room, regions) {
  const mesh = areaDiscMesh(1 + regions.length);
  areaDiscSet(mesh, 0, room.x, room.y, room.z, room.r, areaHeat(room.u), room.withheld, 0.7);
  regions.forEach((g, k) => areaDiscSet(mesh, k + 1, g.x, room.y + 0.01, g.z, g.r, REGION_RGB, g.hidden, 0.25));
  mesh.renderOrder = 2;
  return mesh;
}
