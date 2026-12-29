import test from "node:test";
import assert from "node:assert/strict";

import { loadPanel } from "./panelTestSupport.mjs";

const { topologyDefaultView } = loadPanel("topologyDefaultView");

test("topologyDefaultView takes the stored view this page knows, else the first", async (t) => {
  const rows = [
    ["stored and known", { topologyDefaultView: "a" }, ["b", "a"], "a"],
    ["stored is the first", { topologyDefaultView: "b" }, ["b", "a"], "b"],
    ["stored but unknown here", { topologyDefaultView: "c" }, ["b", "a"], "b"],
    ["absent (config read failed)", {}, ["b"], "b"],
    ["not a string", { topologyDefaultView: 1 }, ["b", "a"], "b"],
    ["null", { topologyDefaultView: null }, ["b", "a"], "b"],
    ["case differs", { topologyDefaultView: "A" }, ["b", "a"], "b"],
  ];
  for (const [label, config, viewIds, expected] of rows) {
    await t.test(label, () => assert.equal(topologyDefaultView(config, viewIds), expected));
  }
});
