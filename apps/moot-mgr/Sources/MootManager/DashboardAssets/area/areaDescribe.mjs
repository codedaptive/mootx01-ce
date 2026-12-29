import { atlasDescribe } from "../atlas/atlasDescribe.mjs";
import { atlasNum } from "../atlas/atlasNum.mjs";
import { areaChain } from "./areaChain.mjs";

// The tooltip and inspector text { title, rows } of an areaChain item, built
// by atlasDescribe from the wire rows the item lies in, so A and B word every
// name and enum alike. The area map shows no id at all (R-354), so the
// drawer's "id" row atlasDescribe gives is left out; a drawer's tunnel and
// fact-bond counts among the loaded drawers take the place of B's edge lines.
export function areaDescribe(s, item) {
  const c = areaChain(item);
  if (item.kind === "estate") return atlasDescribe({ kind: "estate", estate: c.estate.row });
  const subject = { kind: item.kind, estate: c.estate.row, wing: c.wing.data, room: c.room ? c.room.data : null };
  if (item.kind === "room") {
    const layer = s.layers.get(c.room.key);
    if (layer) subject.open = { loaded: layer.n, edges: layer.edgeCount };
  }
  if (c.drawer) {
    const { layer, i } = c.drawer;
    subject.drawer = layer.drawers[i];
    subject.edgeLines = [["tunnels", atlasNum(layer.tunnelDeg[i])], ["fact bonds", atlasNum(layer.kgDeg[i])]];
  }
  const desc = atlasDescribe(subject);
  return { title: desc.title, rows: desc.rows.filter(([key]) => key !== "id") };
}
