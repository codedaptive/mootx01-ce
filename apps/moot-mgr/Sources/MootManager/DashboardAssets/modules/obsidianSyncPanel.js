// modules/obsidianSyncPanel.js: the Daemon lane view's Obsidian sync panel
// (MOOT_MGR SPEC §17 feature 8). gen_static_assets.sh and rust/build.rs compose
// it into the served /app.js after obsidianSyncView.js, in the order app.parts
// lists; app.js calls obsidianSyncPanel($, laneCall(...), reasonText), which
// wires #obsidianSyncRefresh and #obsidianSync's toggle itself.
//
// Refresh reads GET /api/lane/obsidian, then GET /api/lane/obsidian/authorization.
// Select vault posts the typed path; Enable and Retry post {} at once; Disable
// posts {} only after its Confirm, and Cancel posts nothing. Each write is one
// POST under /api/lane/obsidian/, followed by one refresh.
function obsidianSyncPanel($, call, reasonText) {
  const PATH = "/api/lane/obsidian";
  const view = obsidianSyncView(reasonText);
  // One input for the panel's life, so a typed path survives every render.
  const path = view.pathField();

  let confirming = false;
  let posting = false;

  function renderActions() {
    $("#obsidianSyncActions").replaceChildren(...view.actions(path, act, confirming));
  }

  async function refresh() {
    const status = await call.get(PATH);
    const authorization = await call.get(PATH + "/authorization");
    $("#obsidianSyncStatus").replaceChildren(...view.lines([
      ...(status.ok ? view.statusLines(status.data) : [status.text]),
      ...(authorization.ok ? view.authorizationLines(authorization.data) : [authorization.text]),
    ]));
  }

  async function send(verb, body) {
    if (posting) return;
    posting = true;
    try {
      const reply = await call.post(PATH + "/" + verb, body);
      $("#obsidianSyncResult").textContent = reply.ok ? view.outcomeText(verb, reply.data) : reply.text;
      await refresh();
    } finally {
      posting = false;
    }
  }

  function ask(value) {
    confirming = value;
    renderActions();
  }

  const act = {
    selectVault: () => send("select-vault", { path: path.value }),
    enable: () => send("enable", {}),
    retry: () => send("retry", {}),
    disable: () => ask(true),
    cancel: () => ask(false),
    confirm() {
      ask(false);
      return send("disable", {});
    },
  };

  renderActions();
  $("#obsidianSyncRefresh").addEventListener("click", refresh);
  // Closing the panel drops a pending confirm step, so nothing waits on a hidden Confirm.
  $("#obsidianSync").addEventListener("toggle", () => {
    if (!$("#obsidianSync").open && confirming) ask(false);
  });

  return { refresh };
}
