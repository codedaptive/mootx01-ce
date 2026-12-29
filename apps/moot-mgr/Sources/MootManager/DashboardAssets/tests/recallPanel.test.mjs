import test from "node:test";
import assert from "node:assert/strict";
import { fakeDOM, loadPanel, plain, visibleText } from "./panelTestSupport.mjs";

const payload = {
  reply: "A verbatim reply <not markup>",
  results: [
    { memoryId: "m1", eventTime: "2026-01-02", score: 0.9, subject: "First", excerpt: "Excerpt" },
    { memoryId: "m2", eventTime: "2026-01-03", score: 0.4 },
  ],
};

function strings(row) {
  return Object.values(row).filter(value => typeof value === "string");
}

test("recall rows preserve order and use the documented missing-field text", () => {
  const rows = plain(loadPanel("recallPanel").recallRows(payload));
  assert.equal(rows.length, 2);
  assert.deepEqual(strings(rows[0]), ["First", "Excerpt", "2026-01-02", "m1"]);
  assert.deepEqual(strings(rows[1]), ["(no subject)", "", "2026-01-03", "m2"]);
});

test("search encodes the query and displays the reply verbatim", async () => {
  const dom = fakeDOM("cats & dogs?");
  const paths = [];
  const call = { get: async path => { paths.push(path); return { ok: true, data: payload }; } };
  const panel = loadPanel("recallPanel", { document: dom.document }).recallPanel(dom.$, call);
  await panel.search("cats & dogs?");
  assert.deepEqual(paths, ["/api/lane/recall?q=cats%20%26%20dogs%3F"]);
  assert.ok([...dom.roots.values()].flatMap(visibleText).includes(payload.reply));
});

test("blank search sends no request and tells the user", async () => {
  const dom = fakeDOM("  ");
  const paths = [];
  const panel = loadPanel("recallPanel", { document: dom.document }).recallPanel(dom.$, {
    get: async path => { paths.push(path); return { ok: true, data: payload }; },
  });
  await panel.search("  ");
  assert.deepEqual(paths, []);
  assert.ok([...dom.roots.values()].flatMap(visibleText).some(text => text.trim().length > 0));
});

test("a refusal replaces old recall rows and shows its text", async () => {
  const dom = fakeDOM("query");
  let reply = { ok: true, data: payload };
  const panel = loadPanel("recallPanel", { document: dom.document }).recallPanel(dom.$, { get: async () => reply });
  await panel.search("query");
  assert.ok([...dom.roots.values()].flatMap(visibleText).includes("First"));
  reply = { ok: false, text: "X" };
  await panel.search("query");
  const text = [...dom.roots.values()].flatMap(visibleText);
  assert.ok(text.includes("X"));
  assert.ok(!text.includes("First"));
});

test("record text is rendered as text, never HTML", async () => {
  const dom = fakeDOM("query");
  const hostile = "<img src=x onerror=1>";
  const data = { reply: "reply", results: [{ memoryId: "m", eventTime: "today", score: 1, subject: hostile }] };
  const panel = loadPanel("recallPanel", { document: dom.document }).recallPanel(dom.$, { get: async () => ({ ok: true, data }) });
  await panel.search("query");
  assert.ok(dom.created.some(node => node.textContent === hostile));
  assert.deepEqual(dom.htmlWrites, []);
});
