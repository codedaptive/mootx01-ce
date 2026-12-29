import { atlasConfig } from "./atlasConfig.mjs";
import { atlasCoverage } from "./atlasCoverage.mjs";
import { atlasRepaintAll } from "./atlasRepaintAll.mjs";

// Closes open room R: disposes its buffers and restores its block. A drawer
// selection in it becomes the room's selection.
export function atlasCloseRoom(a, R) {
  const O = R.open;
  if (!O) return;
  for (const m of O.meshes) { a.scene.remove(m); m.geometry.dispose(); }
  for (const m of O.materials) m.dispose();
  if (O.arcs) O.arcs.dispose();
  a.contested -= O.contested;
  a.drawersLoaded -= O.n;
  a.budget.close(R.budgetKey);
  a.openRooms.delete(R);
  R.open = null;
  if (R.wing.state === "loaded" && R.wing.rooms[R.local] === R) {
    a.roomLayer.animate(R.wing.roomStart + R.local, R.height, 0, a.u.uTime.value, atlasConfig.easeS);
    a.animUntil = Math.max(a.animUntil, a.u.uTime.value + atlasConfig.easeS);
  }
  if (a.hover && a.hover.R === R) a.hover = null;
  if (a.sel && a.sel.R === R && a.sel.kind === "drawer") a.sel = { kind: "room", I: R.wing.island, W: R.wing, R };
  if (a.colourMode === "community") atlasRepaintAll(a);
  atlasCoverage(a);
  a.dirty = a.labelsDirty = true;
}
