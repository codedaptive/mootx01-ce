// MixedColumnStormKillTests.swift — ConvergenceKitFederationTests
//
// Storm-kill precision of changedColumns on the Federation outbound path: when
// changedColumns is present and every changed column is excluded, recordOutbound
// returns without enqueuing, even when the merged row snapshot carries sync
// columns that survive the strip. Zero outbox entries.
//
// PersistenceKit stamps changedColumns on TableChange. ConvergenceKit reads it in
// recordOutbound for the storm-kill.

import Testing
import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import ConvergenceKitFederationTestSupport
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

// MARK: - Mixed-column storm-kill precision

@Suite("CVK-WB4: mixed-column storm-kill precision (Q1)")
struct MixedColumnStormKillTests {

    /// Schema: id (PK), title (sync, not excluded), score (excluded derived).
    /// A score recompute emits the full merged row, title included, but
    /// changedColumns is {"score"}. Every changed column is excluded, so the
    /// update is storm-killed and enqueues nothing.
    func makeMixedStorage() async throws -> any Storage {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory
        ))
        try await storage.open(schema: SchemaDeclaration(
            kitID: "ScoranoumQ1Kit",
            version: 1,
            tables: [
                TableDeclaration(
                    name: "items",
                    columns: [.uuid("id"), .text("title"), .float("score")],
                    primaryKey: ["id"]
                )
            ]
        ))
        return storage
    }

    /// Manifest: score is excluded; title is a sync column.
    func makeMixedManifest() -> SyncManifest {
        SyncManifest(
            kitID: "ScoranoumQ1Kit",
            schemaVersion: 1,
            zoneIdentifier: "q1-zone",
            tables: [
                SyncedTable(
                    name: "items",
                    primaryKeyColumn: "id",
                    conflictPolicy: .lastWriterWinsByHLC,
                    excludedColumns: ["score"]
                )
            ]
        )
    }


    @Test("score-only update on mixed-column table is storm-killed (Q1)")
    func mixedColumnScoreOnlyUpdateIsStormKilled() async throws {
        let storage = try await makeMixedStorage()
        let manifest = makeMixedManifest()
        let relay = FederationRelay()
        let engine = FederationSyncEngine(relay: relay)
        let peer = FederationSyncEngine(relay: relay)
        let peerStorage = try await makeMixedStorage()
        try await peer.enable(manifest: manifest, storage: peerStorage)
        try await engine.enable(manifest: manifest, storage: storage)
        try await engine.pair(with: peer, family: HyperplaneFamilySpec(seed: 0xC1))
        defer { Task { try? await engine.disable(); try? await peer.disable() } }

        let rowID = UUID()

        // Insert with title and score. The observer enqueues the row; only score
        // is excluded, so title ships.
        _ = try await storage.rowStore.upsert(
            table: "items",
            values: ["id": .uuid(rowID), "title": .text("Hello"), "score": .float(0.5)],
            conflictColumns: ["id"]
        )
        let insertPushed = try await pushUntilNonzero(engine)
        #expect(insertPushed >= 1, "initial insert must push at least one record")

        // Now update ONLY score, the derived-recompute pattern. The InMemory
        // backend stamps changedColumns = {"score"}, so recordOutbound's
        // allSatisfy(excluded.contains) check holds and the change is storm-killed.
        _ = try await storage.rowStore.update(
            table: "items",
            values: ["score": .float(0.99)],
            where: .eq(Column(table: "items", name: "id"), .uuid(rowID))
        )

        try await FederationObserverDrain.wait(storage: storage, manifest: manifest, markers: [
            FederationDrainMarker(table: "items", row: [
                "id": .uuid(UUID()), "title": .text("drain-marker"), "score": .float(0)
            ])
        ])

        let updatePushed = try await engine.push().pushed
        #expect(updatePushed == 0,
            "score-only update must be storm-killed by changedColumns precision (Q1) — got \(updatePushed) pushed")
    }

    @Test("update with both changed score AND changed title still enqueues (no false kill)")
    func mixedChangedUpdateStillEnqueues() async throws {
        // When an excluded and a non-excluded column both change, the entry is not
        // storm-killed, so the sync column propagates.
        let storage = try await makeMixedStorage()
        let manifest = makeMixedManifest()
        let relay = FederationRelay()
        let engine = FederationSyncEngine(relay: relay)
        let peer = FederationSyncEngine(relay: relay)
        let peerStorage = try await makeMixedStorage()
        try await peer.enable(manifest: manifest, storage: peerStorage)
        try await engine.enable(manifest: manifest, storage: storage)
        try await engine.pair(with: peer, family: HyperplaneFamilySpec(seed: 0xC2))
        defer { Task { try? await engine.disable(); try? await peer.disable() } }

        let rowID = UUID()
        _ = try await storage.rowStore.upsert(
            table: "items",
            values: ["id": .uuid(rowID), "title": .text("Original"), "score": .float(0.5)],
            conflictColumns: ["id"]
        )
        _ = try await pushUntilNonzero(engine)

        // Update BOTH title (sync) and score (excluded). changedColumns = {"title", "score"}.
        // changedColumns.allSatisfy(excluded.contains) → false (title is not excluded)
        // → NOT storm-killed. The entry ships with title included.
        _ = try await storage.rowStore.update(
            table: "items",
            values: ["title": .text("Updated"), "score": .float(0.99)],
            where: .eq(Column(table: "items", name: "id"), .uuid(rowID))
        )

        let updatePushed = try await pushUntilNonzero(engine)
        #expect(updatePushed >= 1,
            "update with a non-excluded sync column must NOT be storm-killed — got \(updatePushed) pushed")
    }
}
