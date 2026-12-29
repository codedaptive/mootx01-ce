// modules/reviewCenterPanel.js: the Daemon lane view's Review Center panel
// (MOOT_MGR SPEC §17 feature 6). gen_static_assets.sh and rust/build.rs compose
// it into the served /app.js after reviewCenterView.js, in the order app.parts
// lists; app.js calls reviewCenterPanel($, laneCall(...), reasonText), which
// wires #reviewCenterRefresh and #reviewCenter's toggle itself.
//
// Refresh reads GET /api/lane/review; each mode's Open reads that kind's
// session. Apply and Complete post at once; Reverse and a duplicate choice post
// only after their Confirm, and Cancel posts nothing. Each write is one POST
// under /api/lane/review/ with the daemon's body spelling, followed by one GET
// of the same kind's session.
function reviewCenterPanel($, call, reasonText) {
  const PATH = "/api/lane/review";
  // The text for each `action` of a write reply; another action is shown as itself.
  const ACTION_TEXT = { apply: "Apply sent", reverse: "Reverse sent", resolveDuplicate: "Resolve duplicates sent", complete: "Complete sent" };
  // The daemon's write outcomes; another outcome is shown as itself.
  const OUTCOME_TEXT = {
    applied: "done",
    alreadyApplied: "already done",
    partiallyApplied: "partly done",
    staleSession: "the session is out of date; open it again",
    conflict: "it conflicts with the estate's current state",
    refused: "refused",
    failed: "failed",
    completed: "completed",
  };
  const view = reviewCenterView(reasonText);

  let kind = null;
  let reply = null;
  let confirming = null;
  let posting = false;

  function render() {
    $("#reviewCenterSession").replaceChildren(...view.session(reply, act, confirming));
  }

  function label(table, value) {
    return Object.hasOwn(table, value) ? table[value] : String(value);
  }

  // A reply with no outcome is the envelope only: the action was still sent.
  function outcomeText(data) {
    let text = label(ACTION_TEXT, data.action);
    if (typeof data.outcome === "string") text += ": " + label(OUTCOME_TEXT, data.outcome);
    text += ".";
    if (typeof data.reason === "string") text += " " + reasonText(data.reason);
    if (Array.isArray(data.keptMemoryIds)) text += " " + data.keptMemoryIds.length + " records kept.";
    if (typeof data.skippedCount === "number") text += " " + data.skippedCount + " records skipped.";
    if (data.receipt) text += " " + view.receiptText(data.receipt);
    return text;
  }

  async function refresh() {
    const modes = await call.get(PATH);
    if (!modes.ok) {
      $("#reviewCenterModes").textContent = modes.text;
      return;
    }
    $("#reviewCenterModes").replaceChildren(...view.modes(modes.data.modes, open));
  }

  async function open(chosen) {
    kind = chosen;
    confirming = null;
    const session = await call.get(PATH + "/session?kind=" + encodeURIComponent(chosen));
    if (!session.ok) {
      reply = null;
      $("#reviewCenterSession").textContent = session.text;
      return;
    }
    reply = session.data;
    render();
  }

  async function send(verb, body) {
    if (posting) return;
    posting = true;
    try {
      const written = await call.post(PATH + "/" + verb, body);
      $("#reviewCenterResult").textContent = written.ok ? outcomeText(written.data) : written.text;
      await open(kind);
    } finally {
      posting = false;
    }
  }

  function sessionID() {
    return reply.session.id;
  }

  function ask(pending) {
    confirming = pending;
    render();
  }

  const act = {
    apply: action => send("apply", { actionID: action.id, sessionID: sessionID() }),
    reverse: action => ask({ verb: "reverse", action }),
    choose: (group, choice) => ask({ verb: "resolve-duplicate", group, choice }),
    cancel: () => ask(null),
    confirm() {
      const pending = confirming;
      if (pending.verb === "reverse") return send("reverse", { actionID: pending.action.id, sessionID: sessionID() });
      return send("resolve-duplicate", { groupID: pending.group.id, choiceID: pending.choice.id, sessionID: sessionID() });
    },
    complete: () => send("complete", { sessionID: sessionID() }),
  };

  $("#reviewCenterRefresh").addEventListener("click", refresh);
  // Closing the panel drops a pending confirm step, so nothing waits on a hidden Confirm.
  $("#reviewCenter").addEventListener("toggle", () => {
    if (!$("#reviewCenter").open && confirming) ask(null);
  });

  return { refresh };
}
