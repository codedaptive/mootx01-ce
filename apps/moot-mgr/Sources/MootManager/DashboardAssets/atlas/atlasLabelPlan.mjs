import { atlasDisplayName } from "./atlasDisplayName.mjs";
import { atlasNum } from "./atlasNum.mjs";

// At most 28 district labels, each on a wing plot at least 70 px wide on
// screen; at most 36 block labels, each on a room at least 60 px wide inside a
// loaded wing at least 300 px wide. Districts are placed first, so they win
// the space.
const BUDGET = Object.freeze({ wings: 28, rooms: 36, wingPx: 70, roomPx: 60, roomWingPx: 300 });

// The map labels to show, in placement order: every estate, then wings by
// screen width (widest first), then rooms of the wide loaded wings, wing by
// wing and widest first. view = { estates: [{ key, item }], wings: [{ key,
// item, px, loaded }], rooms: [{ key, item, px, wingKey }] }, item being the
// estates row or the wire row and px its on-screen width. fits(label) places
// a label { kind, key, text } and says whether it found room; the budgets
// count placed labels only. A wing or room whose display name is withheld or
// absent is never a candidate, so it never gets a label element.
export function atlasLabelPlan(view, fits = () => true) {
  const placed = [];
  const tryPut = (label) => {
    if (!fits(label)) return false;
    placed.push(label);
    return true;
  };
  for (const { key, item } of view.estates) {
    tryPut({ kind: "estate", key, text: atlasDisplayName(item, "estate").text + " · " + atlasNum(item.drawerCount) + " drawers" });
  }
  const wings = view.wings
    .filter((w) => w.px >= BUDGET.wingPx && atlasDisplayName(w.item, "wing").name)
    .sort((p, q) => q.px - p.px);
  let count = 0;
  for (const w of wings) {
    if (count >= BUDGET.wings) break;
    if (tryPut({ kind: "wing", key: w.key, text: atlasDisplayName(w.item, "wing").name })) count++;
  }
  const roomWings = view.wings.filter((w) => w.loaded && w.px >= BUDGET.roomWingPx).sort((p, q) => q.px - p.px);
  count = 0;
  for (const w of roomWings) {
    const rooms = view.rooms
      .filter((r) => r.wingKey === w.key && r.px >= BUDGET.roomPx && atlasDisplayName(r.item, "room").name)
      .sort((p, q) => q.px - p.px);
    for (const r of rooms) {
      if (count >= BUDGET.rooms) return placed;
      if (tryPut({ kind: "room", key: r.key, text: atlasDisplayName(r.item, "room").name })) count++;
    }
  }
  return placed;
}
