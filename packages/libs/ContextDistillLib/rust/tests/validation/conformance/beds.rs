//! One shape conformance test per v22 bed.

use super::support::run_shape_conformance;

/// Measures: the shape decision (primary, labels, scores, features, confidence_margin) against the
/// Python oracle on the debug7 bed, 7 rows.
/// Threshold: every row equal, 0 mismatches.
/// Source: Tests/ContextDistillLibTests/Vectors/debug7-intent-span-v22.jsonl;
/// docs/reference/CONTEXTDISTILLLIB_SPEC.md:203 (C-1; :160 lets v22 fixtures test the shared shape classifier).
#[test]
fn shape_conformance_debug7() {
    run_shape_conformance("debug7");
}

/// Measures: the shape decision (primary, labels, scores, features, confidence_margin) against the
/// Python oracle on the sample30 bed, 30 rows.
/// Threshold: every row equal, 0 mismatches.
/// Source: Tests/ContextDistillLibTests/Vectors/sample30-intent-span-v22.jsonl;
/// docs/reference/CONTEXTDISTILLLIB_SPEC.md:203 (C-1; :160 lets v22 fixtures test the shared shape classifier).
#[test]
fn shape_conformance_sample30() {
    run_shape_conformance("sample30");
}

/// Measures: the shape decision (primary, labels, scores, features, confidence_margin) against the
/// Python oracle on the locomo bed, 272 rows.
/// Threshold: every row equal, 0 mismatches.
/// Source: Tests/ContextDistillLibTests/Vectors/locomo-intent-span-v22.jsonl;
/// docs/reference/CONTEXTDISTILLLIB_SPEC.md:203 (C-1; :160 lets v22 fixtures test the shared shape classifier).
#[test]
fn shape_conformance_locomo() {
    run_shape_conformance("locomo");
}

/// Measures: the shape decision (primary, labels, scores, features, confidence_margin) against the
/// Python oracle on the blind200 bed, 200 rows.
/// Threshold: every row equal, 0 mismatches.
/// Source: Tests/ContextDistillLibTests/Vectors/blind200-intent-span-v22.jsonl;
/// docs/reference/CONTEXTDISTILLLIB_SPEC.md:203 (C-1; :160 lets v22 fixtures test the shared shape classifier).
#[test]
fn shape_conformance_blind200() {
    run_shape_conformance("blind200");
}
