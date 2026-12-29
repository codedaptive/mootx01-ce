//! One atoms subset test per v22 bed.

use super::support::run_subset_check;

/// Measures: every oracle selected_source_spans (start, end, kind, speaker) found among
/// intent_atoms(original) against the Python oracle on the debug7 bed, 7 rows.
/// Threshold: every oracle span found in every row, 0 mismatches.
/// Source: Tests/ContextDistillLibTests/Vectors/debug7-intent-span-v22.jsonl;
/// docs/reference/CONTEXTDISTILLLIB_SPEC.md:203 (C-1, I-6; :160 lets v22 fixtures test the shared atom layer).
#[test]
fn atoms_subset_debug7() {
    run_subset_check("debug7");
}

/// Measures: every oracle selected_source_spans (start, end, kind, speaker) found among
/// intent_atoms(original) against the Python oracle on the sample30 bed, 30 rows.
/// Threshold: every oracle span found in every row, 0 mismatches.
/// Source: Tests/ContextDistillLibTests/Vectors/sample30-intent-span-v22.jsonl;
/// docs/reference/CONTEXTDISTILLLIB_SPEC.md:203 (C-1, I-6; :160 lets v22 fixtures test the shared atom layer).
#[test]
fn atoms_subset_sample30() {
    run_subset_check("sample30");
}

/// Measures: every oracle selected_source_spans (start, end, kind, speaker) found among
/// intent_atoms(original) against the Python oracle on the locomo bed, 272 rows.
/// Threshold: every oracle span found in every row, 0 mismatches.
/// Source: Tests/ContextDistillLibTests/Vectors/locomo-intent-span-v22.jsonl;
/// docs/reference/CONTEXTDISTILLLIB_SPEC.md:203 (C-1, I-6; :160 lets v22 fixtures test the shared atom layer).
#[test]
fn atoms_subset_locomo() {
    run_subset_check("locomo");
}

/// Measures: every oracle selected_source_spans (start, end, kind, speaker) found among
/// intent_atoms(original) against the Python oracle on the blind200 bed, 200 rows.
/// Threshold: every oracle span found in every row, 0 mismatches.
/// Source: Tests/ContextDistillLibTests/Vectors/blind200-intent-span-v22.jsonl;
/// docs/reference/CONTEXTDISTILLLIB_SPEC.md:203 (C-1, I-6; :160 lets v22 fixtures test the shared atom layer).
#[test]
fn atoms_subset_blind200() {
    run_subset_check("blind200");
}
