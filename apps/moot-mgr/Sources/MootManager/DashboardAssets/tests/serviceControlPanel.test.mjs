import test from "node:test";
import assert from "node:assert/strict";
import { fakeDOM, loadPanel, plain, visibleText } from "./panelTestSupport.mjs";

const path = "/api/lane/service";
const ok = data => ({ ok: true, data });

function setup(state = { loaded: true, running: false }) {
  const dom = fakeDOM();
  const calls = [];
  const resultsAtRead = [];
  const responses = new Map([
    [path, ok(state)],
    [path + "/start", ok({ action: "start" })],
    [path + "/stop", ok({ action: "stop" })],
  ]);
  let connectionRefreshes = 0;
  const decorated = new WeakSet();
  function decorate(node) {
    if (decorated.has(node)) return node;
    decorated.add(node);
    const listeners = {};
    let text = node.textContent;
    Object.defineProperty(node, "textContent", {
      get() { return text; },
      set(value) { text = String(value); node.children = []; },
    });
    node.open = true;
    node.addEventListener = (type, handler) => { (listeners[type] ??= []).push(handler); };
    node.dispatch = async type => {
      await Promise.all((listeners[type] ?? []).map(handler => handler({ target: node, preventDefault() {} })));
    };
    return node;
  }
  const $ = selector => decorate(dom.$(selector));
  const document = { createElement: tag => decorate(dom.document.createElement(tag)) };
  const call = {
    async get(url) {
      calls.push(["GET", url]);
      resultsAtRead.push(visibleText($("#serviceControlResult")).join(" ").trim());
      return responses.get(url);
    },
    async post(url, body) { calls.push(["POST", url, plain(body)]); return responses.get(url); },
  };
  const connection = { refresh() { connectionRefreshes++; } };
  const panel = loadPanel("serviceControlPanel", { document }).serviceControlPanel($, call, code => code, connection);
  function button(label) {
    const nodes = [...dom.roots.values()].flatMap(function walk(node) { return [node, ...node.children.flatMap(walk)]; });
    const matches = nodes.filter(node => node.tagName === "BUTTON" && visibleText(node).join("").toLowerCase() === label.toLowerCase());
    assert.equal(matches.length, 1, `expected one ${label} button`);
    return matches[0];
  }
  return { $, panel, calls, responses, resultsAtRead, button, htmlWrites: dom.htmlWrites,
    text: selector => visibleText($(selector)).join(" "),
    connectionRefreshes: () => connectionRefreshes };
}

test("Refresh reads and displays loaded, running and PID state", async () => {
  const h = setup({ loaded: true, running: true, pid: 4321 });
  await h.$("#serviceControlRefresh").dispatch("click");
  assert.deepEqual(h.calls, [["GET", "/api/lane/service"]]);
  assert.match(h.text("#serviceControlStatus"), /Loaded: yes\./);
  assert.match(h.text("#serviceControlStatus"), /Running: yes\./);
  assert.match(h.text("#serviceControlStatus"), /PID: 4321\./);
});

test("Refresh displays unloaded, stopped and absent PID", async () => {
  const h = setup({ loaded: false, running: false });
  await h.panel.refresh();
  assert.match(h.text("#serviceControlStatus"), /Loaded: no\./);
  assert.match(h.text("#serviceControlStatus"), /Running: no\./);
  assert.match(h.text("#serviceControlStatus"), /No PID\./);
});

test("A failed read displays its reply text, including a 404", async () => {
  const h = setup();
  h.responses.set(path, { ok: false, status: 404, text: "Not available on this port." });
  await h.panel.refresh();
  assert.equal(h.text("#serviceControlStatus").trim(), "Not available on this port.");
});

test("A running read refreshes the connection once", async () => {
  const h = setup({ loaded: true, running: true, pid: 4321 });
  await h.panel.refresh();
  assert.equal(h.connectionRefreshes(), 1);
});

test("A stopped read does not refresh the connection", async () => {
  const h = setup({ loaded: true, running: false });
  await h.panel.refresh();
  assert.equal(h.connectionRefreshes(), 0);
});

test("Start immediately posts an empty body and displays its result before one refresh", async () => {
  const h = setup();
  let release;
  h.responses.set(path + "/start", new Promise(resolve => { release = resolve; }));
  const pending = h.button("Start").dispatch("click");
  assert.deepEqual(h.calls, [["POST", "/api/lane/service/start", {}]]);
  release(ok({ action: "start" }));
  await pending;
  assert.equal(h.text("#serviceControlResult").trim(), "Start sent.");
  assert.deepEqual(h.resultsAtRead, ["Start sent."]);
  assert.deepEqual(h.calls, [["POST", "/api/lane/service/start", {}], ["GET", "/api/lane/service"]]);
});

test("Stop asks for confirmation without posting", async () => {
  const h = setup();
  await h.button("Stop").dispatch("click");
  h.button("Confirm");
  h.button("Cancel");
  assert.deepEqual(h.calls, []);
});

test("Confirm posts an empty stop body and displays its result before one refresh", async () => {
  const h = setup();
  await h.button("Stop").dispatch("click");
  await h.button("Confirm").dispatch("click");
  assert.equal(h.text("#serviceControlResult").trim(), "Stop sent.");
  assert.deepEqual(h.resultsAtRead, ["Stop sent."]);
  assert.deepEqual(h.calls, [["POST", "/api/lane/service/stop", {}], ["GET", "/api/lane/service"]]);
});

test("Cancel sends no stop request", async () => {
  const h = setup();
  await h.button("Stop").dispatch("click");
  await h.button("Cancel").dispatch("click");
  assert.deepEqual(h.calls, []);
  h.button("Stop");
});

test("A click while a post is in flight sends no second post", async () => {
  const h = setup();
  let release;
  h.responses.set(path + "/start", new Promise(resolve => { release = resolve; }));
  const pending = h.button("Start").dispatch("click");
  await h.button("Start").dispatch("click");
  assert.deepEqual(h.calls, [["POST", "/api/lane/service/start", {}]]);
  release(ok({ action: "start" }));
  await pending;
});

test("A failed post displays its reply text and refreshes once", async () => {
  const h = setup();
  h.responses.set(path + "/start", { ok: false, text: "Service could not start." });
  await h.button("Start").dispatch("click");
  assert.equal(h.text("#serviceControlResult").trim(), "Service could not start.");
  assert.deepEqual(h.resultsAtRead, ["Service could not start."]);
  assert.deepEqual(h.calls, [["POST", "/api/lane/service/start", {}], ["GET", "/api/lane/service"]]);
});

test("Closing the panel drops a pending stop confirmation", async () => {
  const h = setup();
  await h.button("Stop").dispatch("click");
  h.$("#serviceControl").open = false;
  await h.$("#serviceControl").dispatch("toggle");
  h.button("Stop");
  assert.deepEqual(h.calls, []);
  assert.equal(h.text("#serviceControlActions").includes("Confirm"), false);
});

test("Reply markup reaches the page as literal text", async () => {
  const h = setup();
  h.responses.set(path, { ok: false, text: "<b>unavailable</b>" });
  await h.panel.refresh();
  assert.equal(h.text("#serviceControlStatus").trim(), "<b>unavailable</b>");
  assert.deepEqual(h.htmlWrites, []);
});
