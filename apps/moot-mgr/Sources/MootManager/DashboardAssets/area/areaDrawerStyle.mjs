import { atlasDisplayName } from "../atlas/atlasDisplayName.mjs";
import { atlasStateClass } from "../atlas/atlasStateClass.mjs";
import { atlasTombstoned } from "../atlas/atlasTombstoned.mjs";

// The orb shader's mode per glyph class: 0 plain, 2 hollow, 3 contested
// (pulses red), 4 pending (dashed ring). Mode 1, the hatched diamond, is the
// withheld glyph.
const MODE = Object.freeze({ live: 0, ended: 2, contested: 3, pending: 4, tombstoned: 2 });

// A wire drawer's glyph { mode, opacity }. A withheld drawer (R-354) is always
// the withheld glyph, whatever its state. Otherwise the glyph follows its
// state class; a tombstoned drawer is a faint hollow ghost (opacity 0.25), so
// it stays visible rather than vanishing.
export function areaDrawerStyle(drawer) {
  if (atlasDisplayName(drawer, "drawer").withheld) return { mode: 1, opacity: 1 };
  const cls = atlasStateClass(drawer.state, atlasTombstoned(drawer));
  return { mode: MODE[cls], opacity: cls === "tombstoned" ? 0.25 : 1 };
}
