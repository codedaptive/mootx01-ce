import test from "node:test";
import assert from "node:assert/strict";

import { loadPanel } from "./panelTestSupport.mjs";

const { topologyAView } = loadPanel("topologyAView");

test("topologyAView hands the area map only the page's markup and helpers, and is the area view", async (t) => {
  const root = { id: "areaRoot" };
  const fetchJSON = () => Promise.resolve({});
  const onEvent = () => () => {};
  const mount = () => ({ place: () => null, unmount() {} });
  const given = [];
  const areaView = (deps) => {
    given.push(deps);
    return { id: "a", label: "Area map", mount, extra: "not a view field" };
  };
  const view = topologyAView({ areaView, root, fetchJSON, onEvent, other: 1 });
  const rows = [
    ["areaView is called once", () => assert.equal(given.length, 1)],
    ["it gets exactly root, fetchJSON and onEvent", () => {
      assert.deepEqual(Object.keys(given[0]).sort(), ["fetchJSON", "onEvent", "root"]);
      assert.equal(given[0].root, root);
      assert.equal(given[0].fetchJSON, fetchJSON);
      assert.equal(given[0].onEvent, onEvent);
    }],
    ["the view is id, label and mount only", () => assert.deepEqual(Object.keys(view).sort(), ["id", "label", "mount"])],
    ["id a, label Area map, the area view's mount", () => {
      assert.equal(view.id, "a");
      assert.equal(view.label, "Area map");
      assert.equal(view.mount, mount);
    }],
  ];
  for (const [label, check] of rows) await t.test(label, check);
});
