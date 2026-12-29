import test from "node:test";
import assert from "node:assert/strict";

import { loadPanel, plain } from "./panelTestSupport.mjs";

const { topologyMakeDefault } = loadPanel("topologyMakeDefault");

const VIEWS = [{ id: "b", label: "City at night" }, { id: "a", label: "Area map" }];

// Fakes for the page: the button (records its click handler), the status tag,
// a switcher whose current() answers `shown`, and a call that records each POST
// and answers `reply`.
function setup({ views = VIEWS, shown = "a", reply = { ok: true, data: {} } } = {}) {
  const button = { hidden: false, listeners: {}, addEventListener(type, handler) { this.listeners[type] = handler; } };
  const status = { hidden: true, textContent: "" };
  const roots = { "#topoMakeDefault": button, "#topoDefaultStatus": status };
  const posts = [];
  const call = { async post(path, body) { posts.push([path, plain(body)]); return reply; } };
  topologyMakeDefault(selector => roots[selector], views, { current: () => shown }, call);
  return { button, status, posts };
}

test("topologyMakeDefault shows the button for two or more views and stores the shown view on click", async (t) => {
  const visibility = [
    ["one view keeps the button hidden", VIEWS.slice(0, 1), true],
    ["two views show the button", VIEWS, false],
  ];
  for (const [label, views, hidden] of visibility) {
    await t.test(label, () => assert.equal(setup({ views }).button.hidden, hidden));
  }
  const clicks = [
    ["the shown view a is stored", "a", { ok: true, data: {} },
      [["/api/control/topology/default-view", { view: "a" }]], "Area map opens by default."],
    ["the shown view b is stored", "b", { ok: true, data: {} },
      [["/api/control/topology/default-view", { view: "b" }]], "City at night opens by default."],
    ["a refused call shows the call's text", "a", { ok: false, text: "Enter moot-mgr's control token first." },
      [["/api/control/topology/default-view", { view: "a" }]], "Enter moot-mgr's control token first."],
  ];
  for (const [label, shown, reply, posts, text] of clicks) {
    await t.test(label, async () => {
      const page = setup({ shown, reply });
      await page.button.listeners.click();
      assert.deepEqual(page.posts, posts);
      assert.equal(page.status.textContent, text);
      assert.equal(page.status.hidden, false);
    });
  }
  await t.test("with no view shown a click posts nothing and says nothing", async () => {
    const page = setup({ shown: null });
    await page.button.listeners.click();
    assert.deepEqual(page.posts, []);
    assert.equal(page.status.textContent, "");
    assert.equal(page.status.hidden, true);
  });
});
