// modules/estateSetupPanel.js: the Daemon lane view's Estate setup panel
// (MOOT_MGR SPEC §17 feature 2). gen_static_assets.sh and rust/build.rs compose
// it into the served /app.js after estateSetupView.js, in the order app.parts
// lists; app.js calls estateSetupPanel($, laneCall(...), reasonText), which wires
// #estateSetupRefresh and #estateSetup's toggle itself.
//
// It reads GET /api/lane/estate when Refresh is pressed, and every 2 s while the
// daemon reports a migration running and the panel (#estateSetup) is open; a
// GET already in flight is joined, never repeated. Each action is one POST
// under /api/lane/estate/, followed by one refresh. Recovery posts only after
// its Confirm. timers defaults to the browser's own; the tests pass fakes.
function estateSetupPanel($, call, reasonText, timers = {
  setTimeout: (fn, ms) => setTimeout(fn, ms),
  clearTimeout: id => clearTimeout(id),
}) {
  const PATH = "/api/lane/estate";
  const POLL_MS = 2000;
  // The outcome text for each `action` of a write reply; another action is shown as itself.
  const ACTION_TEXT = { create: "Create sent", open: "Open sent", migrate: "Migration sent", recover: "Recovery sent", cancel: "Cancel sent" };

  let last = null;
  let confirming = null;
  let inFlight = null;
  let poll = null;
  let posting = false;

  function stopPolling() {
    if (poll !== null) timers.clearTimeout(poll);
    poll = null;
  }

  function line(text) {
    const node = document.createElement("p");
    node.textContent = text;
    return node;
  }

  function show(view) {
    $("#estateSetupState").replaceChildren(...view.lines.map(line));
    $("#estateSetupActions").replaceChildren(...view.actions);
  }

  function render() {
    show(estateSetupView(last, act, reasonText, confirming));
  }

  // The outcome comes from the request's action plus the reply's target and state.
  function outcomeText(data) {
    let text = Object.hasOwn(ACTION_TEXT, data.action) ? ACTION_TEXT[data.action] : String(data.action);
    if (typeof data.target === "string") text += ": " + data.target;
    if (data.lifecycle && typeof data.lifecycle.reason === "string") text += ". " + reasonText(data.lifecycle.reason);
    return text;
  }

  async function load() {
    stopPolling();
    const reply = await call.get(PATH);
    confirming = null;
    if (!reply.ok) {
      last = null;
      show({ lines: [reply.text], actions: [] });
      return;
    }
    last = reply.data;
    render();
    if (last.state === "migrating" && $("#estateSetup").open) poll = timers.setTimeout(tick, POLL_MS);
  }

  function refresh() {
    inFlight ??= load().finally(() => { inFlight = null; });
    return inFlight;
  }

  // The panel may close without a toggle event reaching the page, so each tick checks it.
  function tick() {
    poll = null;
    return $("#estateSetup").open ? refresh() : undefined;
  }

  async function send(verb, body) {
    if (posting) return;
    posting = true;
    try {
      const reply = await call.post(PATH + "/" + verb, body);
      $("#estateSetupResult").textContent = reply.ok ? outcomeText(reply.data) : reply.text;
      // Wait out a GET that started before the POST, so the refresh reads the new state.
      if (inFlight) await inFlight;
      await refresh();
    } finally {
      posting = false;
    }
  }

  function create(name) {
    if (name.trim() === "") {
      $("#estateSetupResult").textContent = "Enter a name for the new estate.";
      return undefined;
    }
    return send("create", { name });
  }

  const act = {
    create,
    open: estateID => send("open", { estateID }),
    migrate: planID => send("migrate", { planID }),
    cancel: operationID => send("cancel", { operationID }),
    recover(choice) { confirming = choice; render(); },
    back() { confirming = null; render(); },
    confirm: choice => send("recover", { choiceID: choice.id }),
  };

  $("#estateSetupRefresh").addEventListener("click", refresh);
  $("#estateSetup").addEventListener("toggle", () => {
    if (!$("#estateSetup").open) stopPolling();
  });

  return { refresh };
}
