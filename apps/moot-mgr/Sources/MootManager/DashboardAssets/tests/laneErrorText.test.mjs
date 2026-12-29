import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import vm from "node:vm";

const modules = process.env.MOOT_PAGE_MODULES ?? fileURLToPath(new URL("../modules", import.meta.url));
const source = readFileSync(resolve(modules, "laneErrorText.js"), "utf8");

function laneErrorText() {
  const context = vm.createContext({});
  vm.runInContext(source, context);
  return context.laneErrorText;
}

test("lane gate codes give their text", () => {
  const text = laneErrorText();
  assert.equal(text("unauthorized"), "The daemon refused the password.");
  assert.equal(text("bad_response"), "The daemon's manager lane sent a reply moot-mgr could not read.");
  assert.equal(text("throttled"), "Too many failed attempts.");
});

test("feature route codes give their text", () => {
  const text = laneErrorText();
  assert.equal(text("needs_password"), "moot-mgr is not connected to the daemon. Connect above first.");
  assert.equal(text("tool_refused"), "The daemon refused this call.");
});

test("daemon reason codes give their text", () => {
  const text = laneErrorText();
  assert.equal(text("daemon-blocked"), "The daemon is blocked and cannot make this change now.");
  assert.equal(text("estate-key-missing"), "The estate's key is missing.");
  assert.equal(text("format-unsupported"), "This daemon cannot open the estate's format: it was written by a newer mootx01, or in a format older than this daemon can upgrade.");
  assert.equal(text("posture-mismatch"), "The estate's encryption setting does not match its database file or key, so the daemon did not open it.");
  assert.equal(text("unknown"), "The daemon gave a reason moot-mgr does not know.");
});

test("a code not listed is shown inside the refusal sentence", () => {
  const text = laneErrorText();
  assert.equal(text("refused"), "The daemon refused the request (refused).");
  assert.equal(text("no_such_code"), "The daemon refused the request (no_such_code).");
});

test("inherited object names are not table rows", () => {
  const text = laneErrorText();
  assert.equal(text("toString"), "The daemon refused the request (toString).");
  assert.equal(text("constructor"), "The daemon refused the request (constructor).");
});

const serviceCodes = [
  "service_busy", "service_not_installed", "launchctl_failed", "launchctl_timeout", "launchctl_unreadable",
];
for (const code of serviceCodes) {
  test(`${code} has its own human-readable error text`, () => {
    const message = laneErrorText()(code);
    assert.notEqual(message, `The daemon refused the request (${code}).`);
    assert.ok(!message.includes(code));
    assert.ok(message.length > 0);
    for (const other of serviceCodes.filter(other => other !== code)) {
      assert.notEqual(message, laneErrorText()(other), other);
    }
  });
}

// Each of these codes must be a row, never the refusal fallback that shows the
// raw code: the two path checks, the LAN, Obsidian and transfer reason codes,
// and the community-1.3.0 `destination-exists`.
test("LAN, Obsidian and transfer codes are table rows", () => {
  const text = laneErrorText();
  const codes = [
    "invalid_path", "invalid_file_name",
    "lan-authority-missing", "lan-policy-forbidden", "lan-network-unavailable", "lan-credential-expired",
    "vault-authorization-missing", "vault-access-revoked", "sync-not-retryable",
    "plan-stale", "policy-refused", "permission-revoked", "job-interrupted", "destination-exists",
  ];
  for (const code of codes) {
    assert.notEqual(text(code), "The daemon refused the request (" + code + ").", code);
    assert.ok(!text(code).includes(code), code);
  }
  assert.equal(text("job-interrupted"), "The transfer stopped when the daemon stopped. The daemon keeps it waiting and does not run it again, and cancelling it leaves it waiting. Make a new plan to start the transfer again.");
  assert.equal(text("destination-exists"), "Something already exists at the export destination, and nothing was replaced. Choose another destination.");
});
