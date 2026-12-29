// modules/recallPanel.js: the Daemon lane view's Recall panel (MOOT_MGR SPEC §17
// feature 4). gen_static_assets.sh and rust/build.rs compose it into the served
// /app.js, in the order app.parts lists; app.js calls recallPanel($, laneCall(...))
// and wires search to #recallSearch with #recallQuery's text.
//
// It reads GET /api/lane/recall?q= only when the button is pressed. The lane
// session reads the daemon's default estate, so the panel has no estate field.
// The daemon's reply and every row's text reach the page through textContent
// only, never as markup.
function recallPanel($, call) {
  function cell(row, text) {
    const td = document.createElement("td");
    td.textContent = text;
    row.appendChild(td);
  }

  function resultRow(result) {
    const row = document.createElement("tr");
    cell(row, result.subject);
    cell(row, result.excerpt);
    cell(row, result.eventTime);
    cell(row, result.score.toFixed(2));
    cell(row, result.memoryId);
    return row;
  }

  // A failed search clears the rows and the reply so no earlier answer reads
  // as current.
  function render(data, status) {
    const rows = data ? recallRows(data) : [];
    $("#recallList tbody").replaceChildren(...rows.map(resultRow));
    $("#recallList").hidden = rows.length === 0;
    $("#recallReply").textContent = data ? data.reply : "";
    $("#recallResult").textContent = status;
  }

  async function search(query) {
    if (query.trim() === "") {
      render(null, "Enter something to recall.");
      return;
    }
    const button = $("#recallSearch");
    button.disabled = true;
    $("#recallResult").textContent = "Contacting moot-mgr…";
    try {
      const reply = await call.get("/api/lane/recall?q=" + encodeURIComponent(query));
      if (!reply.ok) return render(null, reply.text);
      const count = reply.data.results.length;
      render(reply.data, count === 0 ? "No results." : count + (count === 1 ? " result." : " results."));
    } finally {
      button.disabled = false;
    }
  }

  return { search: search };
}

// The display text of each result, in the daemon's order: a result with no
// subject reads "(no subject)", and one with no excerpt shows an empty cell.
function recallRows(data) {
  return data.results.map(result => ({
    subject: result.subject ?? "(no subject)",
    excerpt: result.excerpt ?? "",
    eventTime: result.eventTime,
    memoryId: result.memoryId,
    score: result.score,
  }));
}
