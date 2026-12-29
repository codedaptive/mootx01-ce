// modules/lanControlPanel.js: the Daemon lane view's LAN control panel
// (MOOT_MGR SPEC §17 feature 7). gen_static_assets.sh and rust/build.rs compose
// it into the served /app.js after lanControlView.js, in the order app.parts
// lists; app.js calls lanControlPanel($, laneCall(...), reasonText), which wires
// #lanControlRefresh and #lanControl's toggle itself.
//
// Refresh reads GET /api/lane/lan, then GET /api/lane/lan/policy. Start and
// Refresh eligibility post at once; Stop posts only after its Confirm, and
// Cancel posts nothing. Each write is one POST of {} under /api/lane/lan/,
// followed by one refresh.
function lanControlPanel($, call, reasonText) {
  const PATH = "/api/lane/lan";
  const view = lanControlView(reasonText);

  let confirming = false;
  let posting = false;

  function renderActions() {
    $("#lanControlActions").replaceChildren(...view.actions(act, confirming));
  }

  async function refresh() {
    const status = await call.get(PATH);
    const policy = await call.get(PATH + "/policy");
    $("#lanControlStatus").replaceChildren(...view.lines([
      ...(status.ok ? view.statusLines(status.data) : [status.text]),
      ...(policy.ok ? view.policyLines(policy.data) : [policy.text]),
    ]));
  }

  async function send(verb) {
    if (posting) return;
    posting = true;
    try {
      const reply = await call.post(PATH + "/" + verb, {});
      $("#lanControlResult").textContent = reply.ok ? view.outcomeText(verb, reply.data) : reply.text;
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
    start: () => send("start"),
    refreshEligibility: () => send("refresh-eligibility"),
    stop: () => ask(true),
    cancel: () => ask(false),
    confirm() {
      ask(false);
      return send("stop");
    },
  };

  renderActions();
  $("#lanControlRefresh").addEventListener("click", refresh);
  // Closing the panel drops a pending confirm step, so nothing waits on a hidden Confirm.
  $("#lanControl").addEventListener("toggle", () => {
    if (!$("#lanControl").open && confirming) ask(false);
  });

  return { refresh };
}
