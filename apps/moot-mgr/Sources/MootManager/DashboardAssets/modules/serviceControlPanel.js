// modules/serviceControlPanel.js: the Daemon lane view's service control panel
// (MOOT_MGR SPEC §17 feature 11, §17.4). gen_static_assets.sh and rust/build.rs
// compose it into the served /app.js after transferPanel.js and before
// laneConnection.js, in the order app.parts lists; app.js calls
// serviceControlPanel($, laneCall(...), reasonText, connection), which wires
// #serviceControlRefresh and #serviceControl's toggle itself.
//
// Refresh reads GET /api/lane/service. Start posts at once; Stop posts only
// after its Confirm, and Cancel posts nothing. Each write is one POST of {}
// under /api/lane/service/, followed by one refresh. moot-mgr answers these
// routes itself through launchctl, so a failure arrives as one of moot-mgr's
// own codes, already turned into reply.text by laneCall; reasonText is taken
// for the same call shape as the other feature panels and has no daemon reason
// to read here. When a read says the daemon is running, connection.refresh()
// (laneConnection.js) updates the connection line at once. The replies reach
// the page through textContent only, never as markup.
function serviceControlPanel($, call, reasonText, connection) {
  const PATH = "/api/lane/service";
  // The text for each verb moot-mgr posted; a 200 reply's action is that verb.
  const SENT_TEXT = { start: "Start sent.", stop: "Stop sent." };

  let confirming = false;
  let posting = false;

  function node(tag, text) {
    const element = document.createElement(tag);
    element.textContent = text;
    return element;
  }

  function button(text, onClick) {
    const element = node("button", text);
    element.className = "btn";
    element.type = "button";
    element.addEventListener("click", onClick);
    return element;
  }

  function yesNo(value) {
    return value === true ? "yes" : "no";
  }

  function statusLines(data) {
    return [
      "Loaded: " + yesNo(data.loaded) + ".",
      "Running: " + yesNo(data.running) + ".",
      typeof data.pid === "number" ? "PID: " + data.pid + "." : "No PID.",
    ];
  }

  // Stop sends nothing until Confirm: this names what it does.
  function actionNodes() {
    if (confirming) {
      return [
        node("p", "Stop the mootx01 daemon? It stays stopped until it is started here or you log in again."),
        button("Confirm", act.confirm),
        button("Cancel", act.cancel),
      ];
    }
    return [button("Start", act.start), button("Stop", act.stop)];
  }

  function renderActions() {
    $("#serviceControlActions").replaceChildren(...actionNodes());
  }

  async function refresh() {
    const reply = await call.get(PATH);
    const texts = reply.ok ? statusLines(reply.data) : [reply.text];
    $("#serviceControlStatus").replaceChildren(...texts.map(text => node("p", text)));
    if (reply.ok && reply.data.running === true) connection.refresh();
  }

  async function send(verb) {
    if (posting) return;
    posting = true;
    try {
      const reply = await call.post(PATH + "/" + verb, {});
      $("#serviceControlResult").textContent = reply.ok ? SENT_TEXT[verb] : reply.text;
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
    stop() {
      if (!posting) ask(true);
    },
    cancel: () => ask(false),
    confirm() {
      ask(false);
      return send("stop");
    },
  };

  renderActions();
  $("#serviceControlRefresh").addEventListener("click", refresh);
  // Closing the panel drops a pending confirm step, so nothing waits on a hidden Confirm.
  $("#serviceControl").addEventListener("toggle", () => {
    if (!$("#serviceControl").open && confirming) ask(false);
  });

  return { refresh };
}
