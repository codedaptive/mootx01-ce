import { atlasEl } from "../atlas/atlasEl.mjs";
import { atlasNum } from "../atlas/atlasNum.mjs";

// One stacked bar of an open room's tallies: title, a strip of segments sized
// by count, and a key of each word with its share. entries are [word, count]
// (areaRoomStats: wire words or "n/a", never an id or a label); colorOf(word)
// is its CSS colour.
export function areaBars(title, entries, colorOf) {
  const box = atlasEl("div", "area-bars");
  box.appendChild(atlasEl("div", "area-sub", title));
  const total = entries.reduce((sum, e) => sum + e[1], 0) || 1;
  const strip = atlasEl("div", "area-strip");
  const keys = atlasEl("div", "area-keys");
  for (const [word, count] of entries) {
    const seg = atlasEl("i");
    seg.style.flexGrow = String(count);
    seg.style.background = colorOf(word);
    seg.title = word + " " + atlasNum(count);
    strip.appendChild(seg);
    const row = atlasEl("span");
    const swatch = atlasEl("i");
    swatch.style.background = colorOf(word);
    const share = count / total;
    row.append(swatch, word + " " + (100 * share).toFixed(share < 0.1 ? 1 : 0) + "%");
    keys.appendChild(row);
  }
  box.append(strip, keys);
  return box;
}
