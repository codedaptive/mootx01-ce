import { atlasBridges } from "./atlasBridges.mjs";
import { atlasCloseRoom } from "./atlasCloseRoom.mjs";
import { atlasFocusWing } from "./atlasFocusWing.mjs";
import { atlasResetView } from "./atlasResetView.mjs";
import { atlasSelect } from "./atlasSelect.mjs";

// Esc and Up, one level out: a drawer → its room; a room → closed, back to its
// district; a district or nothing → every island framed, nothing focused.
export function atlasUp(a) {
  const s = a.sel;
  if (s && s.kind === "drawer") {
    atlasSelect(a, { kind: "room", I: s.I, W: s.W, R: s.R });
    return;
  }
  if (s && s.kind === "room") {
    if (s.R.open) atlasCloseRoom(a, s.R);
    atlasSelect(a, { kind: "wing", I: s.I, W: s.W });
    atlasFocusWing(a, s.W);
    return;
  }
  a.focused = null;
  atlasSelect(a, null);
  atlasBridges(a);
  atlasResetView(a);
}
