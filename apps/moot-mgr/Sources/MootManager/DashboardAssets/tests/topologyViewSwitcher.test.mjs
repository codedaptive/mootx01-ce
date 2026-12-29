import test from "node:test";
import assert from "node:assert/strict";

import { loadPanel, plain } from "./panelTestSupport.mjs";

const { topologyViewSwitcher } = loadPanel("topologyViewSwitcher");

// Two views that log every mount, place and unmount; each handle's place names its view.
function setup() {
  const log = [];
  const view = (id) => ({
    id, label: `View ${id}`,
    mount(place) {
      log.push(["mount", id, place]);
      return {
        place() { log.push(["place", id]); return { estate: "e-1", level: "community", focus: `${id}-focus` }; },
        unmount() { log.push(["unmount", id]); },
      };
    },
  });
  return { log, switcher: topologyViewSwitcher([view("b"), view("a")]) };
}

test("topologyViewSwitcher mounts one view at a time and carries its place", async (t) => {
  const rows = [
    ["ids in view order, nothing shown", [], null, []],
    ["first show mounts with no place", [["show", "a"]], "a", [["mount", "a", null]]],
    ["same view is a no-op", [["show", "a"], ["show", "a"]], "a", [["mount", "a", null]]],
    ["switch reads place, unmounts, mounts with it", [["show", "a"], ["show", "b"]], "b", [
      ["mount", "a", null], ["place", "a"], ["unmount", "a"],
      ["mount", "b", { estate: "e-1", level: "community", focus: "a-focus" }]]],
    ["unknown id shows the first view", [["show", "zz"]], "b", [["mount", "b", null]]],
    ["unknown id while the first view shows is a no-op", [["show", "b"], ["show", "zz"]], "b", [["mount", "b", null]]],
    ["unknown id switches away from another view", [["show", "a"], ["show", "zz"]], "b", [
      ["mount", "a", null], ["place", "a"], ["unmount", "a"],
      ["mount", "b", { estate: "e-1", level: "community", focus: "a-focus" }]]],
    ["teardown unmounts and clears", [["show", "a"], ["teardown"]], null, [["mount", "a", null], ["unmount", "a"]]],
    ["teardown with nothing shown does nothing", [["teardown"]], null, []],
    ["show after teardown mounts with no place", [["show", "a"], ["teardown"], ["show", "a"]], "a", [
      ["mount", "a", null], ["unmount", "a"], ["mount", "a", null]]],
  ];
  for (const [label, steps, current, expected] of rows) {
    await t.test(label, () => {
      const { log, switcher } = setup();
      for (const [method, id] of steps) switcher[method](id);
      assert.deepEqual(plain(switcher.ids()), ["b", "a"]);
      assert.equal(switcher.current(), current);
      assert.deepEqual(log, expected);
    });
  }
});
