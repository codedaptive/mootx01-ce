// The drawer index whose cell of a grid from atlasShelfGrid contains (x, z),
// or -1 outside the shelf or past the last loaded drawer.
export function atlasShelfIndexAt(grid, x, z) {
  if (grid.loaded === 0 || x < grid.x || z < grid.z || x >= grid.x + grid.w || z >= grid.z + grid.d) return -1;
  const col = Math.min(grid.cols - 1, Math.floor((x - grid.x) / grid.cellW));
  const row = Math.min(grid.rows - 1, Math.floor((z - grid.z) / grid.cellD));
  const i = row * grid.cols + col;
  return i < grid.loaded ? i : -1;
}
