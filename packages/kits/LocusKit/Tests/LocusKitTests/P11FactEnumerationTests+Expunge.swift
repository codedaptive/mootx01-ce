// P11FactEnumerationTests+Expunge.swift
// The expunge test of P11FactEnumerationTests: canonical payloads purged
// within the sensitivity gate.

import CryptoKit
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes
import Testing
@testable import LocusKit

extension P11FactEnumerationTests {

    @Test("expunge purges accepted canonical payloads and preserves a sibling skipped above the unlock")
    func expungeScrubsCanonicalRowsWithinTheGate() async throws {
        let seeded = try await seedEstate()
        let oldID = try #require(seeded.sourceIDs["work-superseded"])
        let currentID = try #require(seeded.sourceIDs["work-current"])
        // The current sibling is .elevated, above the caller's .normal unlock:
        // skipped and counted, never named (LOCUSKIT_SPEC § B-8c).
        let outcome = try await seeded.estate.expunge(rowID: oldID, reason: "P11 canonical scrub",
            confirmation: true, sensitivityCeiling: .normal, now: Date(timeIntervalSince1970: 1_800_000_200))
        #expect(outcome.skippedAboveUnlock == 1)
        #expect(outcome.refusedSiblingIDs.isEmpty)
        #expect(!outcome.scrubbedIDs.contains(currentID))

        let values = try await FactCanonicalValueStore.values(factIDs: [
            "p11-work-superseded", "p11-work-superseded-role", "p11-work-current", "p11-work-current-role",
        ], rowStore: seeded.estate.store.storage.rowStore)
        #expect(values["p11-work-superseded"] == nil)
        #expect(values["p11-work-superseded-role"] == nil)
        #expect(values["p11-work-current"] != nil)
        #expect(values["p11-work-current-role"] != nil)

        let oldOnly = try await seeded.estate.queryFacts(FactQuery(catalogID: "fact-shapes-development-v1",
            shapeID: "work", predicateIDs: ["works_at", "has_role"],
            scope: .sourceIDs([oldID]), sourceStates: [.current, .superseded], limit: 10))
        #expect(oldOnly.facts.isEmpty)
        let currentOnly = try await seeded.estate.queryFacts(FactQuery(catalogID: "fact-shapes-development-v1",
            shapeID: "work", predicateIDs: ["works_at", "has_role"], scope: .sourceIDs([currentID]),
            sourceStates: [.current, .superseded], limit: 10))
        #expect(currentOnly.facts.count == 2)
    }
}
