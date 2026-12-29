import test from "node:test";
import assert from "node:assert/strict";

import { atlasWeight } from "../atlas/atlasWeight.mjs";
import { atlasSquarify } from "../atlas/atlasSquarify.mjs";
import { atlasInset } from "../atlas/atlasInset.mjs";
import { atlasLayoutEstates } from "../atlas/atlasLayoutEstates.mjs";
import { atlasLayoutChildren } from "../atlas/atlasLayoutChildren.mjs";
import { atlasLinkHeight } from "../atlas/atlasLinkHeight.mjs";
import { AtlasRectIndex } from "../atlas/AtlasRectIndex.mjs";

function near(actual, expected, tolerance = 1e-9) {
  assert.ok(Math.abs(actual - expected) <= tolerance, `${actual} != ${expected}`);
}

function nearRect(actual, expected, tolerance = 1e-9) {
  for (const field of ["x", "z", "w", "d"]) near(actual[field], expected[field], tolerance);
}

test("atlasWeight is the count, or its square root when balanced, never below 1", async (t) => {
  const rows = [
    [0, "true", 1], [1, "true", 1], [-3, "true", 1], [25, "true", 25],
    [0, "balanced", 1], [25, "balanced", 5], [2, "balanced", 1.4142135623730951],
  ];
  for (const [count, mode, expected] of rows) {
    await t.test(`${count} ${mode}`, () => near(atlasWeight(count, mode), expected));
  }
});

test("atlasSquarify lays rows along the short side and keeps area, order and bounds", async (t) => {
  await t.test("the paper's example, every tile worked by hand", () => {
    // Column of the two 6s (width 3); strip of 4 and 3 (depth 7/3) over the
    // remaining 3 × 4; in the remaining 3 × 5/3 each 2 alone is squarer than
    // the pair, so each takes a 6/5-wide column; the 1 takes the last 3/5.
    const items = [6, 6, 4, 3, 2, 2, 1].map((weight, i) => ({ key: String(i), weight }));
    const expected = [
      { x: 0, z: 0, w: 3, d: 2 }, { x: 0, z: 2, w: 3, d: 2 },
      { x: 3, z: 0, w: 12 / 7, d: 7 / 3 }, { x: 33 / 7, z: 0, w: 9 / 7, d: 7 / 3 },
      { x: 3, z: 7 / 3, w: 6 / 5, d: 5 / 3 }, { x: 21 / 5, z: 7 / 3, w: 6 / 5, d: 5 / 3 },
      { x: 27 / 5, z: 7 / 3, w: 3 / 5, d: 5 / 3 },
    ];
    const tiles = atlasSquarify(items, { x: 0, z: 0, w: 6, d: 4 });
    assert.equal(tiles.length, 7);
    tiles.forEach((tile, i) => nearRect(tile, expected[i]));
  });
  await t.test("area, containment, disjointness and permutation", () => {
    // 31 × 13 = 403 and the weights sum to 31, so each tile's area is 13 × weight.
    const rect = { x: -3, z: 7, w: 31, d: 13 };
    const items = [2, 7, 3, 7, 1, 5, 4, 2].map((weight, i) => ({ key: `k${i}`, weight }));
    const tiles = atlasSquarify(items, rect);
    assert.equal(tiles.length, 8);
    tiles.forEach((tile, i) => {
      near(tile.w * tile.d, 13 * items[i].weight, 1e-6);
      assert.ok(tile.x >= -3 - 1e-9 && tile.z >= 7 - 1e-9 && tile.x + tile.w <= 28 + 1e-9 && tile.z + tile.d <= 20 + 1e-9);
      for (const other of tiles.slice(0, i)) {
        assert.ok(tile.x + tile.w <= other.x + 1e-9 || other.x + other.w <= tile.x + 1e-9 ||
          tile.z + tile.d <= other.z + 1e-9 || other.z + other.d <= tile.z + 1e-9);
      }
    });
    const reversed = [...items].reverse();
    const again = atlasSquarify(reversed, rect);
    reversed.forEach((item, j) => assert.deepEqual(again[j], tiles[items.indexOf(item)]));
  });
  await t.test("empty input and a single item", () => {
    const rect = { x: -3, z: 7, w: 31, d: 13 };
    assert.deepEqual(atlasSquarify([], rect), []);
    assert.deepEqual(atlasSquarify([{ key: "only", weight: 5 }], rect), [{ x: -3, z: 7, w: 31, d: 13 }]);
  });
  await t.test("20,000 items fill the rect", () => {
    const items = Array.from({ length: 20000 }, (_, i) => ({ key: `k${i}`, weight: 1 }));
    const tiles = atlasSquarify(items, { x: 0, z: 0, w: 100, d: 100 });
    assert.equal(tiles.length, 20000);
    near(tiles.reduce((sum, tile) => sum + tile.w * tile.d, 0), 10000, 1e-5);
    tiles.forEach((tile) => assert.ok(tile.x >= -1e-9 && tile.z >= -1e-9 &&
      tile.x + tile.w <= 100 + 1e-9 && tile.z + tile.d <= 100 + 1e-9, JSON.stringify(tile)));
    // All pairs would be 2e8 comparisons, so sweep by x: a tile can overlap only
    // the earlier tiles whose x-range is still open where it starts.
    let open = [];
    for (const tile of [...tiles].sort((a, b) => a.x - b.x)) {
      open = open.filter((other) => other.x + other.w > tile.x + 1e-9);
      for (const other of open) {
        if (!(tile.x + tile.w <= other.x + 1e-9 || other.x + other.w <= tile.x + 1e-9 ||
          tile.z + tile.d <= other.z + 1e-9 || other.z + other.d <= tile.z + 1e-9)) {
          assert.fail(`${JSON.stringify(tile)} overlaps ${JSON.stringify(other)}`);
        }
      }
      open.push(tile);
    }
  });
});

test("atlasInset shrinks by the smaller of the gutter and the fraction, never below zero", async (t) => {
  const rows = [
    ["fraction caps", { x: 1, z: 2, w: 10, d: 4 }, 10, 0.25, { x: 2, z: 3, w: 8, d: 2 }],
    ["gutter applies", { x: 1, z: 2, w: 10, d: 4 }, 0.5, 0.25, { x: 1.5, z: 2.5, w: 9, d: 3 }],
    ["clamped at zero", { x: 0, z: 0, w: 2, d: 1 }, 100, 1, { x: 1, z: 1, w: 0, d: 0 }],
  ];
  for (const [label, rect, gutter, fraction, expected] of rows) {
    await t.test(label, () => assert.deepEqual(atlasInset(rect, gutter, fraction), expected));
  }
});

test("atlasLayoutEstates centres proportional islands twelve units apart", async (t) => {
  await t.test("one estate is 100 on a side about the origin", () => {
    assert.deepEqual(atlasLayoutEstates([{ id: "a", drawerCount: 1 }], "true"),
      [{ id: "a", x: -50, z: -50, w: 100, d: 100 }]);
  });
  await t.test("65,095 and 4,000 drawers", () => {
    // side b = 100 · √(4000/65095) = 24.788838611398763; span = 100 + 12 + side b.
    const [a, b] = atlasLayoutEstates([{ id: "a", drawerCount: 65095 }, { id: "b", drawerCount: 4000 }], "true");
    assert.equal(a.id, "a");
    assert.equal(b.id, "b");
    nearRect(a, { x: -68.39441930569938, z: -50, w: 100, d: 100 });
    nearRect(b, { x: 43.60558069430062, z: -12.394419305699381, w: 24.788838611398763, d: 24.788838611398763 });
  });
});

test("atlasLayoutChildren pads the parent and guts each tile", () => {
  // Pad 4 → inner 92 × 92 at (4, 4); two equal tiles 92 × 46; gutter 1 each side.
  const tiles = atlasLayoutChildren([{ key: "a", drawerCount: 1 }, { key: "b", drawerCount: 1 }],
    { x: 0, z: 0, w: 100, d: 100 }, { mode: "true", pad: 4, gutter: 1 });
  assert.ok(tiles instanceof Map);
  assert.deepEqual([...tiles.keys()], ["a", "b"]);
  assert.deepEqual(tiles.get("a"), { x: 5, z: 5, w: 90, d: 44 });
  assert.deepEqual(tiles.get("b"), { x: 5, z: 51, w: 90, d: 44 });
});

test("atlasLinkHeight adds two units per decade above a 0.12 slab", async (t) => {
  for (const [links, expected] of [[-1, 0.12], [0, 0.12], [9, 2.12], [99, 4.12], [999, 6.12]]) {
    await t.test(String(links), () => near(atlasLinkHeight(links), expected));
  }
});

test("AtlasRectIndex finds what a brute-force scan finds", async (t) => {
  await t.test("min edges in, max edges out, first entry wins", () => {
    const first = { key: "first", x: 0, z: 0, w: 2, d: 2 };
    const index = new AtlasRectIndex([first, { key: "second", x: 1, z: 1, w: 2, d: 2 }, { key: "far", x: 10, z: 10, w: 1, d: 1 }]);
    assert.equal(index.size, 3);
    assert.equal(index.at(0, 0).key, "first");
    assert.equal(index.at(1.5, 1.5).key, "first");
    assert.equal(index.at(2, 2).key, "second");
    assert.equal(index.at(10.5, 10.5).key, "far");
    assert.equal(index.at(11, 10.5), null);
    assert.equal(index.at(-1, 0), null);
  });
  let seed = 0x12345678;
  const random = () => { seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0; return seed / 4294967296; };
  for (const count of [0, 1, 500, 20000]) {
    await t.test(`${count} rects`, () => {
      const items = Array.from({ length: count }, (_, i) => ({ key: `k${i}`, weight: 1 + (i % 7) }));
      const entries = atlasSquarify(items, { x: 0, z: 0, w: 100, d: 80 }).map((tile, i) => ({ key: items[i].key, ...tile }));
      const index = new AtlasRectIndex(entries);
      assert.equal(index.size, count);
      for (let i = 0; i < 300; i++) {
        const x = random() * 120 - 10, z = random() * 100 - 10;
        const expected = entries.find((r) => x >= r.x && x < r.x + r.w && z >= r.z && z < r.z + r.d) ?? null;
        assert.equal(index.at(x, z), expected);
      }
    });
  }
});
