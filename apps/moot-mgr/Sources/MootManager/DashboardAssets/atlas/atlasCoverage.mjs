import { atlasNum } from "./atlasNum.mjs";
import { atlasTotals } from "./atlasTotals.mjs";

// The coverage tag, the truth about what is on screen for the selected
// estates: "rooms 6,438/6,438 · drawers 2,000/65,095 loaded".
export function atlasCoverage(a) {
  const totals = atlasTotals([...a.islands.values()].map((I) => I.info));
  a.el.coverage.textContent = "rooms " + atlasNum(a.roomsLoaded) + "/" + atlasNum(totals.rooms) + " · drawers " +
    atlasNum(a.drawersLoaded) + "/" + atlasNum(totals.drawers) + " loaded";
}
