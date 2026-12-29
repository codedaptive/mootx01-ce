// Shelf grid for a room's loaded drawers. total is the room's drawer count
// (raised to loaded when smaller). The loaded drawers fill loaded/total of the
// rect from its min corner along the longer side; the rest of the rect is the
// room's unloaded part. Cells are square-ish, row-major, index 0 at the min
// corner. Returns { cols, rows, cellW, cellD, x, z, w, d, loaded, total, fraction }.
export function atlasShelfGrid(loaded, total, rect) {
  const all = Math.max(total, loaded);
  const fraction = loaded > 0 ? loaded / all : 0;
  const alongX = rect.w >= rect.d;
  const w = alongX ? rect.w * fraction : rect.w;
  const d = alongX ? rect.d : rect.d * fraction;
  const cols = loaded > 0 ? Math.max(1, Math.ceil(Math.sqrt((loaded * w) / d))) : 0;
  const rows = loaded > 0 ? Math.ceil(loaded / cols) : 0;
  return {
    cols, rows, cellW: cols ? w / cols : 0, cellD: rows ? d / rows : 0,
    x: rect.x, z: rect.z, w, d, loaded, total: all, fraction,
  };
}
