import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import vm from "node:vm";

const modules = process.env.MOOT_PAGE_MODULES ?? fileURLToPath(new URL("../modules", import.meta.url));
const source = readFileSync(resolve(modules, "hostedEstatesPanel.js"), "utf8");

class Element {
  constructor(tagName) {
    this.tagName = tagName;
    this.children = [];
    this.textContent = "";
    this.hidden = false;
    this.disabled = false;
  }
  appendChild(child) { this.children.push(child); }
  append(...children) { this.children.push(...children); }
  replaceChildren(...children) { this.children = children; }
}

function setup(get) {
  const elements = {
    "#hostedEstatesList tbody": new Element("tbody"),
    "#hostedEstatesList": new Element("table"),
    "#hostedResult": new Element("p"),
    "#hostedRefresh": new Element("button"),
  };
  const context = vm.createContext({ document: { createElement: (tag) => new Element(tag) } });
  vm.runInContext(source, context);
  return { panel: context.hostedEstatesPanel((selector) => elements[selector], { get }), elements };
}

const estates = [
  { estateName: "Oak", isDefault: true, mountState: "mounted", dutyState: "running", backend: "sqlite" },
  { estateName: "Pine", isDefault: false, mountState: "unmounted", dutyState: "stopped", backend: "memory" },
];

test("successful refresh renders estates and the default badge", async () => {
  const paths = [];
  const { panel, elements } = setup(async (path) => {
    paths.push(path);
    return { ok: true, data: { estates } };
  });
  await panel.refresh();
  const rows = elements["#hostedEstatesList tbody"].children;
  assert.deepEqual(paths, ["/api/lane/hosted-estates"]);
  assert.equal(rows.length, 2);
  assert.deepEqual(rows.map((row) => row.children.map((cell) => cell.textContent)), [
    ["Oak", "mounted", "running", "sqlite"],
    ["Pine", "unmounted", "stopped", "memory"],
  ]);
  assert.equal(rows[0].children[0].children[1].textContent, "Default");
  assert.equal(rows[1].children[0].children.length, 0);
  assert.equal(elements["#hostedEstatesList"].hidden, false);
  assert.equal(elements["#hostedResult"].textContent, "2 estates.");
});

test("failed refresh clears earlier rows and shows the failure", async () => {
  const responses = [{ ok: true, data: { estates } }, { ok: false, text: "X" }];
  const { panel, elements } = setup(async () => responses.shift());
  await panel.refresh();
  assert.equal(elements["#hostedEstatesList tbody"].children.length, 2);
  await panel.refresh();
  assert.equal(elements["#hostedEstatesList tbody"].children.length, 0);
  assert.equal(elements["#hostedEstatesList"].hidden, true);
  assert.equal(elements["#hostedResult"].textContent, "X");
});

test("refresh disables the button until the call resolves", async () => {
  let finish;
  const { panel, elements } = setup(() => new Promise((resolve) => { finish = resolve; }));
  const pending = panel.refresh();
  assert.equal(elements["#hostedRefresh"].disabled, true);
  finish({ ok: true, data: { estates: [] } });
  await pending;
  assert.equal(elements["#hostedRefresh"].disabled, false);
});

test("refresh re-enables the button when the call throws", async () => {
  let fail;
  const { panel, elements } = setup(() => new Promise((resolve, reject) => { fail = reject; }));
  const pending = panel.refresh();
  assert.equal(elements["#hostedRefresh"].disabled, true);
  fail(new Error("offline"));
  await assert.rejects(pending, /offline/);
  assert.equal(elements["#hostedRefresh"].disabled, false);
});

test("empty successful refresh shows the empty message", async () => {
  const { panel, elements } = setup(async () => ({ ok: true, data: { estates: [] } }));
  await panel.refresh();
  assert.equal(elements["#hostedEstatesList tbody"].children.length, 0);
  assert.equal(elements["#hostedEstatesList"].hidden, true);
  assert.equal(elements["#hostedResult"].textContent, "The daemon serves no estates.");
});
