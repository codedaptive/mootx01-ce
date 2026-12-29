import { atlasCommunityRgb } from "./atlasCommunityRgb.mjs";
import { atlasEncoding } from "./atlasEncoding.mjs";
import { atlasHex } from "./atlasHex.mjs";
import { atlasStateClass } from "./atlasStateClass.mjs";
import { atlasTombstoned } from "./atlasTombstoned.mjs";
import { atlasTrustedFdcCode } from "./atlasTrustedFdcCode.mjs";
import { atlasWithheld } from "./atlasWithheld.mjs";

const TRUST = new Map(atlasEncoding.trust.map((t) => [t.name, atlasHex(t.color)]));
const STATE = new Map(Object.entries(atlasEncoding.stateHues).map(([k, v]) => [k, atlasHex(v)]));
const CODE = atlasEncoding.codeHues.map(atlasHex);
const GREY = atlasHex(atlasEncoding.grey);

// A drawer's point hue [r, g, b] in colour mode "trust" (the default), "state",
// "community" or "code". community: by communityId when that id is seen at
// least twice among the loaded drawers (communityCounts), else grey. code: by
// the FDC main class of a trusted code on a drawer that is not withheld, else
// grey. An unknown trust word is grey.
export function atlasDrawerRgb(mode, drawer, communityCounts) {
  switch (mode) {
    case "state": return STATE.get(atlasStateClass(drawer.state, atlasTombstoned(drawer)));
    case "community":
      return (communityCounts.get(drawer.communityId) || 0) >= 2 ? atlasCommunityRgb(drawer.communityId) : GREY;
    case "code": {
      const code = atlasWithheld(drawer.sensitivity) ? null : atlasTrustedFdcCode(drawer.udcCode);
      return code ? CODE[Number(code[0])] : GREY;
    }
    default: return TRUST.get(drawer.trust) ?? GREY;
  }
}
