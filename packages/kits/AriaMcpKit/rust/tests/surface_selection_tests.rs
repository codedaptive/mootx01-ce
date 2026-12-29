//! Selected-surface regressions.
//!
//! These tests prove the v2 catalog, admission, frozen policy, typed
//! MonitoringControl read seam, and independent v2 envelope.
//!
//! The tests live in `surface_selection_tests/`; `support.rs` holds the fixture
//! vector lookup, the JSON-schema conformance walk, the released output schema
//! read from `tools/list`, the propose contract check and the ISO 8601 renderer.
//! The hunt and propose helpers come from `contradictions_support.rs`.

#[path = "contradictions_support.rs"]
mod contradictions_support;
mod support;
mod utc_date_time;
mod catalog_admission;
mod fixture_snapshot;
mod recall_recipes;
mod json_import;
mod vault_lifecycle;
mod contradiction_hunt;
mod knowledge_journal;
mod monitoring;
mod typed_memory;
mod synthesis_ranking;
mod review_tunnel;
mod cognition_catalog;
mod estate_diagnostics;
mod memory_list;
mod propose_envelope;
mod propose_stale;
mod dream_admission;
mod dream_associations;
mod near_epoch;
