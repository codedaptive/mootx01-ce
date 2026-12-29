import test from "node:test";
import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import vm from "node:vm";

const modules = process.env.MOOT_PAGE_MODULES ?? fileURLToPath(new URL("../modules", import.meta.url));
const sessionPath = "/api/lane/review/session?kind=weekly";
const receipt = { sessionId: "session-7", completedAt: "2026-11-15T10:30:00Z", summary: "Reviewed seven memories" };
const session = {
  id: "session-7", kind: "weekly", generatedAt: "2026-11-15T09:00:00Z",
  sections: [{ id: "section-1", title: "Recent memories", items: [
    { id: "item-1", subject: "A <b>literal</b> subject", detail: "A record's detail" },
    { id: "item-2", subject: "Second subject", detail: "Second detail" },
  ] }],
  actions: [
    { id: "action-1", expectedEffect: "Archive the old note", isReversible: true, reversalAvailable: true },
    { id: "action-2", expectedEffect: "Update the new note", isReversible: false, reversalAvailable: false },
  ],
  duplicateGroups: [{ id: "group-1", reason: "Same meeting", recordIds: ["record-1", "record-2", "record-3"],
    choices: [{ id: "choice-1", description: "Keep the newest record" }] }],
  completionStatus: { state: "inProgress" },
};

function setup({ modes = [{ kind: "weekly", status: "available" }], sessionReply = { outcome: "session", session }, postReply = { action: "apply", sessionId: "session-7" } } = {}) {
  const writes = [];
  class Element {
    constructor(tag) { this.tagName = tag.toUpperCase(); this.children = []; this.listeners = {}; this.open = true; this._text = ""; }
    set textContent(value) { this._text = String(value); this.children = []; }
    get textContent() { return this._text + this.children.map(child => child.textContent).join(""); }
    set innerHTML(value) { writes.push(value); }
    appendChild(child) { this.children.push(child); return child; }
    append(...children) { this.children.push(...children); }
    replaceChildren(...children) { this._text = ""; this.children = children; }
    addEventListener(type, handler) { (this.listeners[type] ??= []).push(handler); }
    async dispatch(type) {
      const event = { target: this, preventDefault() {} };
      const results = (this.listeners[type] ?? []).map(handler => handler(event));
      if (typeof this[`on${type}`] === "function") results.push(this[`on${type}`](event));
      await Promise.all(results);
      await new Promise(resolve => setImmediate(resolve));
    }
  }
  const elements = Object.fromEntries(["reviewCenter", "reviewCenterRefresh", "reviewCenterModes", "reviewCenterSession", "reviewCenterResult"]
    .map(id => [`#${id}`, new Element(id === "reviewCenter" ? "details" : "div")]));
  const gets = [], posts = [], getReplies = [], postReplies = [];
  const call = {
    async get(path) { gets.push(path); return getReplies.length ? getReplies.shift() : { ok: true, data: path === "/api/lane/review" ? { modes } : sessionReply }; },
    async post(path, body) { posts.push([path, JSON.parse(JSON.stringify(body))]); return postReplies.length ? postReplies.shift() : { ok: true, data: postReply }; },
  };
  const context = vm.createContext({ document: { createElement: tag => new Element(tag) } });
  const view = resolve(modules, "reviewCenterView.js");
  if (existsSync(view)) vm.runInContext(readFileSync(view, "utf8"), context, { filename: view });
  const module = resolve(modules, "reviewCenterPanel.js");
  vm.runInContext(readFileSync(module, "utf8"), context, { filename: module });
  context.reviewCenterPanel(selector => elements[selector], call, () => "Translated reason");
  function descendants(node) { return [node, ...node.children.flatMap(descendants)]; }
  function buttons(root, label) {
    return descendants(elements[root]).filter(node => node.tagName === "BUTTON" && node.textContent.toLowerCase().includes(label.toLowerCase()));
  }
  function button(root, label) {
    const matches = buttons(root, label);
    assert.equal(matches.length, 1, `expected one ${label} button in ${root}`);
    return matches[0];
  }
  return { elements, gets, posts, getReplies, postReplies, writes, buttons, button, descendants };
}

async function openSession(h) {
  await h.elements["#reviewCenterRefresh"].dispatch("click");
  await h.button("#reviewCenterModes", "Open").dispatch("click");
  assert.deepEqual(h.gets, ["/api/lane/review", sessionPath]);
}

function sessionText(h) { return h.elements["#reviewCenterSession"].textContent; }
function result(h) { return h.elements["#reviewCenterResult"].textContent; }
function assertReread(h, path, body) {
  assert.deepEqual(h.posts, [[path, body]]);
  assert.deepEqual(h.gets, ["/api/lane/review", sessionPath, sessionPath]);
}

test("refresh renders modes, translated blocked reason, completion receipt, and opens each kind", async () => {
  const h = setup({ modes: [
    { kind: "morning", status: "blocked", reason: "private_raw_reason" },
    { kind: "endOfDay", status: "completed", receipt },
    { kind: "weekly", status: "due" },
  ] });
  await h.elements["#reviewCenterRefresh"].dispatch("click");
  assert.deepEqual(h.gets, ["/api/lane/review"]);
  const text = h.elements["#reviewCenterModes"].textContent;
  for (const pattern of [/Morning/i, /End of day/i, /Weekly/i, /blocked/i, /completed/i, /due/i, /Translated reason/, /Reviewed seven memories/, /2026-11-15T10:30:00Z/]) assert.match(text, pattern);
  assert.doesNotMatch(text, /private_raw_reason/);
  const rows = h.descendants(h.elements["#reviewCenterModes"]);
  for (const [label, status] of [[/Morning/i, /blocked/i], [/End of day/i, /completed/i], [/Weekly/i, /due/i]]) {
    assert.ok(rows.some(row => label.test(row.textContent) && status.test(row.textContent)
      && [/Morning/i, /End of day/i, /Weekly/i].filter(other => other.test(row.textContent)).length === 1));
  }
  const opens = h.buttons("#reviewCenterModes", "Open");
  assert.equal(opens.length, 3);
  for (const open of opens) await open.dispatch("click");
  assert.deepEqual(h.gets, ["/api/lane/review", "/api/lane/review/session?kind=morning", "/api/lane/review/session?kind=endOfDay", sessionPath]);
});

test("available and in-progress mode statuses are displayed", async () => {
  const h = setup({ modes: [{ kind: "morning", status: "available" }, { kind: "weekly", status: "inProgress" }] });
  await h.elements["#reviewCenterRefresh"].dispatch("click");
  assert.match(h.elements["#reviewCenterModes"].textContent, /available/i);
  assert.match(h.elements["#reviewCenterModes"].textContent, /in.?progress/i);
});

test("session renders sections, records, actions, duplicate choices and skipped count", async () => {
  const h = setup({ sessionReply: { outcome: "session", session, skippedCount: 3 } });
  await openSession(h);
  const text = sessionText(h);
  for (const pattern of [/Recent memories/, /A <b>literal<\/b> subject/, /A record's detail/, /Second subject/, /Second detail/, /Archive the old note/, /Update the new note/, /Same meeting/, /3/, /Keep the newest record/, /not shown/i, /mootx01 app/i]) assert.match(text, pattern);
  assert.ok(h.descendants(h.elements["#reviewCenterSession"]).some(node => node.tagName === "P"
    && node.textContent === "3 items are not shown here: review them in the mootx01 app."));
});

test("session with zero skippedCount shows no skipped-items notice", async () => {
  const cleanSession = {
    id: "session", kind: "weekly", generatedAt: "yesterday", sections: [], actions: [],
    duplicateGroups: [{ id: "group", reason: "Same meeting", recordIds: ["first", "second"], choices: [] }],
    completionStatus: { state: "inProgress" },
  };
  const h = setup({ sessionReply: { outcome: "session", session: cleanSession, skippedCount: 0 } });
  await openSession(h);
  assert.match(sessionText(h), /2 records/);
  assert.doesNotMatch(sessionText(h), /not shown|mootx01 app/i);
});

test("session without skippedCount shows duplicate record count but no skipped-items notice", async () => {
  const h = setup();
  await openSession(h);
  assert.match(sessionText(h), /\b3\b/);
  assert.doesNotMatch(sessionText(h), /not shown|mootx01 app/i);
});

test("blocked session renders its translated reason", async () => {
  const h = setup({ sessionReply: { outcome: "blocked", reason: "private_raw_reason" } });
  await openSession(h);
  assert.match(sessionText(h), /Translated reason/);
  assert.doesNotMatch(sessionText(h), /private_raw_reason/);
});

test("apply posts immediately and an envelope-only reply reports it sent before one reread", async () => {
  const h = setup();
  await openSession(h);
  const apply = h.buttons("#reviewCenterSession", "Apply");
  assert.equal(apply.length, 2);
  await apply[0].dispatch("click");
  assertReread(h, "/api/lane/review/apply", { actionID: "action-1", sessionID: "session-7" });
  assert.match(result(h), /apply|appl(?:ied|ication)/i);
  assert.match(result(h), /sent/i);
});

test("reverse is offered only when available and requires confirmation or cancel", async () => {
  const h = setup({ postReply: { action: "reverse", sessionId: "session-7", actionId: "action-1" } });
  await openSession(h);
  assert.equal(h.buttons("#reviewCenterSession", "Reverse").length, 1);
  await h.button("#reviewCenterSession", "Reverse").dispatch("click");
  assert.deepEqual(h.posts, []);
  assert.match(sessionText(h), /Archive the old note/);
  await h.button("#reviewCenterSession", "Cancel").dispatch("click");
  assert.deepEqual(h.posts, []);
  await h.button("#reviewCenterSession", "Reverse").dispatch("click");
  await h.button("#reviewCenterSession", "Confirm").dispatch("click");
  assertReread(h, "/api/lane/review/reverse", { actionID: "action-1", sessionID: "session-7" });
  assert.match(result(h), /revers/i);
  assert.match(result(h), /sent/i);
});

test("duplicate choice requires confirmation or cancel before resolving", async () => {
  const h = setup({ postReply: { action: "resolveDuplicate", sessionId: "session-7", groupId: "group-1", choiceId: "choice-1" } });
  await openSession(h);
  await h.button("#reviewCenterSession", "Keep the newest record").dispatch("click");
  assert.deepEqual(h.posts, []);
  assert.match(sessionText(h), /Keep the newest record/);
  await h.button("#reviewCenterSession", "Cancel").dispatch("click");
  assert.deepEqual(h.posts, []);
  await h.button("#reviewCenterSession", "Keep the newest record").dispatch("click");
  await h.button("#reviewCenterSession", "Confirm").dispatch("click");
  assertReread(h, "/api/lane/review/resolve-duplicate", { groupID: "group-1", choiceID: "choice-1", sessionID: "session-7" });
  assert.match(result(h), /resolv/i);
  assert.match(result(h), /sent/i);
});

test("complete sends session ID and shows the returned receipt", async () => {
  const h = setup({ postReply: { action: "complete", sessionId: "session-7", outcome: "completed", receipt } });
  await openSession(h);
  await h.button("#reviewCenterSession", "Complete").dispatch("click");
  assertReread(h, "/api/lane/review/complete", { sessionID: "session-7" });
  assert.match(result(h), /Reviewed seven memories/);
  assert.match(result(h), /2026-11-15T10:30:00Z/);
});

test("partial write result translates reason and displays kept and skipped counts", async () => {
  const h = setup({ postReply: { action: "apply", sessionId: "session-7", actionId: "action-1", outcome: "partiallyApplied", reason: "private_raw_reason", keptMemoryIds: ["memory-1", "memory-2"], skippedCount: 3 } });
  await openSession(h);
  await h.buttons("#reviewCenterSession", "Apply")[0].dispatch("click");
  assertReread(h, "/api/lane/review/apply", { actionID: "action-1", sessionID: "session-7" });
  assert.match(result(h), /Translated reason/);
  assert.doesNotMatch(result(h), /private_raw_reason/);
  assert.match(result(h), /(?:2\D{0,30}kept|kept\D{0,30}2)/i);
  assert.match(result(h), /(?:3\D{0,30}skipped|skipped\D{0,30}3)/i);
});

test("failed refresh and session reads display laneCall refusal text", async () => {
  const unavailable = setup();
  unavailable.getReplies.push({ ok: false, text: "Not available on this port." });
  await unavailable.elements["#reviewCenterRefresh"].dispatch("click");
  assert.deepEqual(unavailable.gets, ["/api/lane/review"]);
  assert.match(unavailable.elements["#reviewCenterModes"].textContent, /Not available on this port\./);
  const h = setup();
  await h.elements["#reviewCenterRefresh"].dispatch("click");
  h.getReplies.push({ ok: false, text: "Session refused" });
  await h.button("#reviewCenterModes", "Open").dispatch("click");
  assert.match(sessionText(h), /Session refused/);
});

test("failed write displays its text and still rereads the same session once", async () => {
  const h = setup();
  await openSession(h);
  h.postReplies.push({ ok: false, text: "Write refused" });
  await h.buttons("#reviewCenterSession", "Apply")[0].dispatch("click");
  assertReread(h, "/api/lane/review/apply", { actionID: "action-1", sessionID: "session-7" });
  assert.equal(result(h), "Write refused");
});

test("record text remains literal and no element is assigned innerHTML", async () => {
  const h = setup();
  await openSession(h);
  assert.match(sessionText(h), /A <b>literal<\/b> subject/);
  await h.button("#reviewCenterSession", "Reverse").dispatch("click");
  await h.button("#reviewCenterSession", "Cancel").dispatch("click");
  assert.deepEqual(h.writes, []);
});
