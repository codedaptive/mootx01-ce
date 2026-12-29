// FederationOutboundProjectionTests.swift: column projection contract tests (R2) for outbound enforcement in the Federation engine.
// An all-excluded update does NOT enqueue (storm kill); partial exclusion enqueues (an update with a
// non-excluded column goes out); a delete is unaffected by projection (always enqueues).

import Testing
import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import PersistenceKit
import ConvergenceKitFederationTestSupport
import PersistenceKitInMemory

@Suite("Projection enforcement — outbound (Federation)")
struct FederationOutboundProjectionTests {

    // MARK: Helpers

    /// Storage for the "all-excluded storm kill" test: schema has only id + excluded cols.
    /// Every changed column is excluded, so updates storm-kill.
    func makeStorageExcludedOnly() async throws -> any Storage {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory
        ))
        try await storage.open(schema: SchemaDeclaration(
            kitID: "ProjStormKit",
            version: 1,
            tables: [
                TableDeclaration(
                    name: "items",
                    columns: [.uuid("id"), .float("score"), .text("cache")],
                    primaryKey: ["id"]
                )
            ]
        ))
        return storage
    }

    func makeManifestExcludedOnly() -> SyncManifest {
        SyncManifest(
            kitID: "ProjStormKit",
            schemaVersion: 1,
            zoneIdentifier: "proj-zone",
            tables: [
                SyncedTable(
                    name: "items",
                    primaryKeyColumn: "id",
                    conflictPolicy: .lastWriterWinsByHLC,
                    excludedColumns: ["score", "cache"]
                )
            ]
        )
    }

    /// Storage for partial-exclusion and delete tests: 4-column schema with a non-excluded "body" col.
    func makeStorage() async throws -> any Storage {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory
        ))
        try await storage.open(schema: SchemaDeclaration(
            kitID: "ProjTestKit",
            version: 1,
            tables: [
                TableDeclaration(
                    name: "items",
                    columns: [.uuid("id"), .text("body"), .float("score"), .text("cache")],
                    primaryKey: ["id"]
                )
            ]
        ))
        return storage
    }

    func makeManifest(excludedColumns: Set<String> = []) -> SyncManifest {
        SyncManifest(
            kitID: "ProjTestKit",
            schemaVersion: 1,
            zoneIdentifier: "proj-zone",
            tables: [
                SyncedTable(
                    name: "items",
                    primaryKeyColumn: "id",
                    conflictPolicy: .lastWriterWinsByHLC,
                    excludedColumns: excludedColumns
                )
            ]
        )
    }


    // MARK: All-excluded update → storm kill

    @Test("update with all-excluded columns does not enter the outbox")
    func allExcludedUpdateDoesNotEnqueue() async throws {
        // Schema: id (PK) + score (excluded) + cache (excluded).
        // The update changes only score and cache, so changedColumns is {score, cache}.
        // Both are excluded, so the storm kill fires.
        let storage = try await makeStorageExcludedOnly()
        let manifest = makeManifestExcludedOnly()
        let relay = FederationRelay()
        let engine = FederationSyncEngine(relay: relay)
        let peer = FederationSyncEngine(relay: relay)
        let peerStorage = try await makeStorageExcludedOnly()
        try await peer.enable(manifest: manifest, storage: peerStorage)
        try await engine.enable(manifest: manifest, storage: storage)
        try await engine.pair(with: peer, family: HyperplaneFamilySpec(seed: 0xA1))
        defer { Task { try? await engine.disable(); try? await peer.disable() } }

        let rowID = UUID()
        // Full insert: observer fires, outbox populated.
        _ = try await storage.rowStore.upsert(
            table: "items",
            values: ["id": .uuid(rowID), "score": .float(0.5), "cache": .text("c1")],
            conflictColumns: ["id"]
        )
        let insertPushed = try await pushUntilNonzero(engine)
        #expect(insertPushed >= 1, "initial insert must push at least one record")

        // Update ONLY excluded columns: score and cache.
        // The merged row carries {id, score, cache}, but changedColumns is {score, cache}.
        // Every changed column is excluded, so recordOutbound returns without enqueue.
        _ = try await storage.rowStore.update(
            table: "items",
            values: ["score": .float(0.99), "cache": .text("c2")],
            where: .eq(Column(table: "items", name: "id"), .uuid(rowID))
        )

        // A fresh insert ships even when all non-key columns are excluded.
        try await FederationObserverDrain.wait(storage: storage, manifest: manifest, markers: [
            FederationDrainMarker(table: "items", row: [
                "id": .uuid(UUID()), "score": .float(0), "cache": .text("drain-marker")
            ])
        ])

        let updatePushed = try await engine.push().pushed
        #expect(updatePushed == 0,
            "all-excluded update must not enter the outbox (storm kill) — got \(updatePushed) pushed")
    }

    // MARK: Partial exclusion still enqueues

    @Test("update with some non-excluded columns still enqueues a stripped record")
    func partialExclusionStillEnqueues() async throws {
        let storage = try await makeStorage()
        let manifest = makeManifest(excludedColumns: ["score", "cache"])
        let relay = FederationRelay()
        let engine = FederationSyncEngine(relay: relay)
        let peer = FederationSyncEngine(relay: relay)
        let peerStorage = try await makeStorage()
        try await peer.enable(manifest: manifest, storage: peerStorage)
        try await engine.enable(manifest: manifest, storage: storage)
        try await engine.pair(with: peer, family: HyperplaneFamilySpec(seed: 0xA2))
        defer { Task { try? await engine.disable(); try? await peer.disable() } }

        let rowID = UUID()
        _ = try await storage.rowStore.upsert(
            table: "items",
            values: ["id": .uuid(rowID), "body": .text("original"), "score": .float(0.5), "cache": .text("c1")],
            conflictColumns: ["id"]
        )
        let insertPushed = try await pushUntilNonzero(engine)
        #expect(insertPushed >= 1)

        // Update 'body' (non-excluded) + 'score' (excluded).
        // The record enters the outbox because body is non-excluded; score is stripped.
        _ = try await storage.rowStore.update(
            table: "items",
            values: ["body": .text("updated"), "score": .float(0.99)],
            where: .eq(Column(table: "items", name: "id"), .uuid(rowID))
        )
        let updatePushed = try await pushUntilNonzero(engine)
        #expect(updatePushed >= 1,
            "update with a non-excluded column must still enqueue — partial exclusion only strips, not suppresses")
    }

    // MARK: Delete unaffected

    @Test("delete is enqueued even when excludedColumns covers all app columns")
    func deleteUnaffectedByProjection() async throws {
        let storage = try await makeStorage()
        // Exclude everything except the PK — as aggressive as possible.
        let manifest = makeManifest(excludedColumns: ["body", "score", "cache"])
        let relay = FederationRelay()
        let engine = FederationSyncEngine(relay: relay)
        let peer = FederationSyncEngine(relay: relay)
        let peerStorage = try await makeStorage()
        try await peer.enable(manifest: manifest, storage: peerStorage)
        try await engine.enable(manifest: manifest, storage: storage)
        try await engine.pair(with: peer, family: HyperplaneFamilySpec(seed: 0xA3))
        defer { Task { try? await engine.disable(); try? await peer.disable() } }

        let rowID = UUID()
        _ = try await storage.rowStore.upsert(
            table: "items",
            values: ["id": .uuid(rowID), "body": .text("x"), "score": .float(1.0), "cache": .text("y")],
            conflictColumns: ["id"]
        )
        _ = try await pushUntilNonzero(engine)

        // Delete the row.
        _ = try await storage.rowStore.delete(
            table: "items",
            where: .eq(Column(table: "items", name: "id"), .uuid(rowID))
        )

        // The delete must appear in the outbox — tombstones must propagate
        // regardless of excludedColumns (storm kill only applies to updates).
        let deletePushed = try await pushUntilNonzero(engine)
        #expect(deletePushed >= 1,
            "delete must enter the outbox and push regardless of excludedColumns — tombstone propagation required for GC")
    }
}
