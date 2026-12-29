import { existsSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import assert from "node:assert/strict";
import { createContext, runInContext } from "node:vm";

export function loadPanel(name, globals = {}) {
  const context = createContext(globals);
  const source = readFileSync(new URL(`../modules/${name}.js`, import.meta.url), "utf8");
  runInContext(source, context, { filename: `${name}.js` });
  return context;
}

export function plain(value) {
  return JSON.parse(JSON.stringify(value));
}

export function fakeDOM(value = "") {
  const roots = new Map();
  const created = [];
  const htmlWrites = [];
  function element(tag = "div") {
    const node = {
      tagName: tag.toUpperCase(), children: [], textContent: "", value,
      checked: false, disabled: false, hidden: false,
      appendChild(child) { this.children.push(child); return child; },
      replaceChildren(...children) { this.children = children; },
      addEventListener() {},
      set innerHTML(text) { htmlWrites.push(text); },
    };
    created.push(node);
    return node;
  }
  function $(selector) {
    if (!roots.has(selector)) roots.set(selector, element());
    return roots.get(selector);
  }
  return { $, document: { createElement: element }, roots, created, htmlWrites };
}

export function visibleText(node) {
  return [node.textContent, ...node.children.flatMap(visibleText)];
}

// A browser-free harness for the G4 panels. Calls and timers are driven by tests.
export function setupG4Panel(name, initial = {}) {
  const htmlWrites = [], calls = [], timersPending = [], cleared = new Set();
  const responses = new Map(Object.entries(initial));
  class Element {
    constructor(tag) {
      this.tagName = tag.toUpperCase(); this.children = []; this.listeners = {};
      this._text = ""; this.value = ""; this.open = true; this.style = {};
      this.disabled = false; this.hidden = false; this.name = "";
    }
    set textContent(value) { this._text = String(value); this.children = []; }
    get textContent() { return this._text + this.children.map(child => child.textContent).join(""); }
    set innerHTML(value) { htmlWrites.push(value); }
    appendChild(child) { this.children.push(child); return child; }
    append(...children) { this.children.push(...children); }
    replaceChildren(...children) { this._text = ""; this.children = children; }
    addEventListener(type, handler) { (this.listeners[type] ??= []).push(handler); }
    setAttribute(name, value) { this[name] = String(value); }
    async dispatch(type) {
      const event = { target: this, preventDefault() {} };
      const pending = (this.listeners[type] ?? []).map(handler => handler(event));
      if (typeof this[`on${type}`] === "function") pending.push(this[`on${type}`](event));
      await Promise.all(pending);
      await new Promise(done => setImmediate(done));
    }
  }
  const roots = new Map();
  function $(selector) {
    if (!roots.has(selector)) roots.set(selector, new Element(selector === `#${name}` ? "details" : "div"));
    return roots.get(selector);
  }
  const call = {
    async get(path) { calls.push(["GET", path]); return response(path); },
    async post(path, body) { calls.push(["POST", path, plain(body)]); return response(path); },
  };
  function response(path) {
    const value = responses.get(path);
    if (Array.isArray(value)) return value.shift() ?? { ok: true, data: {} };
    return value ?? { ok: true, data: {} };
  }
  const timers = {
    setTimeout(fn, delay) { const entry = { fn, delay }; timersPending.push(entry); return entry; },
    clearTimeout(entry) { cleared.add(entry); },
  };
  const context = createContext({ document: { createElement: tag => new Element(tag) } });
  const modules = process.env.MOOT_PAGE_MODULES ?? fileURLToPath(new URL("../modules", import.meta.url));
  const view = resolve(modules, `${name}View.js`);
  if (existsSync(view)) runInContext(readFileSync(view, "utf8"), context, { filename: view });
  const panelFile = resolve(modules, `${name}Panel.js`);
  runInContext(readFileSync(panelFile, "utf8"), context, { filename: panelFile });
  const reasons = [];
  const panel = context[`${name}Panel`]($, call, code => {
    reasons.push(code);
    return "The daemon is blocked and cannot make this change now.";
  }, timers);
  const descendants = node => [node, ...node.children.flatMap(descendants)];
  function nodes() { return [...roots.values()].flatMap(descendants); }
  function button(label) {
    const found = nodes().filter(node => node.tagName === "BUTTON" && node.textContent.toLowerCase().includes(label.toLowerCase()));
    assert.equal(found.length, 1, `expected one ${label} button`);
    return found[0];
  }
  function field(fieldName) {
    const found = nodes().filter(node => ["INPUT", "SELECT", "TEXTAREA"].includes(node.tagName) && node.name === fieldName);
    assert.equal(found.length, 1, `expected one ${fieldName} field`);
    return found[0];
  }
  return {
    $, panel, calls, responses, reasons, htmlWrites, timersPending, cleared, nodes, button, field,
    text: () => [...roots.values()].map(root => root.textContent).join(" "),
    async fire(entry) { await entry.fn(); await new Promise(done => setImmediate(done)); },
  };
}
