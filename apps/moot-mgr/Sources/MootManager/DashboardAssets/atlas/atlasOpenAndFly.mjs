import { atlasFlyToShelf } from "./atlasFlyToShelf.mjs";
import { atlasOpenRoom } from "./atlasOpenRoom.mjs";

// Opens room R (if it is not open) and flies to its shelves; resolves when the flight ends.
export function atlasOpenAndFly(a, R) {
  if (R.open) {
    a.budget.touch(R.budgetKey);
    return atlasFlyToShelf(a, R);
  }
  R.flyOnOpen = true;
  return atlasOpenRoom(a, R).then(() => a.flyDone);
}
