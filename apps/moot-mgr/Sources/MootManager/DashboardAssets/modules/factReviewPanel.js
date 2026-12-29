// modules/factReviewPanel.js: the Daemon lane view's Fact review panel (MOOT_MGR
// SPEC §17 feature 13, §17.3). gen_static_assets.sh and rust/build.rs compose it
// into the served /app.js after reviewListPanel.js, in the order app.parts lists;
// app.js calls factReviewPanel($, laneCall(...)) and wires its buttons.
//
// The list is GET /api/lane/facts (the facts awaiting review); each decision is
// one POST /api/lane/facts/review with accept or decline.
function factReviewPanel($, call) {
  return reviewListPanel($, call, {
    listPath: "/api/lane/facts",
    reviewPath: "/api/lane/facts/review",
    rowsOf: data => data.facts,
    idOf: fact => fact.factId,
    cellsOf: factCells,
    noteOf: factListNote,
    approve: "accept",
    reject: "decline",
    ids: {
      list: "#factReviewList tbody", table: "#factReviewList", result: "#factReviewResult",
      note: "#factReviewNote", refresh: "#factReviewRefresh",
    },
  });
}

// One fact's cells: subject, predicate and object.
function factCells(fact) {
  return [fact.subject, fact.predicate, fact.object];
}

// moot-mgr marks the list partial (complete false) when it reaches moot-mgr's
// limit of 500, or when the daemon sends enumerationComplete false.
function factListNote(data) {
  return data.complete ? "" : "This list is partial: more facts may await review than the daemon returned.";
}
