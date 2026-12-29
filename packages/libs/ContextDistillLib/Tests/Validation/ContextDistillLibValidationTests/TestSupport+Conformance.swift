// Shape oracle comparison helper for the conformance validation tests. The full-row
// helpers come from TestSupport+SharedConformance.swift, a symlink to the unit
// target's TestSupport+Conformance.swift.

import Foundation
import Testing
@testable import ContextDistillLib

// MARK: - Helpers

/// Asserts that classifying `row.original` produces a shape equal to `row.shape`
/// under canonical-JSON comparison.  A mismatch prints the drawer_id for triage.
func assertShapeMatch(_ row: OracleRow) throws {
    let actual = ContextShape.classify(row.original)
    let actualStr  = try canonicalJSON(actual.asDict())
    let expectedStr = try canonicalJSON(row.shape)
    #expect(
        actualStr == expectedStr,
        "Shape mismatch for drawer \(row.drawerID):\n  expected: \(expectedStr)\n  actual:   \(actualStr)"
    )
}
