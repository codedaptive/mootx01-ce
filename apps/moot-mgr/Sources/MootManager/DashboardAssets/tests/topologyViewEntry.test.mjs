import test from "node:test";
import assert from "node:assert/strict";

import { loadPanel } from "./panelTestSupport.mjs";

const { topologyDefaultView } = loadPanel("topologyDefaultView");

const VIEWS = [{ id: "b", label: "City at night" }, { id: "a", label: "Second view" }];

// Fakes for the page: the active view section, the picker, a switcher that
// records show(), and a config read that answers `config` or rejects.
function setup({ config, views = VIEWS, activeView = "topology" }) {
  const shown = [];
  let fetches = 0;
  const picker = {
    value: "", hidden: true, children: [], listeners: {},
    appendChild(child) { this.children.push(child); },
    addEventListener(type, handler) { this.listeners[type] = handler; },
  };
  const active = { dataset: { view: activeView } };
  const roots = { ".view.on": active, "#topoViewPicker": picker };
  const document = { createElement: tag => ({ tagName: tag, value: "", textContent: "" }) };
  const { topologyViewEntry } = loadPanel("topologyViewEntry", { document });
  const entry = topologyViewEntry({
    $: selector => roots[selector],
    views,
    switcher: { ids: () => views.map(view => view.id), show: id => shown.push(id) },
    fetchConfig: () => { fetches++; return config === undefined ? Promise.reject(new Error("503")) : Promise.resolve(config); },
    defaultView: topologyDefaultView,
  });
  return { entry, picker, active, shown, fetches: () => fetches };
}

test("enter shows the configured default once read, then the remembered choice", async (t) => {
  const rows = [
    ["stored default", { topologyDefaultView: "a" }, ["a"], "a"],
    ["unknown stored default", { topologyDefaultView: "zz" }, ["b"], "b"],
    ["config read fails", undefined, ["b"], "b"],
  ];
  for (const [label, config, shown, pickerValue] of rows) {
    await t.test(label, async () => {
      const page = setup({ config });
      await page.entry.enter();
      assert.deepEqual(page.shown, shown);
      assert.equal(page.picker.value, pickerValue);
      assert.equal(page.fetches(), 1);
    });
  }
  await t.test("a second entry reads the config no more", async () => {
    const page = setup({ config: { topologyDefaultView: "a" } });
    await page.entry.enter();
    await page.entry.enter();
    assert.deepEqual(page.shown, ["a", "a"]);
    assert.equal(page.fetches(), 1);
  });
  await t.test("a user who left Topology before the config answered gets nothing mounted", async () => {
    const page = setup({ config: { topologyDefaultView: "a" }, activeView: "overview" });
    await page.entry.enter();
    assert.deepEqual(page.shown, []);
    assert.equal(page.picker.value, "");
  });
  await t.test("the picker's choice is shown and re-shown on the next entry", async () => {
    const page = setup({ config: { topologyDefaultView: "a" } });
    page.entry.fillPicker();
    await page.entry.enter();
    page.picker.value = "b";
    page.picker.listeners.change();
    await page.entry.enter();
    assert.deepEqual(page.shown, ["a", "b", "b"]);
    assert.equal(page.fetches(), 1);
  });
});

test("fillPicker lists every view and unhides the picker only for two or more", async (t) => {
  const rows = [
    ["one view stays hidden", VIEWS.slice(0, 1), true, [["b", "City at night"]]],
    ["two views show", VIEWS, false, [["b", "City at night"], ["a", "Second view"]]],
  ];
  for (const [label, views, hidden, options] of rows) {
    await t.test(label, () => {
      const page = setup({ config: {}, views });
      page.entry.fillPicker();
      assert.equal(page.picker.hidden, hidden);
      assert.deepEqual(page.picker.children.map(option => [option.value, option.textContent]), options);
    });
  }
});
