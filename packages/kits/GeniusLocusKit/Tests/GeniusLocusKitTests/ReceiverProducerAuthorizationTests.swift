// ReceiverProducerAuthorizationTests.swift
//
// 4b receiver producer authorization twins: an ineligible snapshot is authorized for
// lattice and unauthorized for fact extraction. Fixtures in DeclaredStateLivenessReceiverTests.swift.

import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LatticeLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing

@_spi(Testing) @testable import GeniusLocusKit
@testable import LocusKit

@Suite("4b receiver producer authorization twins")
struct ReceiverProducerAuthorizationTests {
    private func row() -> StorageRow {
        StorageRow(values: ["content": .text("An ineligible source."), "udcCode": .text("500"),
            "parent_node_id": .text("parent"), "adjectiveBitmap": .bitmap(32),
            "operationalBitmap": .bitmap(0), "tombstonedAt": .null])
    }

    @Test("4b: an ineligible lattice snapshot remains authorized")
    func ineligibleLatticeSnapshotIsAuthorized() async throws {
        let fixture = try await AcceptedLatticeFixtureBuilder.make("4b lattice")
        let snapshot = try #require(GeniusLocusKit.receiverSnapshot(result: fixture.accepted,
            sourceID: fixture.sourceID, row: row()))
        #expect(snapshot.eligible == false, "raw 32 is ineligible for lattice scoring")
        #expect(snapshot.authorized == true, "lattice has no authorization step: ineligible is still authorized")
    }

    @Test("4b: an ineligible fact-extraction snapshot is unauthorized")
    func ineligibleFactSnapshotIsUnauthorized() async throws {
        let fixture = try await AcceptedFactFixtureBuilder.make("4b facts")
        let snapshot = try #require(GeniusLocusKit.receiverSnapshot(result: fixture.accepted,
            sourceID: fixture.sourceID, row: row()))
        #expect(snapshot.eligible == false, "raw 32 is ineligible for fact extraction")
        #expect(snapshot.authorized == false, "fact extraction authorization follows eligibility")
    }
}
