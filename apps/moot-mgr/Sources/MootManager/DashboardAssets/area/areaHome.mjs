import { areaFlyTo } from "./areaFlyTo.mjs";
import { areaSelect } from "./areaSelect.mjs";

// Back to every shown estate in view: unpins the opened room, clears the
// selection and frames the row of estates from the home tilt.
export function areaHome(s, instant) {
  s.pinned = null;
  areaSelect(s, null, false);
  if (!s.extent) return;
  areaFlyTo(s, 0, 0, 0, Math.max(s.extent.halfWidth, s.extent.maxR) * 0.92, instant, 0.95);
}
