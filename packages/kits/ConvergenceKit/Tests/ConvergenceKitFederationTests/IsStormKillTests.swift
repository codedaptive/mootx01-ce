// IsStormKillTests.swift: column projection contract tests (R2) for Projection.isStormKill: whether only the primary key remains after the strip.

import Testing
import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import PersistenceKit

@Suite("Projection.isStormKill")
struct IsStormKillTests {

    @Test("returns true when only PK remains after strip")
    func onlyPKRemainsIsStormKill() {
        // Full-row observer scenario: storage emits {id, score, cache}.
        // After outboundStrip(excluded: ["score", "cache"]) → {id}.
        let stripped: [String: TypedValue] = ["id": .uuid(UUID())]
        #expect(Projection.isStormKill(stripped: stripped, primaryKeyColumn: "id"))
    }

    @Test("returns false when non-PK content remains after strip")
    func nonPKContentIsNotStormKill() {
        // Non-excluded 'body' survived the strip.
        let stripped: [String: TypedValue] = ["id": .uuid(UUID()), "body": .text("hello")]
        #expect(!Projection.isStormKill(stripped: stripped, primaryKeyColumn: "id"))
    }

    @Test("returns true when stripped map is empty")
    func emptyStrippedIsStormKill() {
        #expect(Projection.isStormKill(stripped: [:], primaryKeyColumn: "id"))
    }

    @Test("returns false when PK is absent (non-PK-keyed row)")
    func pkAbsentIsNotStormKill() {
        // PK is not in the stripped map — non-PK values remain.
        let stripped: [String: TypedValue] = ["body": .text("hello")]
        #expect(!Projection.isStormKill(stripped: stripped, primaryKeyColumn: "id"))
    }
}
