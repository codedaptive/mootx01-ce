import test from "node:test";
import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import vm from "node:vm";

const modules = process.env.MOOT_PAGE_MODULES ?? fileURLToPath(new URL("../modules", import.meta.url));

function setup(initial, postReply = { ok: true, data: { action: "Estate action completed" } }) {
  const writes = [];
  class Element {
    constructor(tag) {
      this.tagName = tag.toUpperCase();
      this.children = [];
      this.listeners = {};
      this.value = "";
      this.open = true;
      this._text = "";
    }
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
  const elements = Object.fromEntries(["estateSetup", "estateSetupRefresh", "estateSetupState", "estateSetupActions", "estateSetupResult"]
    .map(id => [`#${id}`, new Element(id === "estateSetup" ? "details" : "div")]));
  const gets = [];
  const posts = [];
  const scheduled = [];
  const cleared = [];
  const replies = [];
  let current = initial;
  const call = {
    async get(path) { gets.push(path); return replies.length ? await replies.shift() : { ok: true, data: current }; },
    async post(path, body) { posts.push([path, JSON.parse(JSON.stringify(body))]); return postReply; },
  };
  const timers = {
    setTimeout(fn, delay) { const entry = { fn, delay }; scheduled.push(entry); return entry; },
    clearTimeout(entry) { cleared.push(entry); },
  };
  const context = vm.createContext({ document: { createElement: tag => new Element(tag) } });
  const view = resolve(modules, "estateSetupView.js");
  if (existsSync(view)) vm.runInContext(readFileSync(view, "utf8"), context, { filename: view });
  const module = resolve(modules, "estateSetupPanel.js");
  vm.runInContext(readFileSync(module, "utf8"), context, { filename: module });
  const panel = context.estateSetupPanel(selector => elements[selector], call, code => `Reason: ${code}`, timers);
  function descendants(node) { return [node, ...node.children.flatMap(descendants)]; }
  function action(label) {
    const matches = descendants(elements["#estateSetupActions"]).filter(node => node.tagName === "BUTTON" && node.textContent.includes(label));
    assert.equal(matches.length, 1, `expected one ${label} button`);
    return matches[0];
  }
  return {
    panel, elements, gets, posts, scheduled, cleared, replies, writes, action, descendants,
    setState(data) { current = data; },
    async fire(entry) {
      if (!cleared.includes(entry)) await entry.fn();
      await new Promise(resolve => setImmediate(resolve));
    },
  };
}

const migrating = { state: "migrating", progress: { completedUnits: 3, totalUnits: 10, operationId: "op-7" } };
const choices = [
  { id: "recover-1", title: "Restore backup", consequence: "Current data will be lost", isDestructive: true },
  { id: "recover-2", title: "Try repair", consequence: "Existing data is retained", isDestructive: false },
];

function text(h) { return h.elements["#estateSetupState"].textContent + " " + h.elements["#estateSetupActions"].textContent; }
function input(h) {
  const fields = h.descendants(h.elements["#estateSetupActions"]).filter(node => node.tagName === "INPUT");
  assert.equal(fields.length, 1);
  return fields[0];
}

async function expectPostAndRefresh(h, button, path, body) {
  const before = h.gets.length;
  await button.dispatch("click");
  assert.deepEqual(h.posts, [[path, body]]);
  assert.equal(h.gets.length, before + 1);
  assert.equal(h.elements["#estateSetupResult"].textContent, "Estate action completed");
}

test("refresh requests estate and displays a port refusal", async () => {
  const h = setup({ state: "checking" });
  h.replies.push({ ok: false, text: "Not available on this port." });
  await h.panel.refresh();
  assert.deepEqual(h.gets, ["/api/lane/estate"]);
  assert.equal(h.elements["#estateSetupState"].textContent, "Not available on this port.");
});

test("refresh button requests the current estate", async () => {
  const h = setup({ state: "checking" });
  await h.elements["#estateSetupRefresh"].dispatch("click");
  assert.deepEqual(h.gets, ["/api/lane/estate"]);
});

test("creation requires a name and posts it once", async () => {
  const h = setup({ state: "needsCreation" });
  await h.panel.refresh();
  await h.action("Create").dispatch("click");
  assert.deepEqual(h.posts, []);
  assert.equal(h.gets.length, 1);
  input(h).value = "Oak";
  await expectPostAndRefresh(h, h.action("Create"), "/api/lane/estate/create", { name: "Oak" });
});

test("chooseExisting opens the chosen estate and never offers the placeholder", async () => {
  const h = setup({ state: "chooseExisting", estates: [
    { id: "00000000-0000-0000-0000-000000000000", name: "Placeholder" },
    { id: "estate-1", name: "Oak" }, { id: "estate-2", name: "Pine" },
  ] });
  await h.panel.refresh();
  const buttons = h.descendants(h.elements["#estateSetupActions"]).filter(node => node.tagName === "BUTTON" && /open/i.test(node.textContent));
  assert.equal(buttons.length, 2);
  assert.match(text(h), /Oak/);
  assert.match(text(h), /Pine/);
  const pine = buttons.find(button => button.textContent.includes("Pine")) ?? buttons[1];
  await expectPostAndRefresh(h, pine, "/api/lane/estate/open", { estateID: "estate-2" });
});

test("ready shows the estate receipt name, id and schema version", async () => {
  const h = setup({ state: "ready", receipt: { estate: { name: "Oak", id: "estate-1", schemaVersion: 42 } } });
  await h.panel.refresh();
  assert.match(text(h), /Oak/);
  assert.match(text(h), /estate-1/);
  assert.match(text(h), /42/);
});

test("migration plan is displayed and migrate posts its plan id", async () => {
  const h = setup({ state: "migrationRequired", plan: { id: "plan-7", sourceVersion: 2, targetVersion: 4, expectedEffect: "Updates records" } });
  await h.panel.refresh();
  assert.match(text(h), /schema version 2 to 4\./);
  assert.match(text(h), /Updates records/);
  await expectPostAndRefresh(h, h.action("Migrate"), "/api/lane/estate/migrate", { planID: "plan-7" });
});

test("migration displays progress, schedules a two-second refresh and cancels by operation id", async () => {
  const h = setup(migrating);
  await h.panel.refresh();
  assert.match(text(h), /3 of 10 units/);
  assert.equal(h.scheduled.length, 1);
  assert.equal(h.scheduled[0].delay, 2000);
  await expectPostAndRefresh(h, h.action("Cancel"), "/api/lane/estate/cancel", { operationID: "op-7" });
});

test("corrupt and missing-key states offer each titled recovery choice", async () => {
  for (const state of ["corrupt", "missingKey"]) {
    const h = setup({ state, diagnosis: "Damaged manifest", choices });
    await h.panel.refresh();
    if (state === "corrupt") assert.match(text(h), /Damaged manifest/);
    assert.match(text(h), /Restore backup/);
    assert.match(text(h), /Try repair/);
    const buttons = h.descendants(h.elements["#estateSetupActions"]).filter(node => node.tagName === "BUTTON" && /recover/i.test(node.textContent));
    assert.equal(buttons.length, 2);
  }
});

test("destructive recovery requires confirmation; back returns without posting", async () => {
  const h = setup({ state: "corrupt", diagnosis: "Damaged", choices });
  await h.panel.refresh();
  await h.action("Restore backup").dispatch("click");
  assert.deepEqual(h.posts, []);
  assert.match(text(h), /Restore backup/);
  assert.match(text(h), /Current data will be lost/);
  assert.match(text(h), /This cannot be undone\./);
  await h.action("Back").dispatch("click");
  assert.deepEqual(h.posts, []);
  assert.match(text(h), /Try repair/);
  await h.action("Restore backup").dispatch("click");
  await expectPostAndRefresh(h, h.action("Confirm"), "/api/lane/estate/recover", { choiceID: "recover-1" });
});

test("non-destructive recovery names its consequence without a destructive warning", async () => {
  const h = setup({ state: "missingKey", choices });
  await h.panel.refresh();
  await h.action("Try repair").dispatch("click");
  assert.deepEqual(h.posts, []);
  assert.match(text(h), /Try repair/);
  assert.match(text(h), /Existing data is retained/);
  assert.doesNotMatch(text(h), /This cannot be undone\./);
});

test("incompatible and blocked states display the translated reason", async () => {
  for (const state of ["incompatible", "blocked"]) {
    const h = setup({ state, reason: "policy_denied" });
    await h.panel.refresh();
    assert.match(text(h), /Reason: policy_denied/);
  }
});

test("cancelled states distinguish resumable from non-resumable", async () => {
  const yes = setup({ state: "cancelled", resumable: true });
  const no = setup({ state: "cancelled", resumable: false });
  await yes.panel.refresh();
  await no.panel.refresh();
  assert.match(text(yes), /resum/i);
  assert.doesNotMatch(text(yes), /cannot|can't|not resum|unable/i);
  assert.match(text(no), /resum/i);
  assert.match(text(no), /cannot|can't|not resum|unable/i);
});

test("checking displays a checking state", async () => {
  const h = setup({ state: "checking" });
  await h.panel.refresh();
  assert.match(text(h), /check/i);
});

test("a refused POST displays its text and refreshes exactly once", async () => {
  const h = setup({ state: "needsCreation" }, { ok: false, text: "Creation refused" });
  await h.panel.refresh();
  input(h).value = "Oak";
  await h.action("Create").dispatch("click");
  assert.deepEqual(h.posts, [["/api/lane/estate/create", { name: "Oak" }]]);
  assert.equal(h.elements["#estateSetupResult"].textContent, "Creation refused");
  assert.equal(h.gets.length, 2);
});

test("polling stops after a non-migrating refresh even if a pending callback fires", async () => {
  const h = setup(migrating);
  await h.panel.refresh();
  const pending = h.scheduled[0];
  h.setState({ state: "checking" });
  await h.panel.refresh();
  await h.fire(pending);
  assert.equal(h.gets.length, 2);
  assert.equal(h.scheduled.length, 1);
});

test("closing the panel stops polling even if the pending callback fires", async () => {
  const h = setup(migrating);
  await h.panel.refresh();
  const pending = h.scheduled[0];
  h.elements["#estateSetup"].open = false;
  await h.elements["#estateSetup"].dispatch("toggle");
  await h.fire(pending);
  assert.equal(h.gets.length, 1);
  assert.equal(h.scheduled.length, 1);
});

test("polling notices a closed panel without a toggle event", async () => {
  const h = setup(migrating);
  await h.panel.refresh();
  h.elements["#estateSetup"].open = false;
  await h.fire(h.scheduled[0]);
  assert.equal(h.gets.length, 1);
  assert.equal(h.scheduled.length, 1);
});

test("poll callback refreshes migrating state without overlapping an in-flight GET", async () => {
  const h = setup(migrating);
  await h.panel.refresh();
  let finish;
  h.replies.push(new Promise(resolve => { finish = resolve; }));
  const inFlight = h.panel.refresh();
  const poll = h.fire(h.scheduled[0]);
  await new Promise(resolve => setImmediate(resolve));
  assert.equal(h.gets.length, 2);
  finish({ ok: true, data: migrating });
  await inFlight;
  await poll;
});

test("an active poll performs one refresh and schedules the next", async () => {
  const h = setup(migrating);
  await h.panel.refresh();
  await h.fire(h.scheduled[0]);
  assert.deepEqual(h.gets, ["/api/lane/estate", "/api/lane/estate"]);
  assert.equal(h.scheduled.length, 2);
  assert.equal(h.scheduled[1].delay, 2000);
});

test("daemon-provided text is rendered without innerHTML", async () => {
  const h = setup({ state: "corrupt", diagnosis: "<img src=x>", choices });
  await h.panel.refresh();
  assert.match(text(h), /<img src=x>/);
  await h.action("Restore backup").dispatch("click");
  assert.deepEqual(h.writes, []);
});
