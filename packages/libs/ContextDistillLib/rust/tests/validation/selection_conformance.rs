//! Selection conformance tests for intent_span_selection.
//!
//! For every oracle row (509 rows across four beds) the Rust
//! `intent_span_selection` function must produce:
//!
//! 1. `selected_source_spans` — exact field-by-field match with the oracle.
//! 2. `selection_details` — exact match excluding the `trailer_projection`
//!    key on the v22 beds (see EXCLUDED_DETAIL_KEYS). `trailer_projection` is
//!    compared on the 309 v23.2 rows by v23_attributed_full_row_conformance_debug7
//!    in rust/tests/v23_attributed_conformance/full_row.rs and by
//!    v23_attributed_full_row_conformance_sample30 and v23_attributed_full_row_conformance_locomo
//!    in rust/tests/validation/v23_attributed_conformance/beds.rs. blind200 has v22 rows only.
//! 3. `compact_core` — exact string match with the oracle.
//!
//! The test passes `applied_trailer_bytes` derived from the oracle row's
//! `applied_enrichment_trailer` field, which is the already-projected trailer
//! whose byte length drives the budget computation.

mod support;

mod beds;
