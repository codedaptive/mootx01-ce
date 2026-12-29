import { atlasBridges } from "./atlasBridges.mjs";
import { atlasConfig } from "./atlasConfig.mjs";
import { atlasFlyAbove } from "./atlasFlyAbove.mjs";
import { atlasForceWing } from "./atlasForceWing.mjs";
import { atlasRenderCrumbs } from "./atlasRenderCrumbs.mjs";

// Makes W the focused wing (its roomBridges show), loads its rooms if they are
// not drawn (past the room cap too) and flies over it. Resolves when both are done.
export function atlasFocusWing(a, W) {
  if (a.focused !== W) {
    a.focused = W;
    atlasBridges(a);
  }
  W.focusAt = performance.now();
  atlasRenderCrumbs(a);
  let loaded = Promise.resolve();
  if (W.state !== "loaded") {
    loaded = new Promise((resolve) => W.waiters.push(resolve));
    if (W.state !== "loading") atlasForceWing(a, W);
  }
  // The wing's own link height bounds every room's (a log of the sum is at
  // least the log of each part), so framing to it keeps the district's
  // tallest tower in view before its rooms arrive.
  const flown = atlasFlyAbove(a, W.rect, atlasConfig.plotH + Math.max(W.height, W.maxRoomH), atlasConfig.wingPolar, null);
  return Promise.all([loaded, flown]);
}
