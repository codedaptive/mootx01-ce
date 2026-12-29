import { atlasBandAlpha } from "./atlasBandAlpha.mjs";
import { atlasDrawerRgb } from "./atlasDrawerRgb.mjs";
import { atlasRecency } from "./atlasRecency.mjs";
import { atlasSensClass } from "./atlasSensClass.mjs";
import { atlasStateClass } from "./atlasStateClass.mjs";
import { atlasTombstoned } from "./atlasTombstoned.mjs";

const GLYPH = { live: 0, pending: 1, contested: 2, ended: 3, tombstoned: 4 };
const RESTRICTED = 5, SECRET = 6;

// Fills open room O's point colours and glyphs: hue by the colour mode, glyph
// by state class (a restricted or secret drawer, or one with no known tier, is
// a redaction square instead), fact ring alpha by confidence, size by
// centrality (1 + 1.6·√centrality), brightness by recency.
export function atlasPaintRoom(a, O) {
  O.drawers.forEach((drawer, i) => {
    const sens = atlasSensClass(drawer);
    const state = atlasStateClass(drawer.state, atlasTombstoned(drawer));
    const centrality = Math.max(0, Math.min(1, Number(drawer.centrality) || 0));
    O.colour.set(atlasDrawerRgb(a.colourMode, drawer, a.communityCounts), i * 3);
    O.glyph.set([sens === 3 ? SECRET : sens === 2 ? RESTRICTED : GLYPH[state],
      drawer.factCount > 0 ? atlasBandAlpha(drawer.confidence) : 0, 1 + 1.6 * Math.sqrt(centrality),
      0.45 + 0.55 * atlasRecency(Date.parse(drawer.lastActiveTs), O.snapshotMs)], i * 4);
  });
  O.colourAttr.needsUpdate = O.glyphAttr.needsUpdate = true;
}
