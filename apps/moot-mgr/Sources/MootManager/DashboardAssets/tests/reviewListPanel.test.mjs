import test from "node:test";
import assert from "node:assert/strict";
import { fakeDOM, loadPanel, plain, visibleText } from "./panelTestSupport.mjs";

test("refresh renders one checkbox and both decisions for each row, then clears on refusal", async () => {
  const dom = fakeDOM();
  let reply = { ok: true, data: { rows: [{ id: "a", name: "Alpha" }, { id: "b", name: "Beta" }] } };
  const config = {
    listPath: "/list", reviewPath: "/review", rowsOf: data => data.rows,
    idOf: row => row.id, cellsOf: row => [row.name], approve: "accept", reject: "reject",
    ids: new Proxy({}, { get: (_, name) => `#${String(name)}` }),
  };
  const panel = loadPanel("reviewListPanel", { document: dom.document }).reviewListPanel(dom.$, { get: async () => reply }, config);
  await panel.refresh();
  const text = [...dom.roots.values()].flatMap(visibleText);
  assert.ok(text.includes("Alpha"));
  assert.ok(text.includes("Beta"));
  assert.equal(dom.created.filter(node => node.type === "checkbox").length, 2);
  assert.equal(text.filter(value => value === "Approve").length, 2);
  assert.equal(text.filter(value => value === "Reject").length, 2);
  reply = { ok: false, text: "X" };
  await panel.refresh();
  const after = [...dom.roots.values()].flatMap(visibleText);
  assert.ok(after.includes("X"));
  assert.ok(!after.includes("Alpha"));
  assert.ok(!after.includes("Beta"));
});

test("bulk continues in order after a refusal and a throw, retaining each outcome", async () => {
  const { runBulk } = loadPanel("reviewListPanel");
  const calls = [];
  const outcomes = plain(await runBulk(["one", "two", "three"], "accept", async (id, decision) => {
    calls.push([id, decision]);
    if (id === "two") return { ok: false, text: "X" };
    if (id === "three") throw new Error("offline");
    return { ok: true, decision };
  }));
  assert.deepEqual(calls, [["one", "accept"], ["two", "accept"], ["three", "accept"]]);
  assert.deepEqual(outcomes.map(({ id, ok }) => ({ id, ok })), [
    { id: "one", ok: true }, { id: "two", ok: false }, { id: "three", ok: false },
  ]);
  assert.equal(outcomes[0].text, "Approved");
  assert.equal(outcomes[1].text, "X");
  assert.equal(typeof outcomes[2].text, "string");
  assert.notEqual(outcomes[2].text, "");
});

test("bulk waits for each single review before posting the next", async () => {
  const { runBulk } = loadPanel("reviewListPanel");
  const calls = [];
  let finishFirst;
  const first = new Promise(resolve => { finishFirst = resolve; });
  const pending = runBulk(["a", "b"], "reject", async id => {
    calls.push(id);
    if (id === "a") await first;
    return { ok: true, decision: "reject" };
  });
  assert.deepEqual(calls, ["a"]);
  finishFirst();
  const outcomes = plain(await pending);
  assert.deepEqual(calls, ["a", "b"]);
  assert.deepEqual(outcomes.map(row => row.id), ["a", "b"]);
});

test("empty bulk sends nothing", async () => {
  const { runBulk } = loadPanel("reviewListPanel");
  let calls = 0;
  assert.deepEqual(plain(await runBulk([], "accept", async () => { calls++; })), []);
  assert.equal(calls, 0);
});

test("outcome text identifies approvals, rejections and refusals", () => {
  const { outcomeText } = loadPanel("reviewListPanel");
  assert.equal(outcomeText({ ok: true, decision: "accept" }), "Approved");
  assert.equal(outcomeText({ ok: true, decision: "decline" }), "Rejected");
  assert.equal(outcomeText({ ok: true, decision: "reject" }), "Rejected");
  assert.equal(outcomeText({ ok: false, text: "X" }), "X");
});
