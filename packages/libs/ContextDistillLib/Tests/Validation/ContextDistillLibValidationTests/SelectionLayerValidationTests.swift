// SelectionLayerValidationTests.swift
// Oracle-vector conformance tests for the intent-span selection layer.
//
// Asserts on all 509 rows across four beds:
//   1. compact_core       — string equality with oracle
//   2. selected_source_spans — per-span JSON equality (all fields: atom_id, start,
//      end, kind, speaker, dependencies, hard_required, start_utf8_byte, end_utf8_byte)
//   3. selection_details  — JSON equality with trailer_projection removed from
//      both the oracle and the Swift output before comparison (v22 beds only;
//      see stripTrailerProjection for where it is compared)
//
// Test runner: `make test-one DIR=packages/libs/ContextDistillLib GROUP=validation`.

import Testing
@testable import ContextDistillLib
import Foundation

// MARK: - Per-bed conformance tests

/// Measures: Part 4 selection (compact_core, selected_source_spans, and selection_details without
/// trailer_projection) against the Python oracle on the debug7 bed, 7 rows.
/// Threshold: every row equal, 0 mismatches.
/// Source: Tests/ContextDistillLibTests/Vectors/debug7-intent-span-v22.jsonl;
/// docs/reference/CONTEXTDISTILLLIB_SPEC.md:203 (C-1; :160 lets v22 fixtures test the shared selection).
@Test("Part 4 selection conformance — debug7 (7 rows)")
func selectionConformance_debug7() throws {
    let rows = loadOracleRows(bed: "debug7")
    for row in rows {
        try assertSelectionConformance(row)
    }
}

/// Measures: Part 4 selection (compact_core, selected_source_spans, and selection_details without
/// trailer_projection) against the Python oracle on the sample30 bed, 30 rows.
/// Threshold: every row equal, 0 mismatches.
/// Source: Tests/ContextDistillLibTests/Vectors/sample30-intent-span-v22.jsonl;
/// docs/reference/CONTEXTDISTILLLIB_SPEC.md:203 (C-1; :160 lets v22 fixtures test the shared selection).
@Test("Part 4 selection conformance — sample30 (30 rows)")
func selectionConformance_sample30() throws {
    let rows = loadOracleRows(bed: "sample30")
    for row in rows {
        try assertSelectionConformance(row)
    }
}

/// Measures: Part 4 selection (compact_core, selected_source_spans, and selection_details without
/// trailer_projection) against the Python oracle on the locomo bed, 272 rows.
/// Threshold: every row equal, 0 mismatches.
/// Source: Tests/ContextDistillLibTests/Vectors/locomo-intent-span-v22.jsonl;
/// docs/reference/CONTEXTDISTILLLIB_SPEC.md:203 (C-1; :160 lets v22 fixtures test the shared selection).
@Test("Part 4 selection conformance — locomo (272 rows)")
func selectionConformance_locomo() throws {
    let rows = loadOracleRows(bed: "locomo")
    for row in rows {
        try assertSelectionConformance(row)
    }
}

/// Measures: Part 4 selection (compact_core, selected_source_spans, and selection_details without
/// trailer_projection) against the Python oracle on the blind200 bed, 200 rows.
/// Threshold: every row equal, 0 mismatches.
/// Source: Tests/ContextDistillLibTests/Vectors/blind200-intent-span-v22.jsonl;
/// docs/reference/CONTEXTDISTILLLIB_SPEC.md:203 (C-1; :160 lets v22 fixtures test the shared selection).
@Test("Part 4 selection conformance — blind200 (200 rows)")
func selectionConformance_blind200() throws {
    let rows = loadOracleRows(bed: "blind200")
    for row in rows {
        try assertSelectionConformance(row)
    }
}
