import { atlasCloseRoom } from "./atlasCloseRoom.mjs";
import { atlasFocusWing } from "./atlasFocusWing.mjs";
import { atlasOpenAndFly } from "./atlasOpenAndFly.mjs";
import { atlasRenderInspector } from "./atlasRenderInspector.mjs";
import { atlasWake } from "./atlasWake.mjs";

// Runs an inspector button's action on the selection: "focus" a wing, "open"
// or "close" a room.
export function atlasInspectorAction(a, action) {
  const s = a.sel;
  if (!s) return;
  if (action === "focus" && s.W) atlasFocusWing(a, s.W);
  else if (action === "open" && s.R) atlasOpenAndFly(a, s.R);
  else if (action === "close" && s.R) {
    atlasCloseRoom(a, s.R);
    atlasRenderInspector(a);
    atlasWake(a);
  }
}
