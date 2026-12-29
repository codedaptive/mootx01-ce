import { atlasSameHit } from "./atlasSameHit.mjs";

// Sets the highlight of hit's block (a wing aggregate or a drawn room) from
// the run's selection and hover: 2 selected, 1 hovered, 0 neither or when off.
export function atlasHighlight(a, hit, on) {
  if (!hit) return;
  let layer = null, i = 0;
  if (hit.kind === "wing") { layer = a.wingLayer; i = hit.W.slot; }
  else if (hit.kind === "room" && hit.W.state === "loaded") { layer = a.roomLayer; i = hit.W.roomStart + hit.R.local; }
  if (!layer) return;
  layer.highlight(i, on ? (atlasSameHit(a.sel, hit) ? 2 : atlasSameHit(a.hover, hit) ? 1 : 0) : 0);
  a.dirty = true;
}
