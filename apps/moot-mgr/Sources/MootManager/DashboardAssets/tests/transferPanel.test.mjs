// API: transferPanel($, call, replyText, timers) -> { refresh() }.
// timers has setTimeout(fn, ms) and clearTimeout(id), as in estateSetupPanel.
// The panel owns #transfer and #transferRefresh. Its fields are named importPath,
// exportPath, fileName and scopeToken; action labels identify import/export steps.
import test from "node:test";
import assert from "node:assert/strict";
import { setupG4Panel } from "./panelTestSupport.mjs";

const base = "/api/lane/transfer";
const jobPath = "/api/lane/transfer/job?jobID=job%2F7";
const ok = data => ({ ok: true, data });
const plan = { format: "MOOT JSON", recognized: true, candidateCount: 17, conflictCount: 2, invalidCount: 3, policyExclusionCount: 4, estimatedTransferCount: 8, executionPermitted: true, planToken: "private-plan-token" };
function setup() {
  return setupG4Panel("transfer", {
    [base + "/export-scopes"]: ok({ scopes: [{ scopeToken: "private-scope-token", candidateCount: 31, description: "<b>All eligible records</b>" }] }),
    [base + "/import-source"]: ok({ action: "import-source", outcome: "selected", format: "MOOT JSON", recognized: true, path: "/private/source.json" }),
    [base + "/import-plan"]: ok({ action: "import-plan", outcome: "planned", plan }),
    [base + "/import-execute"]: ok({ action: "import-execute", outcome: "submitted", jobId: "job/7" }),
    [base + "/export-destination"]: ok({ action: "export-destination", outcome: "selected", path: "/private/export" }),
    [base + "/export-plan"]: ok({ action: "export-plan", outcome: "planned", plan }),
    [base + "/export-execute"]: ok({ action: "export-execute", outcome: "submitted", jobId: "job/7" }),
    [base + "/job-cancel"]: ok({ action: "job-cancel", jobId: "job/7", outcome: "cancelled", stage: "beforeCommit" }),
    [jobPath]: ok({ jobId: "job/7", outcome: "status", job: { state: "running", processed: 5, total: 17 } }),
  });
}
async function startImport(h) {
  await h.panel.refresh();
  h.field("importPath").value = "/private/source.json";
  await h.button("Import plan").dispatch("click");
  await h.button("Import execute").dispatch("click");
}
function posts(h) { return h.calls.filter(call => call[0] === "POST"); }

test("transfer refresh reads scopes and renders offered descriptions as literal text without scope tokens", async () => {
  const h = setup();
  await h.panel.refresh();
  assert.deepEqual(h.calls, [["GET", "/api/lane/transfer/export-scopes"]]);
  assert.match(h.text(), /31/);
  assert.match(h.text(), /<b>All eligible records<\/b>/);
  assert.doesNotMatch(h.text(), /private-scope-token/);
  assert.deepEqual(h.htmlWrites, []);
});

test("import source sends path and displays format and recognition without echoing the path", async () => {
  const h = setup();
  await h.panel.refresh();
  h.field("importPath").value = "/private/source.json";
  await h.button("Import source").dispatch("click");
  assert.deepEqual(posts(h), [["POST", "/api/lane/transfer/import-source", { path: "/private/source.json" }]]);
  assert.match(h.text(), /MOOT JSON/);
  assert.match(h.text(), /recogniz/i);
  assert.doesNotMatch(h.text(), /\/private\/source\.json/);
});

test("import plan renders its fields without the token and execute sends that token", async () => {
  const h = setup();
  await h.panel.refresh();
  h.field("importPath").value = "/private/source.json";
  await h.button("Import plan").dispatch("click");
  for (const value of ["MOOT JSON", "17", "2", "3", "4", "8"]) assert.ok(h.text().includes(value), value);
  assert.doesNotMatch(h.text(), /private-plan-token|\/private\/source\.json/);
  await h.button("Import execute").dispatch("click");
  assert.deepEqual(posts(h), [
    ["POST", "/api/lane/transfer/import-plan", { path: "/private/source.json" }],
    ["POST", "/api/lane/transfer/import-execute", { planToken: "private-plan-token" }],
  ]);
  assert.doesNotMatch(h.text(), /private-plan-token|\/private\/source\.json/);
});

test("export destination posts path and file name without echoing the path", async () => {
  const h = setup();
  await h.panel.refresh();
  h.field("exportPath").value = "/private/export";
  h.field("fileName").value = "archive.json";
  await h.button("Export destination").dispatch("click");
  assert.deepEqual(posts(h), [["POST", "/api/lane/transfer/export-destination", { path: "/private/export", fileName: "archive.json" }]]);
  assert.doesNotMatch(h.text(), /\/private\/export/);
});

test("export plan sends selected scope, then execute sends plan token without displaying either", async () => {
  const h = setup();
  await h.panel.refresh();
  h.field("exportPath").value = "/private/export";
  h.field("fileName").value = "archive.json";
  h.field("scopeToken").value = "private-scope-token";
  await h.button("Export plan").dispatch("click");
  await h.button("Export execute").dispatch("click");
  assert.deepEqual(posts(h), [
    ["POST", "/api/lane/transfer/export-plan", { path: "/private/export", fileName: "archive.json", scopeToken: "private-scope-token" }],
    ["POST", "/api/lane/transfer/export-execute", { planToken: "private-plan-token" }],
  ]);
  assert.doesNotMatch(h.text(), /private-plan-token|private-scope-token|\/private\/export/);
});

test("execute schedules status polling with encoded job ID and displays progress", async () => {
  const h = setup();
  await startImport(h);
  assert.equal(h.timersPending.length, 1);
  await h.fire(h.timersPending[0]);
  assert.deepEqual(h.calls.filter(call => call[1].startsWith(base + "/job?")), [["GET", "/api/lane/transfer/job?jobID=job%2F7"]]);
  assert.match(h.text(), /running/i);
  assert.match(h.text(), /5/);
  assert.match(h.text(), /17/);
  assert.equal(h.timersPending.length, 2);
});

test("export execution also starts polling the submitted job", async () => {
  const h = setup();
  await h.panel.refresh();
  h.field("exportPath").value = "/private/export";
  h.field("fileName").value = "archive.json";
  h.field("scopeToken").value = "private-scope-token";
  await h.button("Export plan").dispatch("click");
  await h.button("Export execute").dispatch("click");
  assert.equal(h.timersPending.length, 1);
  await h.fire(h.timersPending[0]);
  assert.deepEqual(h.calls.filter(call => call[1] === jobPath), [["GET", "/api/lane/transfer/job?jobID=job%2F7"]]);
});

test("terminal job states and error replies stop polling", async () => {
  const terminalReplies = [
    ok({ jobId: "job/7", outcome: "status", job: { state: "completed" } }),
    ok({ jobId: "job/7", outcome: "status", job: { state: "failed" } }),
    ok({ jobId: "job/7", outcome: "status", job: { state: "cancelled" } }),
    ok({ jobId: "job/7", outcome: "notFound" }),
    ok({ jobId: "job/7", outcome: "failed", reason: "daemon-blocked" }),
    { ok: false, text: "Job status failed." },
  ];
  for (const reply of terminalReplies) {
    const h = setup();
    h.responses.set(jobPath, reply);
    await startImport(h);
    await h.fire(h.timersPending[0]);
    assert.equal(h.timersPending.length, 1, JSON.stringify(reply));
    assert.equal(h.calls.filter(call => call[1] === jobPath).length, 1);
  }
});

test("closing transfer stops polling even if a pending callback fires", async () => {
  const h = setup();
  await startImport(h);
  const pending = h.timersPending[0];
  h.$("#transfer").open = false;
  await h.$("#transfer").dispatch("toggle");
  await h.fire(pending);
  assert.equal(h.calls.filter(call => call[1] === jobPath).length, 0);
  assert.equal(h.timersPending.length, 1);
});

test("completed job shows a selectable receipt and counts", async () => {
  const h = setup();
  h.responses.set(jobPath, ok({ jobId: "job/7", outcome: "status", job: { state: "completed", receipt: "import-job/7-123", partial: true, stage: "afterCommit", counts: { transferred: 11, skipped: 2, conflicted: 3, excluded: 4, failed: 5 } } }));
  await startImport(h);
  await h.fire(h.timersPending[0]);
  for (const value of ["import-job/7-123", "11", "2", "3", "4", "5"]) assert.ok(h.text().includes(value), value);
  assert.match(h.text(), /partial/i);
  assert.match(h.text(), /after.?commit/i);
  assert.ok(h.nodes().some(node => node.textContent.includes("import-job/7-123") && node.style.userSelect === "text"), "receipt must be selectable");
});

test("job cancellation requires confirmation and declining sends no cancel", async () => {
  const h = setup();
  await startImport(h);
  await h.fire(h.timersPending[0]);
  await h.button("Cancel job").dispatch("click");
  assert.equal(posts(h).filter(call => call[1] === base + "/job-cancel").length, 0);
  await h.button("Back").dispatch("click");
  assert.equal(posts(h).filter(call => call[1] === base + "/job-cancel").length, 0);
  await h.button("Cancel job").dispatch("click");
  await h.button("Confirm").dispatch("click");
  assert.deepEqual(posts(h).filter(call => call[1] === base + "/job-cancel"), [["POST", "/api/lane/transfer/job-cancel", { jobID: "job/7" }]]);
});

test("transfer port refusal is displayed", async () => {
  const h = setup();
  h.responses.set(base + "/export-scopes", { ok: false, status: 404, text: "Not available on this port." });
  await h.panel.refresh();
  assert.match(h.text(), /Not available on this port\./);
});

test("job reason is translated with replyText, not shown as a daemon code", async () => {
  const h = setup();
  h.responses.set(jobPath, ok({ jobId: "job/7", outcome: "status", job: { state: "failed", reason: "daemon-blocked" } }));
  await startImport(h);
  await h.fire(h.timersPending[0]);
  assert.deepEqual(h.reasons, ["daemon-blocked"]);
  assert.match(h.text(), /The daemon is blocked and cannot make this change now\./);
  assert.doesNotMatch(h.text(), /daemon-blocked/);
});

function deferred() {
  let resolve;
  const promise = new Promise(done => { resolve = done; });
  return { promise, resolve };
}
async function planImport(h) {
  await h.panel.refresh();
  h.field("importPath").value = "/private/source.json";
  await h.button("Import plan").dispatch("click");
}
const executePosts = h => posts(h).filter(call => call[1] === base + "/import-execute");

test("a second Execute click while the first is pending makes no second call and throws nothing", async () => {
  const h = setup();
  await planImport(h);
  const reply = deferred();
  h.responses.set(base + "/import-execute", reply.promise);
  const execute = h.button("Import execute");
  const first = execute.dispatch("click");
  await execute.dispatch("click");
  assert.deepEqual(executePosts(h), [["POST", "/api/lane/transfer/import-execute", { planToken: "private-plan-token" }]]);
  reply.resolve(ok({ action: "import-execute", outcome: "submitted", jobId: "job/7" }));
  await first;
  assert.equal(executePosts(h).length, 1);
});

test("an Execute declined while a post is in flight keeps the plan, and a later Execute sends its token once", async () => {
  const h = setup();
  await planImport(h);
  const source = deferred();
  h.responses.set(base + "/import-source", source.promise);
  const pending = h.button("Import source").dispatch("click");
  await h.button("Import execute").dispatch("click");
  assert.equal(executePosts(h).length, 0);
  source.resolve(ok({ action: "import-source", outcome: "selected", format: "MOOT JSON", recognized: true }));
  await pending;
  await h.button("Import execute").dispatch("click");
  assert.deepEqual(executePosts(h), [["POST", "/api/lane/transfer/import-execute", { planToken: "private-plan-token" }]]);
});

test("a plan click declined while a post is in flight keeps the earlier plan, and its Execute sends that token once", async () => {
  const h = setup();
  await planImport(h);
  h.responses.set(base + "/import-plan", ok({ action: "import-plan", outcome: "planned", plan: { ...plan, planToken: "later-plan-token" } }));
  const source = deferred();
  h.responses.set(base + "/import-source", source.promise);
  const pending = h.button("Import source").dispatch("click");
  await h.button("Import plan").dispatch("click");
  source.resolve(ok({ action: "import-source", outcome: "selected", format: "MOOT JSON", recognized: true }));
  await pending;
  assert.equal(posts(h).filter(call => call[1] === base + "/import-plan").length, 1);
  await h.button("Import execute").dispatch("click");
  assert.deepEqual(executePosts(h), [["POST", "/api/lane/transfer/import-execute", { planToken: "private-plan-token" }]]);
});
