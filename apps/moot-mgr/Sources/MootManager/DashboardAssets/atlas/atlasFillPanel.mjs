import { atlasClear } from "./atlasClear.mjs";
import { atlasEl } from "./atlasEl.mjs";

// Fills a tooltip or inspector node with an atlasDescribe result { title,
// rows } as plain text, then the optional extra node (the action buttons).
export function atlasFillPanel(node, desc, extra) {
  atlasClear(node);
  node.appendChild(atlasEl("div", "atlas-ptitle", desc.title));
  const list = atlasEl("div", "atlas-rows");
  for (const [k, v] of desc.rows) {
    const row = atlasEl("div", "atlas-row");
    row.appendChild(atlasEl("span", "atlas-k", k));
    row.appendChild(atlasEl("span", "atlas-v", v));
    list.appendChild(row);
  }
  node.appendChild(list);
  if (extra) node.appendChild(extra);
}
