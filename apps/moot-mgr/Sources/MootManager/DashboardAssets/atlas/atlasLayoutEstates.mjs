import { atlasWeight } from "./atlasWeight.mjs";

// The largest island is 100 world units on a side: block heights and camera
// framing are sized against it. 12 units between islands keeps neighbours
// visibly separate at whole-city zoom.
const ISLAND_SIDE = 100;
const ISLAND_GAP = 12;

// Square islands left to right in input order, centred as a group on the
// origin. Island area follows the estate's weight, so its side follows the
// square root. Returns [{ id, x, z, w, d }] with x, z the min corner.
export function atlasLayoutEstates(estates, mode) {
  const weights = estates.map((estate) => atlasWeight(estate.drawerCount, mode));
  const maxWeight = weights.reduce((max, w) => Math.max(max, w), 0);
  const sides = weights.map((w) => ISLAND_SIDE * Math.sqrt(w / maxWeight));
  const span = sides.reduce((sum, side) => sum + side, 0) + ISLAND_GAP * Math.max(0, estates.length - 1);
  let x = -span / 2;
  return estates.map((estate, i) => {
    const island = { id: estate.id, x, z: -sides[i] / 2, w: sides[i], d: sides[i] };
    x += sides[i] + ISLAND_GAP;
    return island;
  });
}
