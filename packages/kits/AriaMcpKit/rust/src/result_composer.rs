//! `result_composer.rs`
//!
//! The one shared result composer for every ARIA MCP return shape
//! (`docs/reference/ARIA_MCP_SPEC.md` §8, composer invariant). Tools supply typed result
//! data — `CandidateRowData`, `ControlSignals`, surface-specific records —
//! and never rendered text; this module is the only code path that renders
//! text payloads and builds structuredContent JSON, so text/structured parity
//! holds by construction and a new retrieval technique cannot emit an
//! off-contract payload.
//!
//! ## Shape coverage (`docs/reference/ARIA_MCP_INTERFACE.md` §11)
//!
//! - S2 — unranked memory rows (§11.5): `render_s2_listing`, `render_s2_batch_get`
//! - S3 — full record hydration (§11.6): `render_s3_record`
//! - S4 — fact rows (§11.7): `render_s4_fact_search`, `render_s4_fact_timeline`
//! - S5 — graph-edge rows (§11.8): `render_s5_edges`
//! - S6 — tabular rows (§11.9): `render_s6_query`, `render_s6_stats`
//! - Synthesis — grounded synthesis document (§11.4): `render_synthesis`
//! - Vague — two-tier vague recall (§11.2): `render_vague_recall`
//! - Distilled — distilled recall with continuation lines (§11.2): `render_distilled_recall`
//! - Federated — per-estate sections (§11.2): `render_federated_recall`
//! - Empty — zero-count header with optional hint (§11.1 rule 7):
//!   `render_empty_s2_listing`
//!
//! ## Normalization rules (§11.1)
//!
//! `normalize_value` applies to S1/S2/S5 AND S4 field values:
//!   - embedded newlines → single space
//!   - whitespace runs → one space (trim leading/trailing)
//!   - literal U+00B7 middle-dot → `-`
//!
//! S4 rows are normalised so one fact can never split a row and an
//! embedded separator can never add ghost columns.
//! S6 values are EXEMPT from normalization — they use the S6 quoter.
//! The separator is ` · ` (space U+00B7 space); never occurs in S1/S2/S5/S4
//! values after normalization.
//!
//! ## Absent-field contract (fixed columns)
//!
//! S1 and S2 have FIXED column counts. An absent optional renders as
//! `-` occupying its whole column. A bestSpan byte-identical to subject
//! (after normalization) also renders `-`. An absent sscFacts renders `-`.
//!
//! ## Structured content parity invariant (§8.9)
//!
//! - One entry per rendered text row, same order, same cap.
//! - An optional field is ABSENT from the structured row when its text
//!   column renders the placeholder (`-`) — never null, never empty-string.
//! - Score absent on S2 surfaces.
//!
//! ## Swift twin
//!
//! `ResultComposer.swift` — same functions, same fixture file,
//! byte-identical outputs proven by `ComposerConformanceTests` ∥
//! `composer_conformance.rs` over `Tests/Conformance/composer_fixtures.json`.
//!
//! ## Layout
//!
//! All functions are free functions; there is no struct and no instance
//! state. One item per file under `result_composer/` (the separator and the
//! three subject-slot markers share `row_markers.rs`); this file declares them
//! and re-exports each public item at its `crate::result_composer::` path. It
//! runs past 150 lines only because it is the module doc plus that declaration
//! and re-export list.

mod batch_get_entry;
mod candidate_from_drawer;
mod candidate_row_data;
mod candidate_row_data_new;
mod composed_result;
mod control_lines;
mod control_signals;
mod degraded_line;
mod edge_row;
mod fact_search_row;
mod fact_timeline_row;
mod federated_section;
mod format_float;
mod full_record_data;
mod full_record_tunnel;
mod iso8601_flex;
mod iso8601_utc;
mod normalize_value;
mod normalized_best_span;
mod normalized_subject;
mod render_cap_line;
mod render_distilled_recall;
mod render_empty_s2_listing;
mod render_federated_recall;
mod render_s1_row;
mod render_s2_batch_get;
mod render_s2_listing;
mod render_s2_row;
mod render_s2_row_unhydrated;
mod render_s3_record;
mod render_s4_fact_search;
mod render_s4_fact_timeline;
mod render_s5_edges;
mod render_s6_query;
mod render_s6_stats;
mod render_synthesis;
mod render_vague_recall;
mod row_markers;
mod s6_encode_cell;
mod s6_quote_if_needed;
mod ssc_text;
mod structured_capabilities;
mod structured_row_object;
mod synthesis_data;
mod tabular_cell_value;
mod tabular_column_stats;
mod tabular_query_data;
mod tabular_stats_data;
mod temporal_capability;
mod truncate_first_sentence;

pub use batch_get_entry::BatchGetEntry;
pub use candidate_from_drawer::candidate_from_drawer;
pub use candidate_row_data::CandidateRowData;
pub use composed_result::ComposedResult;
pub use control_lines::control_lines;
pub use control_signals::ControlSignals;
pub use degraded_line::degraded_line;
pub use edge_row::EdgeRow;
pub use fact_search_row::FactSearchRow;
pub use fact_timeline_row::FactTimelineRow;
pub use federated_section::FederatedSection;
pub(crate) use format_float::format_float;
pub use full_record_data::FullRecordData;
pub use full_record_tunnel::FullRecordTunnel;
pub use iso8601_flex::iso8601_flex;
pub use iso8601_utc::iso8601_utc;
pub use normalize_value::normalize_value;
pub use render_cap_line::render_cap_line;
pub use render_distilled_recall::render_distilled_recall;
pub use render_empty_s2_listing::render_empty_s2_listing;
pub use render_federated_recall::render_federated_recall;
pub use render_s1_row::render_s1_row;
pub use render_s2_batch_get::render_s2_batch_get;
pub use render_s2_listing::render_s2_listing;
pub use render_s2_row::render_s2_row;
pub use render_s2_row_unhydrated::render_s2_row_unhydrated;
pub use render_s3_record::render_s3_record;
pub use render_s4_fact_search::render_s4_fact_search;
pub use render_s4_fact_timeline::render_s4_fact_timeline;
pub use render_s5_edges::render_s5_edges;
pub use render_s6_query::render_s6_query;
pub use render_s6_stats::render_s6_stats;
pub use render_synthesis::render_synthesis;
pub use render_vague_recall::render_vague_recall;
pub use row_markers::{NO_SUBJECT_MARKER, RESTRICTED_MARKER, SECRET_MARKER, SEP};
pub use s6_encode_cell::s6_encode_cell;
pub use s6_quote_if_needed::s6_quote_if_needed;
pub use structured_capabilities::structured_capabilities;
pub use structured_row_object::structured_row_object;
pub use synthesis_data::SynthesisData;
pub use tabular_cell_value::TabularCellValue;
pub use tabular_column_stats::TabularColumnStats;
pub use tabular_query_data::TabularQueryData;
pub use tabular_stats_data::TabularStatsData;
pub use temporal_capability::TemporalCapability;
pub use truncate_first_sentence::truncate_first_sentence;
