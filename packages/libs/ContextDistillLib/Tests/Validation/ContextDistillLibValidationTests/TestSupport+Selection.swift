// Selection-layer oracle comparison helpers for the selection validation tests.

import Testing
@testable import ContextDistillLib
import Foundation

// MARK: - Helpers

/// Removes `trailer_projection` from a selection_details dict (in place on a copy).
///
/// Used only for the v22 beds in this file. `trailer_projection` is not dropped
/// from the comparison on v23.2: the 309 v23.2 rows compare it in
/// ConformanceTests.swift (debug7) and ConformanceValidationTests.swift
/// (sample30 and locomo), which removes only the top-level identity keys, and in
/// Rust's `v23_attributed_full_row_conformance_*` on the same three beds (debug7 in
/// rust/tests/v23_attributed_conformance/full_row.rs, sample30 and locomo in
/// rust/tests/validation/v23_attributed_conformance/beds.rs). blind200 has v22 rows only,
/// so no v23.2 suite covers it.
func stripTrailerProjection(_ d: [String: Any]) -> [String: Any] {
    var copy = d
    copy.removeValue(forKey: "trailer_projection")
    return copy
}

/// Canonical JSON string for an arbitrary Foundation-compatible value.
///
/// Uses `.sortedKeys` so dict insertion order doesn't affect comparison.
func canonicalJSONAny(_ value: Any) throws -> String {
    let data = try JSONSerialization.data(withJSONObject: value, options: [.sortedKeys])
    guard let str = String(data: data, encoding: .utf8) else {
        throw JSONTestError.encoding
    }
    return str
}

enum JSONTestError: Error { case encoding }

/// Asserts the three selection outputs (compact_core, selected_source_spans,
/// selection_details) for a single oracle row.
func assertSelectionConformance(_ row: OracleRow) throws {
    let source = row.original
    guard let trailer = row.rawJSON["enrichment_trailer"] as? String else {
        Issue.record("Missing enrichment_trailer for drawer \(row.drawerID)")
        return
    }
    let result = intentSpan(source, trailer: trailer)

    // --- 1. compact_core ---
    let expectedCore = (row.rawJSON["compact_core"] as? String) ?? ""
    #expect(
        result.core == expectedCore,
        "compact_core mismatch for drawer \(row.drawerID):\n  expected: \(expectedCore.prefix(120))\n  actual:   \(result.core.prefix(120))"
    )

    // --- 2. selected_source_spans ---
    guard let expectedSpans = row.rawJSON["selected_source_spans"] as? [[String: Any]] else {
        Issue.record("Missing selected_source_spans for drawer \(row.drawerID)")
        return
    }
    let actualSpansJSON = try canonicalJSONAny(result.selectedSpans)
    let expectedSpansJSON = try canonicalJSONAny(expectedSpans)
    #expect(
        actualSpansJSON == expectedSpansJSON,
        "selected_source_spans mismatch for drawer \(row.drawerID):\n  expected: \(expectedSpansJSON.prefix(200))\n  actual:   \(actualSpansJSON.prefix(200))"
    )

    // --- 3. selection_details (trailer_projection excluded on v22; see stripTrailerProjection) ---
    guard let expectedDetails = row.rawJSON["selection_details"] as? [String: Any] else {
        Issue.record("Missing selection_details for drawer \(row.drawerID)")
        return
    }
    let actualDetailsJSON = try canonicalJSONAny(stripTrailerProjection(result.selectionDetails))
    let expectedDetailsJSON = try canonicalJSONAny(stripTrailerProjection(expectedDetails))
    #expect(
        actualDetailsJSON == expectedDetailsJSON,
        "selection_details mismatch for drawer \(row.drawerID):\n  expected: \(expectedDetailsJSON.prefix(300))\n  actual:   \(actualDetailsJSON.prefix(300))"
    )
}
