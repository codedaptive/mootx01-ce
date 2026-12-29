import { atlasClear } from "../atlas/atlasClear.mjs";
import { atlasEl } from "../atlas/atlasEl.mjs";
import { atlasEventLine } from "../atlas/atlasEventLine.mjs";
import { atlasEventRoute } from "../atlas/atlasEventRoute.mjs";
import { areaRipple } from "./areaRipple.mjs";

// The capture ripple's colour (the dashboard's orange accent).
const CAPTURE_RGB = [1.0, 0.55, 0.0];
const FEED_LINES = 4;
const FEED_MS = 9000;

// The open room holding drawer `id` of estate `estate` (matched without
// case), with the drawer's index, or null.
function find(s, estate, id) {
  const key = String(estate).toLowerCase();
  for (const layer of s.layers.values()) {
    if (layer.room.estate.id.toLowerCase() !== key) continue;
    const i = layer.idIndex.get(id);
    if (i !== undefined) return { layer, i };
  }
  return null;
}

// One live event { ts, kind, estate, drawerId?, ... } of the page's stream,
// routed by atlasEventRoute: a capture of a loaded drawer ripples on it;
// other events ripple nothing. Every event adds a feed line worded by
// atlasEventLine (the event kind, the estate's display name and the drawer's
// display text: never an id, never a wing or room name). The feed keeps
// four lines and clears 9 s after the last one.
export function areaLive(s, ev) {
  if (!ev || typeof ev !== "object") return;
  const selected = new Set(s.shown.map((id) => id.toLowerCase()));
  const route = atlasEventRoute(ev, selected, (estate, id) => find(s, estate, id) !== null);
  const at = route === "ring" || route === "line" ? find(s, ev.estate, ev.drawerId) : null;
  const line = atlasEventLine(ev, {
    estate: (id) => s.rows.find((r) => r.id.toLowerCase() === String(id).toLowerCase()) || null,
    drawer: () => (at ? at.layer.drawers[at.i] : null),
  });
  const row = atlasEl("div", "area-fline area-tone-" + line.tone);
  row.append(atlasEl("span", "area-fdot"), atlasEl("span", null, line.text));
  const feed = s.el.feed;
  feed.appendChild(row);
  while (feed.childElementCount > FEED_LINES) feed.firstElementChild.remove();
  clearTimeout(s.feedTimer);
  s.feedTimer = setTimeout(() => atlasClear(feed), FEED_MS);
  if (route !== "ring") return;
  const L = at.layer, i = at.i;
  areaRipple(s, L.pos[i * 3], L.pos[i * 3 + 1], L.pos[i * 3 + 2], L.room.r * 0.08, CAPTURE_RGB);
}
