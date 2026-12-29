// FoldInParityTests+CoverageWithoutReopen.swift
// FoldInParityTests: consolidation and fold-in leave room and wing coverage holding the committed bits, without reopen.

import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

extension FoldInParityTests {
    // MARK: Container coverage without reopen, through Estate (LOCUSKIT_SPEC § 5 B-2)

    private func hex(_ value: Int64) -> String {
        "0x" + String(UInt64(bitPattern: value), radix: 16)
    }

    /// Asserts that the room row and the wing rollup row of `drawer`'s container,
    /// read from the live estate without reopening it, hold every set bit of the
    /// drawer's three bitmaps.
    private func expectCoverageHolds(_ estate: Estate, drawer: Drawer, label: String) async throws {
        let names = try #require(
            try await estate.resolveNodeNames(parentNodeIds: [drawer.parentNodeId])[drawer.parentNodeId],
            "\(label): the drawer's parent node must resolve to a wing and room")
        let room = try #require(
            try await estate.containerFP.get(wing: names.wing, room: names.room),
            "\(label): room coverage row must exist")
        let wing = try #require(
            try await estate.containerFP.get(wing: names.wing, room: ContainerFingerprintStore.wingRollupRoom),
            "\(label): wing coverage row must exist")
        for (scope, fp) in [("room", room), ("wing", wing)] {
            let missingAdjective = drawer.adjectiveBitmap & ~fp.adjective
            let missingOperational = drawer.operationalBitmap & ~fp.operational
            let missingProvenance = drawer.provenance & ~fp.provenance
            #expect(missingAdjective == 0,
                    "\(label): \(scope) coverage lacks adjective bits \(hex(missingAdjective))")
            #expect(missingOperational == 0,
                    "\(label): \(scope) coverage lacks operational bits \(hex(missingOperational))")
            #expect(missingProvenance == 0,
                    "\(label): \(scope) coverage lacks provenance bits \(hex(missingProvenance))")
        }
    }

    @Test("foldInTransactionally leaves room and wing coverage holding the committed v2 bits, without reopen",
          arguments: ["InMemory", "SQLite"])
    func foldInCoverageHoldsV2BitsWithoutReopen(_ backend: String) async throws {
        let (estate, prior, v2, constituents) = try await fixture(storage(backend), state: .active)
        let emitted = try await countCaptureTelemetry(estate) {
            try await fold(estate, prior: prior, v2: v2, constituents: constituents)
        }
        let committed = try #require(try await estate._peekDrawer(id: v2.id),
                                     "\(backend): the committed v2 must exist")
        try await expectCoverageHolds(estate, drawer: committed, label: "\(backend) fold-in")
        #expect(emitted == 1,
                "\(backend): fold-in must emit one capture telemetry event for the committed v2; got \(emitted)")
    }

    @Test("consolidateTransactionally leaves room and wing coverage holding the committed vague bits, without reopen",
          arguments: ["InMemory", "SQLite"])
    func consolidationCoverageHoldsVagueBitsWithoutReopen(_ backend: String) async throws {
        let estate = try await Estate.create(storage: storage(backend), owner: owner, now: now)
        let constituents = try await captureConstituents(estate)
        let vague = makeVague(parentNodeId: constituents[0].parentNodeId)
        let emitted = try await countCaptureTelemetry(estate) {
            try await estate.consolidateTransactionally(vagueDrawer: vague,
                                                        constituentIDs: constituents.map(\.id),
                                                        addedBy: "fold-in-actor", now: now)
        }
        let committed = try #require(try await estate._peekDrawer(id: vague.id),
                                     "\(backend): the committed vague drawer must exist")
        try await expectCoverageHolds(estate, drawer: committed, label: "\(backend) consolidation")
        #expect(emitted == 1,
                "\(backend): consolidation must emit one capture telemetry event for the committed vague drawer; got \(emitted)")
    }
}
