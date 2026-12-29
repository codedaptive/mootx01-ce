import { atlasEl } from "../atlas/atlasEl.mjs";
import { atlasNum } from "../atlas/atlasNum.mjs";
import { atlasStateClass } from "../atlas/atlasStateClass.mjs";
import { areaBars } from "./areaBars.mjs";
import { areaConfig } from "./areaConfig.mjs";
import { areaCss } from "./areaCss.mjs";
import { areaPalette } from "./areaPalette.mjs";
import { areaRows } from "./areaRows.mjs";

const RED = areaCss(areaPalette.red);
const STATE_CSS = { contested: RED, pending: "#9fa8c8", live: "#d8dbe6", ended: "#4a4c60", tombstoned: "#26272f" };
const TIER_CSS = { normal: "#d8dbe6", elevated: "#9a9db0", restricted: "#5d6070", secret: "#5d6070" };
const LIFE_CSS = { contested: RED, active: "#e8eaf2", proposed: "#3ab4ff", withdrawn: "#6a6c80", retired: "#3a3c4c" };
const NONE = "#4a4c60";
const byCount = (map) => [...map.entries()].sort((a, b) => (b[1] - a[1]) || (a[0] < b[0] ? -1 : 1));

// An open room's tallies in the inspector (areaRoomStats: words only): trust,
// state and sensitivity of its loaded drawers, its tunnels' kinds and
// lifecycles, and its edge and community counts. A room not yet open says how
// it opens.
export function areaRoomPanel(s, room, extra) {
  const layer = s.layers.get(room.key);
  if (!layer) {
    extra.appendChild(atlasEl("p", "area-note", room.loading ? "Opening the room…"
      : "Fly closer, or wait a moment, and the room opens to its drawers."));
    return;
  }
  const st = layer.stats;
  if (layer.truncated) {
    extra.appendChild(atlasEl("p", "area-note area-warn", "Showing " + atlasNum(layer.n) + " of " +
      atlasNum(room.data.drawerCount) + " drawers: the room level returns at most " + atlasNum(areaConfig.roomDrawerCap) + "."));
  }
  extra.appendChild(areaBars("trust", byCount(st.trust), (w) => areaCss(areaPalette.trustRgb(w))));
  extra.appendChild(areaBars("state", byCount(st.state), (w) => (w === "n/a" ? NONE : STATE_CSS[atlasStateClass(w, false)])));
  extra.appendChild(areaBars("sensitivity", byCount(st.sensitivity), (w) => TIER_CSS[w] || NONE));
  if (st.tunnels) {
    extra.appendChild(areaBars("tunnel kinds", byCount(st.kinds), (w) => areaCss(areaPalette.kindRgb(w))));
    extra.appendChild(areaBars("tunnel lifecycle", byCount(st.lifecycle), (w) => LIFE_CSS[w] || NONE));
  }
  extra.appendChild(areaRows([
    ["tunnels drawn", atlasNum(st.tunnels)], ["contested", atlasNum(st.contested)],
    ["fact bonds", atlasNum(st.kgFacts) + (s.showKg ? "" : " (hidden)")],
    ["lattice bonds", atlasNum(st.lattice) + (s.showLattice ? "" : " (hidden)")],
    ["communities here", atlasNum(st.communities) + " (" + atlasNum(st.singletons) + " singletons)"],
  ]));
}
