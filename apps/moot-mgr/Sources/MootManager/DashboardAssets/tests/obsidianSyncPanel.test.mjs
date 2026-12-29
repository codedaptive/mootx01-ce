// API: obsidianSyncPanel($, call, replyText) -> { refresh() }.
// The panel owns #obsidianSync and #obsidianSyncRefresh; the vault path field is named path.
import test from "node:test";
import assert from "node:assert/strict";
import { setupG4Panel } from "./panelTestSupport.mjs";

const base = "/api/lane/obsidian";
const ok = data => ({ ok: true, data });
function setup() {
  return setupG4Panel("obsidianSync", {
    [base]: ok({ state: "syncing", pendingCount: 4, totalCount: 19, until: "2026-11-17T12:00:00Z", retryable: true, checkpointAt: "2026-11-16T12:00:00Z", recordCount: 37 }),
    [base + "/authorization"]: ok({ state: "valid", displayName: "<b>Vault</b>" }),
    [base + "/select-vault"]: ok({ action: "select-vault", outcome: "selected", displayName: "Notes" }),
    [base + "/enable"]: ok({ action: "enable", outcome: "enabled" }),
    [base + "/disable"]: ok({ action: "disable", outcome: "disabledOnly" }),
    [base + "/retry"]: ok({ action: "retry", outcome: "restarted" }),
  });
}

test("Obsidian refresh reads status and authorization and renders their fields as text", async () => {
  const h = setup();
  await h.panel.refresh();
  assert.deepEqual(h.calls, [["GET", "/api/lane/obsidian"], ["GET", "/api/lane/obsidian/authorization"]]);
  for (const value of ["syncing", "4", "19", "2026-11-17T12:00:00Z", "2026-11-16T12:00:00Z", "37", "valid", "<b>Vault</b>"]) assert.ok(h.text().includes(value), value);
  assert.match(h.text(), /retr(?:y|iable|yable)/i);
  assert.deepEqual(h.htmlWrites, []);
});

test("Obsidian vault selection posts the typed path without rendering a returned path", async () => {
  const h = setup();
  h.responses.set(base + "/select-vault", ok({ action: "select-vault", outcome: "selected", displayName: "Notes", vaultURL: "/secret/typed-path" }));
  await h.panel.refresh();
  h.field("path").value = "/secret/typed-path";
  await h.button("Select vault").dispatch("click");
  assert.deepEqual(h.calls.filter(call => call[0] === "POST"), [["POST", "/api/lane/obsidian/select-vault", { path: "/secret/typed-path" }]]);
  assert.match(h.text(), /Notes/);
  assert.doesNotMatch(h.text(), /\/secret\/typed-path/);
});

test("Obsidian enable posts an empty body", async () => {
  const h = setup();
  await h.panel.refresh();
  await h.button("Enable").dispatch("click");
  assert.deepEqual(h.calls.filter(call => call[0] === "POST"), [["POST", "/api/lane/obsidian/enable", {}]]);
  assert.match(h.text(), /enabled/i);
});

test("Obsidian retry posts an empty body", async () => {
  const h = setup();
  await h.panel.refresh();
  await h.button("Retry").dispatch("click");
  assert.deepEqual(h.calls.filter(call => call[0] === "POST"), [["POST", "/api/lane/obsidian/retry", {}]]);
  assert.match(h.text(), /restart/i);
});

test("Obsidian disable asks for confirmation, and declining sends nothing", async () => {
  const h = setup();
  await h.panel.refresh();
  await h.button("Disable").dispatch("click");
  assert.deepEqual(h.calls.filter(call => call[0] === "POST"), []);
  await h.button("Cancel").dispatch("click");
  assert.deepEqual(h.calls.filter(call => call[0] === "POST"), []);
  await h.button("Disable").dispatch("click");
  await h.button("Confirm").dispatch("click");
  assert.deepEqual(h.calls.filter(call => call[0] === "POST"), [["POST", "/api/lane/obsidian/disable", {}]]);
  assert.match(h.text(), /disabled/i);
});

test("Obsidian port refusal is displayed", async () => {
  const h = setup();
  h.responses.set(base, { ok: false, status: 404, text: "Not available on this port." });
  await h.panel.refresh();
  assert.match(h.text(), /Not available on this port\./);
});

test("Obsidian reason is translated with replyText", async () => {
  const h = setup();
  h.responses.set(base, ok({ state: "blocked", reason: "daemon-blocked" }));
  await h.panel.refresh();
  assert.deepEqual(h.reasons, ["daemon-blocked"]);
  assert.match(h.text(), /The daemon is blocked and cannot make this change now\./);
  assert.doesNotMatch(h.text(), /daemon-blocked/);
});
