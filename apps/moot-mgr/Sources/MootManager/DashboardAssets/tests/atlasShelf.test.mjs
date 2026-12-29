import test from "node:test";
import assert from "node:assert/strict";

import { atlasShelfGrid } from "../atlas/atlasShelfGrid.mjs";
import { atlasShelfCell } from "../atlas/atlasShelfCell.mjs";
import { atlasShelfIndexAt } from "../atlas/atlasShelfIndexAt.mjs";

function near(actual, expected, tolerance = 1e-9) {
  assert.ok(Math.abs(actual - expected) <= tolerance, `${actual} != ${expected}`);
}

// 5 of 10 drawers in a 10 × 4 room: the shelf is the half nearest x = 0,
// 5 × 4, in ceil(√(5·5/4)) = 3 columns and 2 rows of 5/3 × 2 cells.
const HALF = { cols: 3, rows: 2, cellW: 5 / 3, cellD: 2, x: 0, z: 0, w: 5, d: 4, loaded: 5, total: 10, fraction: 0.5 };

test("atlasShelfGrid fills loaded/total of the room along its longer side", async (t) => {
  const rows = [
    ["truncated, along x", [5, 10, { x: 0, z: 0, w: 10, d: 4 }], HALF],
    ["whole, square", [4, 4, { x: 0, z: 0, w: 4, d: 4 }],
      { cols: 2, rows: 2, cellW: 2, cellD: 2, x: 0, z: 0, w: 4, d: 4, loaded: 4, total: 4, fraction: 1 }],
    ["total below loaded, along z", [5, 2, { x: 1, z: 2, w: 3, d: 12 }],
      { cols: 2, rows: 3, cellW: 1.5, cellD: 4, x: 1, z: 2, w: 3, d: 12, loaded: 5, total: 5, fraction: 1 }],
    ["nothing loaded", [0, 10, { x: 0, z: 0, w: 10, d: 10 }],
      { cols: 0, rows: 0, cellW: 0, cellD: 0, x: 0, z: 0, w: 0, d: 10, loaded: 0, total: 10, fraction: 0 }],
  ];
  for (const [label, args, expected] of rows) {
    await t.test(label, () => assert.deepEqual(atlasShelfGrid(...args), expected));
  }
});

test("atlasShelfCell gives row-major cell centres from the min corner", async (t) => {
  const rows = [[0, { x: 5 / 6, z: 1 }], [2, { x: 25 / 6, z: 1 }], [3, { x: 5 / 6, z: 3 }], [4, { x: 2.5, z: 3 }]];
  for (const [i, expected] of rows) {
    await t.test(String(i), () => {
      const cell = atlasShelfCell(HALF, i);
      near(cell.x, expected.x);
      near(cell.z, expected.z);
    });
  }
});

test("atlasShelfIndexAt finds the drawer under a point and round-trips every cell", async (t) => {
  const rows = [
    ["first cell", 0.1, 0.1, 0], ["second row", 2.5, 3, 4], ["past the last drawer", 4.9, 3.9, -1],
    ["before the shelf", -0.1, 1, -1], ["in the unloaded part", 5, 1, -1], ["beyond the depth", 1, 4, -1],
  ];
  for (const [label, x, z, expected] of rows) {
    await t.test(label, () => assert.equal(atlasShelfIndexAt(HALF, x, z), expected));
  }
  await t.test("an empty shelf has no drawers", () => {
    assert.equal(atlasShelfIndexAt(atlasShelfGrid(0, 10, { x: 0, z: 0, w: 10, d: 10 }), 0, 0), -1);
  });
  for (const rect of [{ x: 3, z: -2, w: 20, d: 5 }, { x: -4, z: 2, w: 3, d: 18 }, { x: 0, z: 0, w: 10, d: 10 }]) {
    for (const loaded of [1, 2, 5, 13, 40]) for (const total of [loaded, loaded * 3]) {
      await t.test(`round trip ${loaded}/${total} in ${rect.w} × ${rect.d}`, () => {
        const grid = atlasShelfGrid(loaded, total, rect);
        near(grid.w * grid.d, (rect.w * rect.d * loaded) / total, 1e-9);
        for (let i = 0; i < loaded; i++) {
          const cell = atlasShelfCell(grid, i);
          assert.ok(cell.x >= grid.x && cell.x < grid.x + grid.w && cell.z >= grid.z && cell.z < grid.z + grid.d);
          assert.equal(atlasShelfIndexAt(grid, cell.x, cell.z), i);
        }
      });
    }
  }
});
