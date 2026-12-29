// Full-row oracle comparison helpers for the conformance tests, compiled into both
// test targets: the validation target reaches this file through its symlink
// Tests/Validation/ContextDistillLibValidationTests/TestSupport+SharedConformance.swift,
// so it may use only names both targets define (OracleRow, JSONError, and the
// library's own types).

import Foundation
import Testing
@testable import ContextDistillLib

// MARK: - Helpers

/// Fields excluded from the full-row conformance comparison.
/// These are record-identity or input fields, not converter output.
let rowExcludedKeys: Set<String> = [
    "drawer_id", "event_time", "original", "candidate", "enrichment_trailer"
]

/// Strips excluded keys from `dict` and serialises the remainder as canonical JSON.
func canonicalOutputJSON(_ dict: [String: Any]) throws -> String {
    var filtered = dict
    for key in rowExcludedKeys { filtered.removeValue(forKey: key) }
    let data = try JSONSerialization.data(withJSONObject: filtered, options: [.sortedKeys])
    guard let str = String(data: data, encoding: .utf8) else {
        throw JSONError.encoding
    }
    return str
}

/// Asserts that the ContextDistiller output for `row` matches the oracle row's
/// expected output fields under canonical-JSON comparison.
func assertFullRowMatch(
    _ row: OracleRow,
    distiller: ContextDistiller,
    converter: ContextDistillConverter
) throws {
    let input = DistillationInput(original: row.original,
                                  enrichmentTrailer: row.enrichmentTrailer)
    let result = distiller.distill(input, converter: converter)

    let portDict = result.asDict()
    let oracleDict = row.rawJSON

    let portJSON   = try canonicalOutputJSON(portDict)
    let oracleJSON = try canonicalOutputJSON(oracleDict)

    #expect(
        portJSON == oracleJSON,
        "Full-row mismatch for drawer \(row.drawerID)"
    )
}
