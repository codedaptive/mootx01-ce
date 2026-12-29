import { atlasNum } from "./atlasNum.mjs";

// Inspector rows for an estate row of GET /api/topology/estates. A pending row
// carries no counts, so each reads "n/a".
export function atlasEstateRows(info) {
  const edges = info.edgeCounts || {};
  return [["drawers", atlasNum(info.drawerCount)], ["wings", atlasNum(info.wingCount)], ["rooms", atlasNum(info.roomCount)],
    ["tunnels", atlasNum(edges.tunnel)], ["facts", atlasNum(edges.kgFact)], ["lattice", atlasNum(edges.lattice)]];
}
