// Centre { x, z } of cell i of a grid from atlasShelfGrid.
export function atlasShelfCell(grid, i) {
  return {
    x: grid.x + ((i % grid.cols) + 0.5) * grid.cellW,
    z: grid.z + (Math.floor(i / grid.cols) + 0.5) * grid.cellD,
  };
}
