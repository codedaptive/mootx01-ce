import test from "node:test";
import assert from "node:assert/strict";

import { loadPanel } from "./panelTestSupport.mjs";

const { topologyBView } = loadPanel("topologyBView");

test("topologyBView hands the atlas only the page's markup and helpers, and is the atlas view", async (t) => {
  const root = { id: "atlasRoot" };
  const fetchJSON = () => Promise.resolve({});
  const onEvent = () => () => {};
  const mount = () => ({ place: () => null, unmount() {} });
  const given = [];
  const atlasView = (deps) => {
    given.push(deps);
    return { id: "b", label: "City at night", mount, extra: "not a view field" };
  };
  const view = topologyBView({ atlasView, root, fetchJSON, onEvent, other: 1 });
  const rows = [
    ["atlasView is called once", () => assert.equal(given.length, 1)],
    ["it gets exactly root, fetchJSON and onEvent", () => {
      assert.deepEqual(Object.keys(given[0]).sort(), ["fetchJSON", "onEvent", "root"]);
      assert.equal(given[0].root, root);
      assert.equal(given[0].fetchJSON, fetchJSON);
      assert.equal(given[0].onEvent, onEvent);
    }],
    ["the view is id, label and mount only", () => assert.deepEqual(Object.keys(view).sort(), ["id", "label", "mount"])],
    ["id b, label City at night, the atlas's mount", () => {
      assert.equal(view.id, "b");
      assert.equal(view.label, "City at night");
      assert.equal(view.mount, mount);
    }],
  ];
  for (const [label, check] of rows) await t.test(label, check);
});
