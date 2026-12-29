import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import LocusKit

/// A filter remains one Boolean expression even when its leaves use different
/// storage tiers. Expected sets are hand-authored.
@Suite("P01 filter negation across evaluation tiers", .scratchDirectory)
struct FilterNegationTierTests {
    @Test("bitmap, structure and content predicates preserve their Boolean truth tables")
    func crossTierTruthTables() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let store = try await DrawerStore(storage: storage, now: TestInstant.now)
        func row(_ id: String, _ content: String, confirmed: Bool = false, parent: String = "engineering") -> Drawer {
            Drawer(id: id, content: content, parentNodeId: parent, addedBy: "p01-tests",
                   filedAt: Date(timeIntervalSince1970: 1_700_000_000), embeddingModelID: "test",
                   provenance: confirmed ? 1 << 18 : 0)
        }
        let rows = [
            row("u-alpha", "alpha"), row("u-blocked", "blocked"),
            row("c-alpha", "alpha", confirmed: true), row("c-blocked", "blocked", confirmed: true),
            row("private", "alpha", parent: "private"),
        ]
        let names: [String: (wing: String, room: String)] = [
            "engineering": ("Engineering", "notes"), "private": ("Private", "notes"),
        ]
        let cases: [(String, LocusKit.Filter, Set<String>)] = [
            ("bitmap NOT", .not(.unconfirmed), ["c-alpha", "c-blocked"]),
            ("content NOT", .not(.contentMatches("blocked")), ["u-alpha", "c-alpha", "private"]),
            ("structural NOT", .not(.inWing("Engineering")), ["private"]),
            ("mixed AND", .all([.unconfirmed, .inWing("Engineering"), .not(.contentMatches("blocked"))]), ["u-alpha"]),
            ("mixed OR", .any([.unconfirmed, .contentMatches("alpha")]), ["u-alpha", "u-blocked", "c-alpha", "private"]),
            ("NOT mixed AND", .not(.all([.unconfirmed, .contentMatches("blocked")])), ["u-alpha", "c-alpha", "c-blocked", "private"]),
            ("NOT mixed OR", .not(.any([.unconfirmed, .contentMatches("alpha")])), ["c-blocked"]),
            ("double content NOT", .not(.not(.contentMatches("blocked"))), ["u-blocked", "c-blocked"]),
        ]
        for (name, filter, expected) in cases {
            let result = try await BitmapEvaluator.evaluate(
                frame: RecallFrame(filterChain: [filter]), drawers: rows, store: store, nodeNames: names)
            #expect(Set(result.map(\.id)) == expected, "\(name) must preserve the complete expression across tiers")
        }
    }
}
