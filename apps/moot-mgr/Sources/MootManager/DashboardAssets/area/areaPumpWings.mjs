import { areaConfig } from "./areaConfig.mjs";
import { areaFetchWing } from "./areaFetchWing.mjs";

// The background room stream: starts queued wings' level=wing loads in
// areaWingOrder, at most areaConfig.wingFetches in flight at once.
export function areaPumpWings(s) {
  while (s.wingInflight < areaConfig.wingFetches && s.wingQueue.length) areaFetchWing(s, s.wingQueue.shift());
}
