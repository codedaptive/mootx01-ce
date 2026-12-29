// OutboundStripTests.swift: column projection contract tests (R2) for Projection.outboundStrip: pure strip semantics.

import Testing
import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import PersistenceKit

@Suite("Projection.outboundStrip")
struct OutboundStripTests {

    @Test("strips listed columns from values")
    func stripsExcludedColumns() {
        let id = UUID()
        let values: [String: TypedValue] = [
            "id":    .uuid(id),
            "score": .float(0.9),
            "label": .text("hello"),
            "cache": .text("cached"),
        ]
        let result = Projection.outboundStrip(values: values, excluded: ["score", "cache"])
        #expect(result["id"] != nil)
        #expect(result["label"] != nil)
        #expect(result["score"] == nil)
        #expect(result["cache"] == nil)
    }

    @Test("empty excluded set returns values unchanged")
    func emptyExcludedReturnsOriginal() {
        let values: [String: TypedValue] = ["id": .uuid(UUID()), "body": .text("x")]
        let result = Projection.outboundStrip(values: values, excluded: [])
        #expect(result.count == values.count)
        #expect(result["body"] != nil)
    }

    @Test("absent excluded keys are silently ignored")
    func absentExcludedKeysIgnored() {
        let values: [String: TypedValue] = ["id": .uuid(UUID())]
        let result = Projection.outboundStrip(values: values, excluded: ["nonexistent"])
        #expect(result.count == 1)
        #expect(result["id"] != nil)
    }

    @Test("all columns stripped yields empty map")
    func allColumnsStripped() {
        let values: [String: TypedValue] = ["score": .float(0.8), "cache": .text("x")]
        let result = Projection.outboundStrip(values: values, excluded: ["score", "cache"])
        #expect(result.isEmpty)
    }
}
