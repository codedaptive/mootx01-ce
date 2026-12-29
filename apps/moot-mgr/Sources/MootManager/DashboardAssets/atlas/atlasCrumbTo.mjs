import { atlasBridges } from "./atlasBridges.mjs";
import { atlasFocusWing } from "./atlasFocusWing.mjs";
import { atlasResetView } from "./atlasResetView.mjs";
import { atlasSelect } from "./atlasSelect.mjs";

// A breadcrumb button: "estate" frames every island with nothing selected;
// "wing" selects and focuses the wing; "room" selects the room.
export function atlasCrumbTo(a, level) {
  const s = a.sel || (a.focused ? { kind: "wing", I: a.focused.island, W: a.focused } : null);
  if (level === "estate") {
    a.focused = null;
    atlasSelect(a, null);
    atlasBridges(a);
    atlasResetView(a);
  } else if (level === "wing" && s && s.W) {
    atlasSelect(a, { kind: "wing", I: s.I, W: s.W });
    atlasFocusWing(a, s.W);
  } else if (level === "room" && s && s.R) {
    atlasSelect(a, { kind: "room", I: s.I, W: s.W, R: s.R });
  }
}
