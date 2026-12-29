// AtomLayerValidationTests.swift
// Intent atom layer conformance over the four v22 beds.
//
//   OracleConformance — 509-row test: every oracle row's selected_source_spans
//     must appear as atoms in intentAtoms(source).

import Testing
import Foundation
@testable import ContextDistillLib

// MARK: - Oracle conformance (509 rows across 4 beds)

@Suite("OracleConformance")
struct OracleConformanceTests {
    // MARK: debug7 (7 rows)

    /// Measures: every oracle selected_source_spans (start, end, kind, speaker) found among
    /// intentAtoms(original) against the Python oracle on the debug7 bed, 7 rows.
    /// Threshold: every oracle span found in every row, 0 mismatches.
    /// Source: Tests/ContextDistillLibTests/Vectors/debug7-intent-span-v22.jsonl;
    /// docs/reference/CONTEXTDISTILLLIB_SPEC.md:203 (C-1, I-6; :160 lets v22 fixtures test the shared atom layer).
    @Test func debug7Conformance() throws {
        try checkBed("debug7")
    }

    // MARK: sample30 (30 rows)

    /// Measures: every oracle selected_source_spans (start, end, kind, speaker) found among
    /// intentAtoms(original) against the Python oracle on the sample30 bed, 30 rows.
    /// Threshold: every oracle span found in every row, 0 mismatches.
    /// Source: Tests/ContextDistillLibTests/Vectors/sample30-intent-span-v22.jsonl;
    /// docs/reference/CONTEXTDISTILLLIB_SPEC.md:203 (C-1, I-6; :160 lets v22 fixtures test the shared atom layer).
    @Test func sample30Conformance() throws {
        try checkBed("sample30")
    }

    // MARK: locomo (272 rows)

    /// Measures: every oracle selected_source_spans (start, end, kind, speaker) found among
    /// intentAtoms(original) against the Python oracle on the locomo bed, 272 rows.
    /// Threshold: every oracle span found in every row, 0 mismatches.
    /// Source: Tests/ContextDistillLibTests/Vectors/locomo-intent-span-v22.jsonl;
    /// docs/reference/CONTEXTDISTILLLIB_SPEC.md:203 (C-1, I-6; :160 lets v22 fixtures test the shared atom layer).
    @Test func locomoConformance() throws {
        try checkBed("locomo")
    }

    // MARK: blind200 (200 rows)

    /// Measures: every oracle selected_source_spans (start, end, kind, speaker) found among
    /// intentAtoms(original) against the Python oracle on the blind200 bed, 200 rows.
    /// Threshold: every oracle span found in every row, 0 mismatches.
    /// Source: Tests/ContextDistillLibTests/Vectors/blind200-intent-span-v22.jsonl;
    /// docs/reference/CONTEXTDISTILLLIB_SPEC.md:203 (C-1, I-6; :160 lets v22 fixtures test the shared atom layer).
    @Test func blind200Conformance() throws {
        try checkBed("blind200")
    }
}
