// ConformanceValidationTests.swift
// Shape conformance for the four v22 beds and full-row conformance for the
// v23.2 sample30 and locomo beds.
//
// The shape tests compare canonical JSON (sorted keys, no whitespace) of
// ContextShape.classify(original).asDict() against the oracle vector's "shape"
// field.  Both sides go through JSONSerialization so Foundation's NSNumber
// encoding is consistent.

import Foundation
import Testing
@testable import ContextDistillLib

// MARK: - Shape conformance (509 rows, four beds)

/// Measures: the shape decision (primary, labels, scores, features, confidence_margin) against the
/// Python oracle on the debug7 bed, 7 rows.
/// Threshold: every row equal, 0 mismatches.
/// Source: Tests/ContextDistillLibTests/Vectors/debug7-intent-span-v22.jsonl;
/// docs/reference/CONTEXTDISTILLLIB_SPEC.md:203 (C-1; :160 lets v22 fixtures test the shared shape classifier).
@Test("Shape conformance — debug7 (7 rows)")
func shapeConformance_debug7() throws {
    let rows = loadOracleRows(bed: "debug7")
    for row in rows {
        try assertShapeMatch(row)
    }
}

/// Measures: the shape decision (primary, labels, scores, features, confidence_margin) against the
/// Python oracle on the sample30 bed, 30 rows.
/// Threshold: every row equal, 0 mismatches.
/// Source: Tests/ContextDistillLibTests/Vectors/sample30-intent-span-v22.jsonl;
/// docs/reference/CONTEXTDISTILLLIB_SPEC.md:203 (C-1; :160 lets v22 fixtures test the shared shape classifier).
@Test("Shape conformance — sample30 (30 rows)")
func shapeConformance_sample30() throws {
    let rows = loadOracleRows(bed: "sample30")
    for row in rows {
        try assertShapeMatch(row)
    }
}

/// Measures: the shape decision (primary, labels, scores, features, confidence_margin) against the
/// Python oracle on the locomo bed, 272 rows.
/// Threshold: every row equal, 0 mismatches.
/// Source: Tests/ContextDistillLibTests/Vectors/locomo-intent-span-v22.jsonl;
/// docs/reference/CONTEXTDISTILLLIB_SPEC.md:203 (C-1; :160 lets v22 fixtures test the shared shape classifier).
@Test("Shape conformance — locomo (272 rows)")
func shapeConformance_locomo() throws {
    let rows = loadOracleRows(bed: "locomo")
    for row in rows {
        try assertShapeMatch(row)
    }
}

/// Measures: the shape decision (primary, labels, scores, features, confidence_margin) against the
/// Python oracle on the blind200 bed, 200 rows.
/// Threshold: every row equal, 0 mismatches.
/// Source: Tests/ContextDistillLibTests/Vectors/blind200-intent-span-v22.jsonl;
/// docs/reference/CONTEXTDISTILLLIB_SPEC.md:203 (C-1; :160 lets v22 fixtures test the shared shape classifier).
@Test("Shape conformance — blind200 (200 rows)")
func shapeConformance_blind200() throws {
    let rows = loadOracleRows(bed: "blind200")
    for row in rows {
        try assertShapeMatch(row)
    }
}

// MARK: - Full-row conformance (v23.2 — 302 rows, two beds)

/// Measures: full-row v23.2 attributed output (every field except drawer_id, event_time, original,
/// candidate and enrichment_trailer) against the Python oracle on the sample30 bed, 30 rows.
/// Threshold: every row equal, 0 mismatches.
/// Source: Tests/ContextDistillLibTests/Vectors/sample30-intent-span-v23-attributed.jsonl;
/// docs/reference/CONTEXTDISTILLLIB_SPEC.md:203 (C-1).
@Test("Full-row conformance — v23.2 attributed sample30 (30 rows)")
func fullRowConformance_v23Attributed_sample30() throws {
    let distiller = ContextDistiller(referenceExpansionLimits: ReferenceExpansionLimits(maxBytes: 8_388_608, maxRatio: 64))
    let rows = loadOracleRows(
        bed: "sample30",
        converterSuffix: "intent-span-v23-attributed"
    )
    for row in rows {
        try assertFullRowMatch(
            row,
            distiller: distiller,
            converter: .intentSpanV23Attributed
        )
    }
}

/// Measures: full-row v23.2 attributed output (every field except drawer_id, event_time, original,
/// candidate and enrichment_trailer) against the Python oracle on the locomo bed, 272 rows.
/// Threshold: every row equal, 0 mismatches.
/// Source: Tests/ContextDistillLibTests/Vectors/locomo-intent-span-v23-attributed.jsonl;
/// docs/reference/CONTEXTDISTILLLIB_SPEC.md:203 (C-1).
@Test("Full-row conformance — v23.2 attributed LoCoMo (272 rows)")
func fullRowConformance_v23Attributed_locomo() throws {
    let distiller = ContextDistiller(referenceExpansionLimits: ReferenceExpansionLimits(maxBytes: 8_388_608, maxRatio: 64))
    let rows = loadOracleRows(
        bed: "locomo",
        converterSuffix: "intent-span-v23-attributed"
    )
    for row in rows {
        try assertFullRowMatch(
            row,
            distiller: distiller,
            converter: .intentSpanV23Attributed
        )
    }
}
