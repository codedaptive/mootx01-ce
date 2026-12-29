import { atlasClear } from "../atlas/atlasClear.mjs";
import { atlasDisplayName } from "../atlas/atlasDisplayName.mjs";
import { atlasEl } from "../atlas/atlasEl.mjs";
import { areaChain } from "./areaChain.mjs";

// The breadcrumb: "All estates", then estate › wing › room › drawer of the
// selection, each segment its display text (R-354: a withheld wing or room
// reads as its tier word, never a name). Every segment but the last is a
// button carrying only its level, which areaControls turns back into the
// selection's own estate, wing or room.
export function areaCrumbs(s) {
  const node = s.el.crumbs;
  atlasClear(node);
  const c = areaChain(s.sel);
  const segs = [["home", "All estates"]];
  if (c.estate) segs.push(["estate", atlasDisplayName(c.estate.row, "estate").text]);
  if (c.wing) segs.push(["wing", atlasDisplayName(c.wing.data, "wing").text]);
  if (c.room) segs.push(["room", atlasDisplayName(c.room.data, "room").text]);
  if (c.drawer) segs.push(["drawer", atlasDisplayName(c.drawer.layer.drawers[c.drawer.i], "drawer").text]);
  segs.forEach(([level, text], k) => {
    if (k) node.appendChild(atlasEl("span", "area-sep", "›"));
    if (k === segs.length - 1) {
      node.appendChild(atlasEl("span", "area-crumb area-here", text));
      return;
    }
    const b = atlasEl("button", "area-crumb", text);
    b.type = "button";
    b.dataset.areaLevel = level;
    node.appendChild(b);
  });
}
