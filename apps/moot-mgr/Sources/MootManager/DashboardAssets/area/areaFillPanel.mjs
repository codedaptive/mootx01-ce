import { atlasClear } from "../atlas/atlasClear.mjs";
import { atlasEl } from "../atlas/atlasEl.mjs";
import { areaRows } from "./areaRows.mjs";

// Fills a tooltip or inspector node with an areaDescribe result { title, rows }
// as plain text (never HTML), then the optional extra node.
export function areaFillPanel(node, desc, extra) {
  atlasClear(node);
  node.append(atlasEl("div", "area-ptitle", desc.title), areaRows(desc.rows));
  if (extra) node.appendChild(extra);
}
