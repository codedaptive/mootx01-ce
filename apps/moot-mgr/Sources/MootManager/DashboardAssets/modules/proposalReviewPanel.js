// modules/proposalReviewPanel.js: the Daemon lane view's Proposal review panel
// (MOOT_MGR SPEC §17 feature 14, §17.3). gen_static_assets.sh and rust/build.rs
// compose it into the served /app.js after reviewListPanel.js, in the order
// app.parts lists; app.js calls proposalReviewPanel($, laneCall(...)) and wires
// its buttons.
//
// The list is GET /api/lane/proposals (the proposed tunnels of every kind); each
// decision is one POST /api/lane/proposals/review with accept or reject.
function proposalReviewPanel($, call) {
  return reviewListPanel($, call, {
    listPath: "/api/lane/proposals",
    reviewPath: "/api/lane/proposals/review",
    rowsOf: data => data.edges,
    idOf: edge => edge.tunnelId,
    cellsOf: proposalCells,
    noteOf: proposalListNote,
    approve: "accept",
    reject: "reject",
    ids: {
      list: "#proposalReviewList tbody", table: "#proposalReviewList", result: "#proposalReviewResult",
      note: "#proposalReviewNote", refresh: "#proposalReviewRefresh",
    },
  });
}

// One proposed tunnel's cells: its kind and its two endpoints, "-" for a
// missing one.
function proposalCells(edge) {
  return [edge.kind, edge.fromId ?? "-", edge.toId ?? "-"];
}

// moot-mgr marks the list partial (complete false) when it reaches moot-mgr's
// limit of 500.
function proposalListNote(data) {
  return data.complete ? "" : "This list is partial: more connections may await review than the daemon returned.";
}
