// composed_recall_verbs.rs
//
// The handle-scoped composed-recall verbs (`composed_recall_verbs.rs`) against
// the shared fixture ../Tests/Conformance/composed_recall_vectors.json, case
// for case with the Swift twin `ComposedRecallVerbTests.swift`.
//
// The estate: every fixture drawer is captured once into its wing and room
// (so the node tree resolves its placement) and re-filed under its fixed id,
// event time and lineage; the temporary capture is expunged, and a drawer the
// fixture marks superseded is moved there by the supersede transition.
// Tunnels are written straight to the store (the tombstoned one first, so the
// one-parent-per-child check, which ignores tombstoned rows, admits the
// child's live parent edge). The fixture model is the estate's active encoder
// model; span rows are written to a standalone vector store under it; a fixed
// query encoder returns the fixture's query vector, so no model runs. BM25
// reads the estate's attached CorpusKit engine, which indexed every drawer
// under its fixed id.
//
// The fixture's decoded shape is in `fixture.rs` and the estate seeding in
// `support.rs`; together they pass 300 lines, so they are two setup files.

mod fixture;
mod graph_reads;
mod revisions_hydrate;
mod scores;
mod support;
