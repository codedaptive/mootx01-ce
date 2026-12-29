// API: lanControlPanel($, call, replyText) -> { refresh() }.
// The panel owns #lanControl and #lanControlRefresh; its action buttons are in its rendered roots.
import test from "node:test";
import assert from "node:assert/strict";
import { setupG4Panel } from "./panelTestSupport.mjs";

const status = "/api/lane/lan";
const policy = "/api/lane/lan/policy";
const ok = data => ({ ok: true, data });

function setup() {
  return setupG4Panel("lanControl", {
    [status]: ok({ state: "active", endpoint: "https://lan.example:1234", authentication: "valid" }),
    [policy]: ok({ eligibleCount: 12, ineligibleCount: 3, policyDescription: "<b>Local only</b>" }),
    [status + "/start"]: ok({ action: "start", outcome: "started", endpoint: "https://lan.example:1234", authentication: "valid" }),
    [status + "/stop"]: ok({ action: "stop", outcome: "stopped" }),
    [status + "/refresh-eligibility"]: ok({ action: "refresh-eligibility", outcome: "updated", eligibleCount: 8, ineligibleCount: 2 }),
  });
}

test("LAN refresh gets status and policy and renders their payloads as literal text", async () => {
  const h = setup();
  await h.panel.refresh();
  assert.deepEqual(h.calls, [["GET", "/api/lane/lan"], ["GET", "/api/lane/lan/policy"]]);
  for (const value of ["active", "https://lan.example:1234", "valid", "12", "3", "<b>Local only</b>"]) assert.ok(h.text().includes(value), value);
  assert.deepEqual(h.htmlWrites, []);
});

test("LAN start posts an empty body and displays its outcome", async () => {
  const h = setup();
  await h.panel.refresh();
  await h.button("Start").dispatch("click");
  assert.deepEqual(h.calls.filter(call => call[0] === "POST"), [["POST", "/api/lane/lan/start", {}]]);
  assert.match(h.text(), /started/i);
});

test("LAN refresh eligibility posts an empty body and displays returned counts", async () => {
  const h = setup();
  await h.panel.refresh();
  await h.button("Refresh eligibility").dispatch("click");
  assert.deepEqual(h.calls.filter(call => call[0] === "POST"), [["POST", "/api/lane/lan/refresh-eligibility", {}]]);
  assert.match(h.text(), /8/);
  assert.match(h.text(), /2/);
});

test("LAN stop asks for confirmation, and declining sends nothing", async () => {
  const h = setup();
  await h.panel.refresh();
  await h.button("Stop").dispatch("click");
  assert.deepEqual(h.calls.filter(call => call[0] === "POST"), []);
  await h.button("Cancel").dispatch("click");
  assert.deepEqual(h.calls.filter(call => call[0] === "POST"), []);
  await h.button("Stop").dispatch("click");
  await h.button("Confirm").dispatch("click");
  assert.deepEqual(h.calls.filter(call => call[0] === "POST"), [["POST", "/api/lane/lan/stop", {}]]);
  assert.match(h.text(), /stopped/i);
});

test("LAN port refusal is displayed", async () => {
  const h = setup();
  h.responses.set(status, { ok: false, status: 404, text: "Not available on this port." });
  await h.panel.refresh();
  assert.match(h.text(), /Not available on this port\./);
});

test("LAN blocked reason goes through replyText rather than displaying daemon code", async () => {
  const h = setup();
  h.responses.set(status, ok({ state: "blocked", reason: "daemon-blocked" }));
  await h.panel.refresh();
  assert.deepEqual(h.reasons, ["daemon-blocked"]);
  assert.match(h.text(), /The daemon is blocked and cannot make this change now\./);
  assert.doesNotMatch(h.text(), /daemon-blocked/);
});
