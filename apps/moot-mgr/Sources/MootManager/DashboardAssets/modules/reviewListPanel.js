// modules/reviewListPanel.js: the review list shared by the Daemon lane view's
// Fact review and Proposal review panels (MOOT_MGR SPEC §17 features 13 and 14,
// §17.3). gen_static_assets.sh and rust/build.rs compose it into the served
// /app.js before factReviewPanel.js and proposalReviewPanel.js, which call
// reviewListPanel($, call, config) with their routes, decisions and element ids.
//
// The list is read only when Refresh is pressed. Each row has a checkbox, its
// own Approve and Reject, and its own outcome. "Approve checked" and "Reject
// checked" are a loop of single POSTs to config.reviewPath (runBulk): one at a
// time, in row order; one refusal neither stops nor undoes the others. There is
// no batch route. The daemon's strings reach the page through textContent only.
function reviewListPanel($, call, config) {
  const ids = config.ids;
  let entries = [];
  let busy = false;

  function element(tag, text) {
    const node = document.createElement(tag);
    node.textContent = text;
    return node;
  }

  function entryOf(record) {
    const row = document.createElement("tr");
    const box = document.createElement("input");
    box.type = "checkbox";
    row.appendChild(document.createElement("td")).appendChild(box);
    for (const text of config.cellsOf(record)) row.appendChild(element("td", text));
    const entry = { id: config.idOf(record), row: row, box: box, outcome: element("td", "") };
    for (const [label, decision] of [["Approve", config.approve], ["Reject", config.reject]]) {
      const button = element("button", label);
      button.type = "button";
      button.addEventListener("click", () => act([entry.id], decision));
      row.appendChild(document.createElement("td")).appendChild(button);
    }
    row.appendChild(entry.outcome);
    return entry;
  }

  // A failed refresh clears the rows so no earlier listing reads as current.
  function render(data, status) {
    entries = data ? config.rowsOf(data).map(entryOf) : [];
    $(ids.list).replaceChildren(...entries.map(entry => entry.row));
    $(ids.table).hidden = entries.length === 0;
    $(ids.note).textContent = data && config.noteOf ? config.noteOf(data) : "";
    $(ids.result).textContent = status;
  }

  async function refresh() {
    const button = $(ids.refresh);
    button.disabled = true;
    $(ids.result).textContent = "Contacting moot-mgr…";
    try {
      const reply = await call.get(config.listPath);
      if (!reply.ok) return render(null, reply.text);
      render(reply.data, "");
      if (entries.length === 0) $(ids.result).textContent = "Nothing is waiting for review.";
    } finally {
      button.disabled = false;
    }
  }

  async function review(id, decision) {
    const reply = await call.post(config.reviewPath, { id: id, decision: decision });
    return reply.ok ? { ok: true, decision: decision } : reply;
  }

  // One review run at a time, so a second press cannot interleave its POSTs.
  async function act(targets, decision) {
    if (busy || targets.length === 0) return;
    busy = true;
    const shown = entries.filter(entry => targets.includes(entry.id));
    for (const entry of shown) entry.outcome.textContent = "Sending…";
    try {
      const outcomes = await runBulk(targets, decision, review);
      shown.forEach((entry, index) => { entry.outcome.textContent = outcomes[index].text; });
    } finally {
      busy = false;
    }
  }

  function checked() {
    return entries.filter(entry => entry.box.checked).map(entry => entry.id);
  }

  return {
    refresh: refresh,
    approveChecked: () => act(checked(), config.approve),
    rejectChecked: () => act(checked(), config.reject),
  };
}

// Reviews each id in order, waiting for one before sending the next. A refusal
// or a failed call is that id's outcome and the loop goes on.
async function runBulk(ids, decision, review) {
  const outcomes = [];
  for (const id of ids) {
    let result;
    try {
      result = await review(id, decision);
    } catch (_) {
      result = { ok: false, text: "moot-mgr did not answer. Check that it is still running." };
    }
    outcomes.push({ id: id, ok: result.ok, text: outcomeText(result) });
  }
  return outcomes;
}

// "Approved" for an accept, "Rejected" for a decline or reject, and the
// refusal's own text otherwise.
function outcomeText(result) {
  if (!result.ok) return result.text;
  return result.decision === "accept" ? "Approved" : "Rejected";
}
