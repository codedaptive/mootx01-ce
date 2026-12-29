// modules/contradictionsPanel.js: the Daemon lane view's Contradictions panel
// (MOOT_MGR SPEC §17 feature 12, §17.3). gen_static_assets.sh and rust/build.rs
// compose it into the served /app.js, in the order app.parts lists; app.js calls
// contradictionsPanel($, laneCall(...)) and wires refresh to #contradictionsRefresh.
//
// It reads GET /api/lane/contradictions only when the button is pressed. The
// four counts are the read's own, each under its own name (§17.2): the panel
// adds no count. The daemon's strings reach the page through textContent only.
function contradictionsPanel($, call) {
  function textRow(texts) {
    const row = document.createElement("tr");
    for (const text of texts) {
      const td = document.createElement("td");
      td.textContent = text;
      row.appendChild(td);
    }
    return row;
  }

  function countLine([name, value]) {
    const item = document.createElement("li");
    item.textContent = name + ": " + value;
    return item;
  }

  // A failed refresh clears every row and count so no earlier listing reads
  // as current.
  function render(summary, status) {
    $("#contradictionTunnels tbody").replaceChildren(...summary.tunnels.map(textRow));
    $("#contradictionTunnels").hidden = summary.tunnels.length === 0;
    $("#contradictionFacts tbody").replaceChildren(...summary.facts.map(textRow));
    $("#contradictionFacts").hidden = summary.facts.length === 0;
    $("#contradictionCounts").replaceChildren(...summary.counts.map(countLine));
    $("#contradictionsResult").textContent = status;
  }

  async function refresh() {
    const button = $("#contradictionsRefresh");
    button.disabled = true;
    $("#contradictionsResult").textContent = "Contacting moot-mgr…";
    try {
      const reply = await call.get("/api/lane/contradictions");
      if (!reply.ok) return render({ tunnels: [], facts: [], counts: [] }, reply.text);
      const summary = contradictionSummary(reply.data);
      const empty = summary.tunnels.length === 0 && summary.facts.length === 0;
      render(summary, empty ? "The daemon found no contradictions." : "");
    } finally {
      button.disabled = false;
    }
  }

  return { refresh: refresh };
}

// The display text of one contradictions read: each edge as id, lifecycle and
// its two endpoints ("-" for a missing one), each fact group as subject,
// predicate and its objects joined, and the read's four counts by name.
function contradictionSummary(data) {
  return {
    tunnels: data.tunnels.map(t => [t.id, t.lifecycle, t.sourceDrawerId ?? "-", t.targetDrawerId ?? "-"]),
    facts: data.conflictingFacts.map(f => [f.subject, f.predicate, f.objects.join(", ")]),
    counts: [
      "totalContradictionCount", "totalConflictingFactGroupCount",
      "withheldContradictionCount", "withheldConflictingFactGroupCount",
    ].map(name => [name, data[name]]),
  };
}
