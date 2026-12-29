import { atlasClear } from "../atlas/atlasClear.mjs";
import { atlasDescribe } from "../atlas/atlasDescribe.mjs";
import { atlasDisplayName } from "../atlas/atlasDisplayName.mjs";
import { atlasEl } from "../atlas/atlasEl.mjs";
import { atlasNum } from "../atlas/atlasNum.mjs";
import { areaDescribe } from "./areaDescribe.mjs";
import { areaFillPanel } from "./areaFillPanel.mjs";
import { areaRoomPanel } from "./areaRoomPanel.mjs";

const note = (text, cls) => atlasEl("p", "area-note" + (cls ? " " + cls : ""), text);

// With nothing (or an estate) selected: each shown estate's totals and how to read the map.
function overview(s, node) {
  atlasClear(node);
  node.appendChild(atlasEl("div", "area-ptitle", s.estates.length > 1 ? "Shown estates" : "Estate"));
  for (const E of s.estates) {
    const block = atlasEl("div", "area-estate-block");
    areaFillPanel(block, atlasDescribe({ kind: "estate", estate: E.row }));
    block.firstChild.className = "area-sub";
    node.appendChild(block);
  }
  node.appendChild(note("Area is drawers: every wing, room and drawer covers space in proportion to what it holds. " +
    "Click a wing or room to fly to it; rooms open to their drawers as you fly close. Esc goes home."));
}

// A wing's largest rooms as buttons (display text only; the button carries its
// place in wing.largest, which areaControls reads back) and its one-drawer rooms.
function wingExtra(wing, extra) {
  if (!wing.rooms) { extra.appendChild(note("Its rooms are still loading.")); return; }
  extra.appendChild(atlasEl("div", "area-sub", "Largest rooms"));
  const list = atlasEl("div", "area-list");
  wing.largest.forEach((room, k) => {
    const shown = atlasDisplayName(room.data, "room");
    const b = atlasEl("button", shown.withheld ? "area-withheld" : null);
    b.type = "button";
    b.dataset.areaPick = String(k);
    b.append(atlasEl("span", null, shown.text), atlasEl("small", null, atlasNum(room.data.drawerCount)));
    list.appendChild(b);
  });
  extra.appendChild(list);
  const singles = wing.rooms.filter((r) => r.data.drawerCount === 1).length;
  extra.appendChild(note(atlasNum(singles) + " of " + atlasNum(wing.rooms.length) +
    " rooms hold one drawer (the outer halo); " + atlasNum(wing.roomBridges.length) + " room bridges."));
}

// The pinned inspector: the selection's description and what goes with its
// kind, or the overview with nothing selected.
export function areaInspector(s) {
  const node = s.el.inspector;
  const sel = s.sel;
  s.labelsDirty = true;
  if (!sel || sel.kind === "estate") { overview(s, node); return; }
  const extra = atlasEl("div", "area-extra");
  if (sel.kind === "wing") wingExtra(sel.wing, extra);
  else if (sel.kind === "room") areaRoomPanel(s, sel.room, extra);
  else extra.appendChild(note("Its tunnels and fact bonds are lifted; the rest of the room dims."));
  areaFillPanel(node, areaDescribe(s, sel), extra);
}
