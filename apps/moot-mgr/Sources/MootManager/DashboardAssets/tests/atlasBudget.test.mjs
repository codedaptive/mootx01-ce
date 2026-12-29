import test from "node:test";
import assert from "node:assert/strict";

import { AtlasRoomBudget } from "../atlas/AtlasRoomBudget.mjs";
import { atlasWingLoadOrder } from "../atlas/atlasWingLoadOrder.mjs";

test("AtlasRoomBudget evicts least recently used rooms until both limits hold", async (t) => {
  await t.test("LRU order, eviction by both limits, close", () => {
    const budget = new AtlasRoomBudget({ maxRooms: 2, maxDrawers: 10 });
    assert.deepEqual(budget.open("a", 4), []);
    assert.deepEqual(budget.open("b", 4), []);
    budget.touch("a");
    assert.deepEqual(budget.keys, ["b", "a"]);
    assert.equal(budget.drawers, 8);
    assert.deepEqual(budget.open("c", 7), ["b", "a"]);
    assert.deepEqual(budget.keys, ["c"]);
    assert.equal(budget.drawers, 7);
    assert.equal(budget.has("a"), false);
    assert.equal(budget.has("c"), true);
    budget.close("c");
    assert.deepEqual(budget.keys, []);
    assert.equal(budget.drawers, 0);
  });
  await t.test("the room limit alone evicts the oldest", () => {
    const budget = new AtlasRoomBudget({ maxRooms: 2, maxDrawers: 100 });
    budget.open("a", 1);
    budget.open("b", 1);
    assert.deepEqual(budget.open("c", 1), ["a"]);
    assert.deepEqual(budget.keys, ["b", "c"]);
  });
  await t.test("reopening a room replaces its count and makes it newest", () => {
    const budget = new AtlasRoomBudget({ maxRooms: 3, maxDrawers: 100 });
    budget.open("a", 5);
    budget.open("b", 2);
    assert.deepEqual(budget.open("a", 9), []);
    assert.deepEqual(budget.keys, ["b", "a"]);
    assert.equal(budget.drawers, 11);
  });
  await t.test("pinned and just-opened rooms are never evicted, even over budget", () => {
    const budget = new AtlasRoomBudget({ maxRooms: 1, maxDrawers: 3 });
    budget.open("pinned", 2);
    assert.deepEqual(budget.open("new", 8, ["pinned"]), []);
    assert.deepEqual(budget.keys, ["pinned", "new"]);
    assert.equal(budget.drawers, 10);
    assert.deepEqual(budget.open("new", 1), ["pinned"]);
    assert.deepEqual(budget.keys, ["new"]);
    assert.equal(budget.drawers, 1);
  });
  await t.test("touch and close of an unknown room change nothing", () => {
    const budget = new AtlasRoomBudget({ maxRooms: 2, maxDrawers: 10 });
    budget.open("a", 3);
    budget.touch("zz");
    budget.close("zz");
    assert.deepEqual(budget.keys, ["a"]);
    assert.equal(budget.drawers, 3);
  });
});

test("atlasWingLoadOrder sorts by drawer count descending, then key", async (t) => {
  const rows = [
    ["ties by key", [{ key: "b", drawerCount: 5 }, { key: "c", drawerCount: 1 }, { key: "a", drawerCount: 5 }], ["a", "b", "c"]],
    ["counts first", [{ key: "a", drawerCount: 1 }, { key: "z", drawerCount: 9 }], ["z", "a"]],
    ["code-unit key order", [{ key: "b", drawerCount: 2 }, { key: "B", drawerCount: 2 }], ["B", "b"]],
    ["empty", [], []],
  ];
  for (const [label, wings, expected] of rows) {
    await t.test(label, () => assert.deepEqual(atlasWingLoadOrder(wings), expected));
  }
});
