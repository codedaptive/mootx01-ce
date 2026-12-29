import { atlasEl } from "./atlasEl.mjs";
import { atlasEventLine } from "./atlasEventLine.mjs";
import { atlasEventRoute } from "./atlasEventRoute.mjs";
import { atlasNum } from "./atlasNum.mjs";
import { atlasWake } from "./atlasWake.mjs";

// The open room holding drawer `id` of the selected estate `estate`
// (matched without case), with the drawer's index, or null.
function find(a, estate, id) {
  const key = String(estate).toLowerCase();
  for (const R of a.openRooms) {
    if (R.wing.island.id.toLowerCase() !== key) continue;
    const i = R.open.idIndex.get(id);
    if (i !== undefined) return { R, i };
  }
  return null;
}

// One live event { ts, kind, nounType, estate, dropbox, drawerId? } of
// /api/events. A capture of a loaded drawer rings it; any event of a loaded
// drawer gets a feed line (atlasEventLine: never a container name). A
// selected estate's event whose drawer is not loaded counts in the feed
// header, and another estate's as "+N elsewhere". The feed keeps four lines.
export function atlasLive(a, ev) {
  if (!ev || typeof ev !== "object") return;
  const selected = new Set([...a.islands.keys()].map((id) => id.toLowerCase()));
  const route = atlasEventRoute(ev, selected, (estate, id) => find(a, estate, id) !== null);
  if (route === "elsewhere" || route === "notLoaded") {
    if (route === "elsewhere") a.elsewhere++;
    else a.notLoaded++;
    const parts = [];
    if (a.notLoaded) parts.push(atlasNum(a.notLoaded) + " here, not loaded");
    if (a.elsewhere) parts.push("+" + atlasNum(a.elsewhere) + " elsewhere");
    a.el.feedHead.textContent = parts.join(" · ");
    a.el.feedHead.hidden = false;
    return;
  }
  const at = find(a, ev.estate, ev.drawerId);
  const line = atlasEventLine(ev, {
    estate: (id) => a.estates.find((e) => e.id.toLowerCase() === String(id).toLowerCase()) || null,
    drawer: () => at.R.open.drawers[at.i],
  });
  const row = atlasEl("div", "atlas-fline atlas-tone-" + line.tone);
  row.append(atlasEl("span", "atlas-fdot"), atlasEl("span", null, line.text));
  a.el.feed.appendChild(row);
  const lines = a.el.feed.querySelectorAll(".atlas-fline");
  for (let k = 0; k < lines.length - 4; k++) lines[k].remove();
  if (route !== "ring") return;
  const O = at.R.open;
  a.rings.add({ x: O.pos[at.i * 3], y: O.y, z: O.pos[at.i * 3 + 2], r: Math.max(0.15, (O.shelves.cell[at.i] || 0.1) * 1.4) },
    a.u.uTime.value);
  atlasWake(a);
}
