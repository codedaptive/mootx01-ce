//! One full-row conformance test per v23.2 bed.

use super::support::run_v23_full_row_conformance;

/// Measures: full-row v23.2 attributed output (every field except drawer_id, event_time, original,
/// candidate and enrichment_trailer) against the Python oracle on the sample30 bed, 30 rows.
/// Threshold: every row equal, 0 mismatches.
/// Source: Tests/ContextDistillLibTests/Vectors/sample30-intent-span-v23-attributed.jsonl;
/// docs/reference/CONTEXTDISTILLLIB_SPEC.md:203 (C-1).
#[test]
fn v23_attributed_full_row_conformance_sample30() {
    run_v23_full_row_conformance("sample30");
}

/// Measures: full-row v23.2 attributed output (every field except drawer_id, event_time, original,
/// candidate and enrichment_trailer) against the Python oracle on the locomo bed, 272 rows.
/// Threshold: every row equal, 0 mismatches.
/// Source: Tests/ContextDistillLibTests/Vectors/locomo-intent-span-v23-attributed.jsonl;
/// docs/reference/CONTEXTDISTILLLIB_SPEC.md:203 (C-1).
#[test]
fn v23_attributed_full_row_conformance_locomo() {
    run_v23_full_row_conformance("locomo");
}
