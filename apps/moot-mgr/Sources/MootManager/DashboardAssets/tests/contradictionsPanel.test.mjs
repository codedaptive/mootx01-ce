import test from "node:test";
import assert from "node:assert/strict";
import { fakeDOM, loadPanel, plain, visibleText } from "./panelTestSupport.mjs";

const data = {
  tunnels: [
    { id: "t1", lifecycle: "active", sourceDrawerId: "d1", targetDrawerId: "d2" },
    { id: "t2", lifecycle: "proposed" },
  ],
  conflictingFacts: [{ subject: "bird", predicate: "color", objects: ["red", "blue"] }],
  totalContradictionCount: 13,
  totalConflictingFactGroupCount: 17,
  withheldContradictionCount: 3,
  withheldConflictingFactGroupCount: 5,
};

test("summary includes tunnel endpoints, missing endpoints, and joined fact objects", () => {
  const result = JSON.stringify(plain(loadPanel("contradictionsPanel").contradictionSummary(data)));
  for (const value of ["t1", "active", "d1", "d2", "t2", "proposed", "-", "bird", "color", "red, blue"]) {
    assert.ok(result.includes(JSON.stringify(value)), `missing ${value}`);
  }
});

test("summary names each of the four read counts with its own value", () => {
  const result = plain(loadPanel("contradictionsPanel").contradictionSummary(data));
  const text = JSON.stringify(result);
  for (const [name, value] of Object.entries({
    totalContradictionCount: 13, totalConflictingFactGroupCount: 17,
    withheldContradictionCount: 3, withheldConflictingFactGroupCount: 5,
  })) {
    assert.match(text, new RegExp(`${name}[^0-9]*${value}(?![0-9])`));
  }
});

test("refresh displays rows, then a refusal clears them and displays its text", async () => {
  const dom = fakeDOM();
  let reply = { ok: true, data };
  const panel = loadPanel("contradictionsPanel", { document: dom.document }).contradictionsPanel(dom.$, { get: async () => reply });
  await panel.refresh();
  assert.ok([...dom.roots.values()].flatMap(visibleText).includes("t1"));
  reply = { ok: false, text: "X" };
  await panel.refresh();
  const text = [...dom.roots.values()].flatMap(visibleText);
  assert.ok(text.includes("X"));
  assert.ok(!text.includes("t1"));
});
