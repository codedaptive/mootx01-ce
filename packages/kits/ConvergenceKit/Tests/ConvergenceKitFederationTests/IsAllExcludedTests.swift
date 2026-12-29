// IsAllExcludedTests.swift: column projection contract tests (R2) for Projection.isAllExcluded: predicate semantics.

import Testing
import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import PersistenceKit

@Suite("Projection.isAllExcluded")
struct IsAllExcludedTests {

    @Test("returns true when every key is excluded")
    func allExcludedReturnsTrue() {
        let values: [String: TypedValue] = ["score": .float(0.8), "cache": .text("x")]
        #expect(Projection.isAllExcluded(values: values, excluded: ["score", "cache"]))
    }

    @Test("returns false when some keys are not excluded")
    func partialExclusionReturnsFalse() {
        let values: [String: TypedValue] = ["id": .uuid(UUID()), "score": .float(0.8)]
        #expect(!Projection.isAllExcluded(values: values, excluded: ["score"]))
    }

    @Test("returns false when excluded set is empty")
    func emptyExcludedReturnsFalse() {
        let values: [String: TypedValue] = ["score": .float(0.8)]
        #expect(!Projection.isAllExcluded(values: values, excluded: []))
    }

    @Test("returns false when values map is empty")
    func emptyValuesReturnsFalse() {
        #expect(!Projection.isAllExcluded(values: [:], excluded: ["score"]))
    }

    @Test("returns true even when excluded set is a superset of values")
    func supersetExcludedReturnsTrue() {
        let values: [String: TypedValue] = ["score": .float(0.8)]
        #expect(Projection.isAllExcluded(values: values, excluded: ["score", "cache", "derived"]))
    }
}
