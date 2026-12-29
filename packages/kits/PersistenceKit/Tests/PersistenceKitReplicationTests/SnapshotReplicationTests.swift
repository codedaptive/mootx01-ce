// SnapshotReplicationTests.swift
//
// Snapshot replication atomicity conformance test.
//
// Verifies that snapshot registry + attestations replicate atomically:
// no partial snapshot where the registry row is present but
// attestations are missing.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
@testable import PersistenceKitReplication
import PersistenceKitTestSupport

// MARK: - Schema

private let snapshotReplicationSchema = SchemaDeclaration(
    kitID: "SnapshotReplicationTestKit",
    version: 1,
    tables: [
        SnapshotSchema.registryTable,
        SnapshotSchema.attestationsTable,
    ]
)

// MARK: - Factories

private func makeInMemory() async throws -> InMemoryStorage {
    let storage = InMemoryStorage(configuration: EstateConfiguration(
        estateID: UUID(),
        backend: .inMemory
    ))
    try await storage.open(schema: snapshotReplicationSchema)
    return storage
}

private func makeSQLite() async throws -> SQLiteStorage {
    let url = PersistenceScratchDirectory.url("snap-repl.sqlite")
    let storage = try SQLiteStorage(configuration: EstateConfiguration(
        estateID: UUID(),
        backend: .sqlite(url: url)
    ))
    try await storage.open(schema: snapshotReplicationSchema)
    return storage
}

// MARK: - Tests

@Suite("SnapshotReplicationTests", .persistenceScratchDirectory)
struct SnapshotReplicationTests {

    /// Helper: create a snapshot with attestations on source, replicate to
    /// destination, verify both registry and attestations arrived.
    private func verifyAtomicReplication(
        source: any Storage,
        destination: any Storage
    ) async throws {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let hlc = HLC(physicalTime: 5_000, logicalCount: 1, nodeID: 0)

        // Start replication session BEFORE writes so observer catches them.
        let session = IncrementalReplicationSession.start(
            source: source,
            schema: snapshotReplicationSchema
        )

        // Create snapshot with two attestations on source.
        let snap = try await SnapshotRegistryOps.createSnapshot(
            rowStore: source.rowStore,
            hlc: hlc,
            label: "repl-test",
            createdAt: now,
            attestations: [
                SnapshotAttestation(
                    snapshotId: SnapshotId("_"),
                    subjectKind: "wing",
                    subjectId: "w1",
                    merkleRoot: "root-wing-1",
                    keyVersion: nil
                ),
                SnapshotAttestation(
                    snapshotId: SnapshotId("_"),
                    subjectKind: "drawer",
                    subjectId: "d42",
                    merkleRoot: "root-drawer-42",
                    keyVersion: 3
                ),
            ]
        )

        // One registry row and two attestations emit three row changes.
        #expect(await session.waitForConsumedChanges(rows: 3), "the snapshot changes must be consumed")

        // Replicate.
        let cursor = ReplicationCursor(hlcWatermark: nil, rowsWritten: 0, auditEventsWritten: 0)
        _ = try await session.sync(
            from: source,
            to: destination,
            fromCursor: cursor
        )

        // Verify registry row arrived.
        let destSnapshots = try await SnapshotRegistryOps.listSnapshots(
            rowStore: destination.rowStore
        )
        #expect(destSnapshots.count == 1)
        #expect(destSnapshots[0].snapshotId == snap.snapshotId)
        #expect(destSnapshots[0].hlc == hlc)
        #expect(destSnapshots[0].label == "repl-test")

        // Verify attestations arrived atomically (not partial).
        let destAtts = try await SnapshotRegistryOps.attestations(
            rowStore: destination.rowStore,
            snapshotId: snap.snapshotId
        )
        #expect(destAtts.count == 2)

        let wing = destAtts.first { $0.subjectKind == "wing" }
        #expect(wing != nil)
        #expect(wing?.merkleRoot == "root-wing-1")
        #expect(wing?.keyVersion == nil)

        let drawer = destAtts.first { $0.subjectKind == "drawer" }
        #expect(drawer != nil)
        #expect(drawer?.merkleRoot == "root-drawer-42")
        #expect(drawer?.keyVersion == 3)
    }

    @Test func inMemoryToInMemory() async throws {
        let source = try await makeInMemory()
        let destination = try await makeInMemory()
        try await verifyAtomicReplication(source: source, destination: destination)
    }

    @Test func sqliteToSQLite() async throws {
        let source = try await makeSQLite()
        let destination = try await makeSQLite()
        try await verifyAtomicReplication(source: source, destination: destination)
    }

    @Test func inMemoryToSQLite() async throws {
        let source = try await makeInMemory()
        let destination = try await makeSQLite()
        try await verifyAtomicReplication(source: source, destination: destination)
    }
}
