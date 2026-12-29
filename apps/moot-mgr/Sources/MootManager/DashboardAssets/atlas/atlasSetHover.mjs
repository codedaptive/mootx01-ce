import { atlasHighlight } from "./atlasHighlight.mjs";
import { atlasRenderTip } from "./atlasRenderTip.mjs";
import { atlasSameHit } from "./atlasSameHit.mjs";

// Makes hit the hovered thing: moves the hover highlight and redraws the tooltip.
export function atlasSetHover(a, hit) {
  if (atlasSameHit(a.hover, hit)) return;
  const prev = a.hover;
  a.hover = hit;
  if (prev) atlasHighlight(a, prev, atlasSameHit(a.sel, prev));
  if (hit) atlasHighlight(a, hit, true);
  atlasRenderTip(a);
}
