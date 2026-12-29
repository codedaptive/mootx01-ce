// FederationObserverOutboxTests.swift
//
// Observer-driven outbox auto-population. A storage write to a federation-enabled
// estate populates the outbox without any explicit enqueue, and disable() stops that.
//
//   1. write-auto-populates-outbox: an insert, update or delete populates the outbox
//      without an explicit enqueue. push then delivers the record to the peer.
//   2. disable-stops-auto-population: after disable, a later write does NOT populate
//      the outbox. The lifecycle must not leak an observer after disable().
//
// The observer maps each storage write to a SyncRecord on a background Task, so the
// tests use a bounded retry loop around push().

import Testing
import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

@Suite("Federation observer-outbox parity force-tests")
struct FederationObserverOutboxTests {

    // MARK: - Helpers

    func makeStorage() async throws -> any Storage {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory
        ))
        try await storage.open(schema: SchemaDeclaration(
            kitID: "TestKit",
            version: 1,
            tables: [
                TableDeclaration(
                    name: "items",
                    columns: [.uuid("id"), .text("note"), .bitmap("flags")],
                    primaryKey: ["id"]
                )
            ]
        ))
        return storage
    }

    func makeManifest() -> SyncManifest {
        SyncManifest(
            kitID: "TestKit",
            schemaVersion: 1,
            zoneIdentifier: "zone-test",
            tables: [SyncedTable(name: "items", primaryKeyColumn: "id",
                                 conflictPolicy: .lastWriterWinsByHLC)]
        )
    }

    /// Pair two enabled engines over a shared relay.
    func makePair(
        storageA: any Storage,
        storageB: any Storage
    ) async throws -> (FederationSyncEngine, FederationSyncEngine) {
        let relay = FederationRelay()
        let engineA = FederationSyncEngine(relay: relay)
        let engineB = FederationSyncEngine(relay: relay)
        try await engineA.enable(manifest: makeManifest(), storage: storageA)
        try await engineB.enable(manifest: makeManifest(), storage: storageB)
        try await engineA.pair(with: engineB, family: HyperplaneFamilySpec(seed: 0xBEEF_CAFE))
        return (engineA, engineB)
    }

    func writeRow(_ storage: any Storage, id: UUID, note: String) async throws {
        _ = try await storage.rowStore.upsert(
            table: "items",
            values: ["id": .uuid(id), "note": .text(note), "flags": .bitmap(0)],
            conflictColumns: ["id"]
        )
    }

    func rowNote(_ storage: any Storage, id: UUID) async throws -> String? {
        let rows = try await storage.rowStore.query(
            table: "items",
            where: .eq(Column(table: "items", name: "id"), .uuid(id))
        )
        guard case .text(let s) = rows.first?["note"] ?? .null else { return nil }
        return s
    }

    func rowExists(_ storage: any Storage, id: UUID) async throws -> Bool {
        let n = try await storage.rowStore.count(
            table: "items",
            where: .eq(Column(table: "items", name: "id"), .uuid(id))
        )
        return n > 0
    }

    // MARK: - Auto-population

    @Test("a write auto-populates the outbox for insert (no explicit enqueue)")
    func writeAutoPopulatesOutboxForInsert() async throws {
        let storageA = try await makeStorage()
        let storageB = try await makeStorage()
        let (engineA, engineB) = try await makePair(storageA: storageA, storageB: storageB)
        defer { Task { try? await engineA.disable(); try? await engineB.disable() } }

        let rowID = UUID()
        // No enqueue API exists; the observer is the only capture path. Write
        // directly to storage and confirm the outbox auto-populated.
        try await writeRow(storageA, id: rowID, note: "auto-captured")

        let pushed = try await pushUntilNonzero(engineA)
        #expect(pushed >= 1, "observer must auto-populate the outbox on a write")
        _ = try await engineB.pull()
        #expect(try await rowNote(storageB, id: rowID) == "auto-captured")
    }

    @Test("a write auto-populates the outbox for update")
    func writeAutoPopulatesOutboxForUpdate() async throws {
        let storageA = try await makeStorage()
        let storageB = try await makeStorage()
        let (engineA, engineB) = try await makePair(storageA: storageA, storageB: storageB)
        defer { Task { try? await engineA.disable(); try? await engineB.disable() } }

        let rowID = UUID()
        try await writeRow(storageA, id: rowID, note: "v1")
        #expect(try await pushUntilNonzero(engineA) >= 1)
        _ = try await engineB.pull()

        try await writeRow(storageA, id: rowID, note: "v2")
        #expect(try await pushUntilNonzero(engineA) >= 1, "update must auto-populate")
        _ = try await engineB.pull()
        #expect(try await rowNote(storageB, id: rowID) == "v2")
    }

    @Test("a delete auto-populates the outbox")
    func writeAutoPopulatesOutboxForDelete() async throws {
        let storageA = try await makeStorage()
        let storageB = try await makeStorage()
        let (engineA, engineB) = try await makePair(storageA: storageA, storageB: storageB)
        defer { Task { try? await engineA.disable(); try? await engineB.disable() } }

        let rowID = UUID()
        try await writeRow(storageA, id: rowID, note: "to-delete")
        #expect(try await pushUntilNonzero(engineA) >= 1)
        _ = try await engineB.pull()
        #expect(try await rowExists(storageB, id: rowID), "row must seed on peer first")

        _ = try await storageA.rowStore.delete(
            table: "items",
            where: .eq(Column(table: "items", name: "id"), .uuid(rowID))
        )
        #expect(try await pushUntilNonzero(engineA) >= 1, "delete must auto-populate")
        _ = try await engineB.pull()
        #expect(try await rowExists(storageB, id: rowID) == false,
                "delete must propagate to peer")
    }

    // MARK: - Disable stops auto-population

    @Test("disable stops auto-population (no leaked observer)")
    func disableStopsAutoPopulation() async throws {
        let tally = StreamTally()
        let storageA = ObserverTallyStorage(base: try await makeStorage(), tally: tally)
        let storageB = try await makeStorage()
        let (engineA, engineB) = try await makePair(storageA: storageA, storageB: storageB)
        defer { Task { try? await engineB.disable() } }

        // Disable A — its observer tasks must be cancelled.
        try #require(tally.observed == 1, "the enabled table must have an observer")
        try await engineA.disable()
        try await waitForTermination(tally)
        try #require(tally.terminated == tally.observed, "disable must terminate every observer stream")

        // A write after disable must not be captured.
        let rowID = UUID()
        try await writeRow(storageA, id: rowID, note: "after-disable")

        // Re-enable, re-pair, and push. No write from the disabled window was captured.
        try await engineA.enable(manifest: makeManifest(), storage: storageA)
        try await engineA.pair(with: engineB, family: HyperplaneFamilySpec(seed: 0xBEEF_CAFE))
        let pushed = try await engineA.push().pushed
        #expect(pushed == 0, "no write should remain captured across a disable boundary")
        let receipt = try await engineB.pull()
        #expect(receipt.pulled == 0, "peer must receive nothing after A disabled")
    }
}
