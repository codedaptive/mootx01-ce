import { atlasEl } from "../atlas/atlasEl.mjs";

// A key/value grid of [key, value] text pairs (set as text, never as HTML).
export function areaRows(pairs) {
  const list = atlasEl("div", "area-rows");
  for (const [k, v] of pairs) {
    const row = atlasEl("div", "area-row");
    row.append(atlasEl("span", "area-k", k), atlasEl("span", "area-v", v));
    list.appendChild(row);
  }
  return list;
}
