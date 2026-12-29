import { areaConfig } from "./areaConfig.mjs";

// Which rooms to hold open at drawer level. candidates: [{key, screenPx, cost,
// pinned}], screenPx the room's on-screen radius and cost the drawers its room
// level would return. A room qualifies when its radius is at least minScreenPx
// and its drawers would sit at least minSpacingPx apart (a sunflower of n
// points in radius R spaces them about R * sqrt(pi / n) apart), so a big room
// opens only once its drawers are distinguishable. Pinned rooms come first and
// enter whatever the drawer budget (they still count against it and against
// maxRooms); then the largest on screen (ties by key), while both budgets hold.
// Returns the keys to hold, in priority order; closing the rest is the caller's.
export function areaRoomPlan(candidates, budget = areaConfig.roomBudget) {
  const { maxRooms, maxDrawers, minScreenPx, minSpacingPx } = budget;
  const ordered = candidates
    .filter((c) => c.pinned || (c.screenPx >= minScreenPx &&
      c.screenPx * Math.sqrt(Math.PI / Math.max(1, c.cost)) >= minSpacingPx))
    .sort((x, y) => (Number(!!y.pinned) - Number(!!x.pinned)) || (y.screenPx - x.screenPx) ||
      (x.key < y.key ? -1 : x.key > y.key ? 1 : 0));
  const keep = [];
  let drawers = 0;
  for (const c of ordered) {
    if (keep.length >= maxRooms) break;
    if (!c.pinned && drawers + c.cost > maxDrawers) continue;
    keep.push(c.key);
    drawers += c.cost;
  }
  return keep;
}
