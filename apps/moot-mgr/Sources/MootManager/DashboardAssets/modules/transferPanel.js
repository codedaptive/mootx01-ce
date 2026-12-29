// modules/transferPanel.js: the Daemon lane view's Transfer panel (MOOT_MGR SPEC §17 feature 9).
// gen_static_assets.sh and rust/build.rs compose it into the served /app.js after transferView.js,
// in the order app.parts lists; app.js calls transferPanel($, laneCall(...), reasonText), which
// wires #transferRefresh and #transfer's toggle itself.
//
// Refresh reads GET /api/lane/transfer/export-scopes. Each import and export step is one
// POST under /api/lane/transfer/ on its button; execute sends back the plan's token, which
// the page never shows. A submitted job is read with GET /api/lane/transfer/job?jobID=
// every 2 s while #transfer is open, until the job ends (completed, failed, cancelled), the
// daemon no longer knows it, or a read fails. Cancel job posts only after its Confirm, and
// Back posts nothing. timers defaults to the browser's own; the tests pass fakes.
function transferPanel($, call, reasonText, timers = {
  setTimeout: (fn, ms) => setTimeout(fn, ms),
  clearTimeout: id => clearTimeout(id),
}) {
  const PATH = "/api/lane/transfer";
  const POLL_MS = 2000;
  const ENDED = ["completed", "failed", "cancelled"];
  const view = transferView(reasonText);
  // One field each for the panel's life, so typed values survive every render.
  const fields = {
    importPath: view.field("input", "importPath", "Import file path"),
    exportPath: view.field("input", "exportPath", "Export folder path"),
    fileName: view.field("input", "fileName", "Export file name"),
    scopeToken: view.field("select", "scopeToken", "Export scope"),
  };
  // Each direction's current plan; its planToken goes back only to execute.
  const plans = { import: null, export: null };
  let job = null;
  let confirming = false;
  let poll = null;
  let posting = false;

  // Fields and step buttons are placed once (below): a poll never moves a field being typed in.
  function render() {
    $("#transferImportPlan").replaceChildren(...view.planNodes(plans.import, "Import execute", () => execute("import")));
    $("#transferExportPlan").replaceChildren(...view.planNodes(plans.export, "Export execute", () => execute("export")));
    $("#transferJob").replaceChildren(...view.jobNodes(job, act, confirming));
  }

  async function refresh() {
    const reply = await call.get(PATH + "/export-scopes");
    if (!reply.ok) {
      $("#transferResult").textContent = reply.text;
      return;
    }
    fields.scopeToken.replaceChildren(...reply.data.scopes.map(view.scopeOption));
  }

  function stopPolling() {
    if (poll !== null) timers.clearTimeout(poll);
    poll = null;
  }

  // One poll at a time: a tick still reading when the panel reopens finds the new one.
  function schedule() {
    if (poll === null && $("#transfer").open) poll = timers.setTimeout(tick, POLL_MS);
  }

  // The panel may close without a toggle event reaching the page, so each tick checks it.
  async function tick() {
    poll = null;
    const tracked = job;
    if (!$("#transfer").open || !tracked || !tracked.active) return;
    const reply = await call.get(PATH + "/job?jobID=" + encodeURIComponent(tracked.id));
    if (job !== tracked) return;
    const data = reply.ok ? reply.data : {};
    tracked.reply = reply;
    tracked.active = data.outcome === "status" && Boolean(data.job) && !ENDED.includes(data.job.state);
    render();
    if (tracked.active) schedule();
  }

  // One write: the result line, then the reply's data, or null when it was refused.
  async function send(verb, body) {
    if (posting) return null;
    posting = true;
    try {
      const reply = await call.post(PATH + "/" + verb, body);
      $("#transferResult").textContent = reply.ok ? view.outcomeText(verb, reply.data) : reply.text;
      return reply.ok ? reply.data : null;
    } finally {
      posting = false;
    }
  }

  async function makePlan(direction, body) {
    if (posting) return;
    const data = await send(direction + "-plan", body);
    plans[direction] = data && data.outcome === "planned" && data.plan ? data.plan : null;
    render();
  }

  // A plan is executed at most once: never while a post is in flight, and dropped once the daemon replies.
  async function execute(direction) {
    const plan = plans[direction];
    if (!plan || posting) return;
    const data = await send(direction + "-execute", { planToken: plan.planToken });
    plans[direction] = null;
    if (data && data.outcome === "submitted" && typeof data.jobId === "string") {
      stopPolling();
      job = { id: data.jobId, reply: null, active: true };
      confirming = false;
      schedule();
    }
    render();
  }

  function ask(value) {
    confirming = value;
    render();
  }

  const act = {
    importSource: () => send("import-source", { path: fields.importPath.value }),
    importPlan: () => makePlan("import", { path: fields.importPath.value }),
    exportDestination: () => send("export-destination", { path: fields.exportPath.value, fileName: fields.fileName.value }),
    exportPlan: () => makePlan("export",
      { path: fields.exportPath.value, fileName: fields.fileName.value, scopeToken: fields.scopeToken.value }),
    cancelJob: () => ask(true),
    back: () => ask(false),
    async confirmCancel() {
      const tracked = job;
      confirming = false;
      const data = await send("job-cancel", { jobID: tracked.id });
      if (data && ["cancelled", "notFound"].includes(data.outcome)) {
        tracked.active = false;
        stopPolling();
      }
      render();
    },
  };

  $("#transferImport").replaceChildren(fields.importPath,
    view.button("Import source", act.importSource), view.button("Import plan", act.importPlan));
  $("#transferExport").replaceChildren(fields.exportPath, fields.fileName,
    view.button("Export destination", act.exportDestination), fields.scopeToken, view.button("Export plan", act.exportPlan));
  render();
  $("#transferRefresh").addEventListener("click", refresh);
  $("#transfer").addEventListener("toggle", () => {
    if (!$("#transfer").open) {
      stopPolling();
      ask(false);
    } else if (job && job.active) {
      schedule();
    }
  });

  return { refresh };
}
