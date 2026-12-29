import { atlasHighlight } from "./atlasHighlight.mjs";
import { atlasRenderCrumbs } from "./atlasRenderCrumbs.mjs";
import { atlasRenderInspector } from "./atlasRenderInspector.mjs";
import { atlasSameHit } from "./atlasSameHit.mjs";
import { atlasWake } from "./atlasWake.mjs";

// Pins hit as the selection (an estate's bare ground selects nothing): moves
// the highlight, marks its open room recently used, and redraws the inspector
// and breadcrumb.
export function atlasSelect(a, hit) {
  const prev = a.sel;
  a.sel = hit && hit.kind !== "estate" ? hit : null;
  if (prev) atlasHighlight(a, prev, atlasSameHit(a.hover, prev));
  if (a.sel) atlasHighlight(a, a.sel, true);
  if (a.sel && a.sel.R && a.sel.R.open) a.budget.touch(a.sel.R.budgetKey);
  atlasRenderInspector(a);
  atlasRenderCrumbs(a);
  atlasWake(a);
}
