@testable import ConvergenceKitCloudKitTestSupport
// SkewIntegrationTests.swift
//
// CloudKit integration tests for the schema-skew pending queue.
//
// Tests exercise the full pull() → enqueue → enable() → replay → apply path
// using a single-estate CloudKitSyncEngine with an injected CloudZoneFake.
// CKRecords are crafted with specific schemaVersions via CKRecordMapping.record().
//
// Test matrix:
//   1. hold-then-replay: future-schema record held in _ck_pending_skew during pull;
//      applied to user table after re-enable() with upgraded manifest.
//   2. downgrade-rejected: record with schemaVersion < manifest.schemaVersion counted
//      as conflict (not enqueued in the skew queue).
//   3. echo-suppressed: outbox stays empty after replay (upsertSync uses .syncApply
//      origin; observer skips outbox append per echo-suppression contract, I-10).
//   The event-emission tests are in SkewIntegrationTests+Events.swift; the shared
//   storage and cloud seeding is in SkewIntegrationTestSupport.swift.

import Testing
import Foundation
import CloudKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import ConvergenceKit
@testable import ConvergenceKitCloudKit

// MARK: - Helpers

/// Build a manifest for the `items` table with a given sync schemaVersion.
private func makeManifest(schemaVersion: Int) -> SyncManifest {
    SyncManifest(
        kitID: "TestKit",
        schemaVersion: schemaVersion,
        zoneIdentifier: "CVK-SKEW-TEST",
        tables: [
            SyncedTable(
                name: "items",
                direction: .bidirectional,
                primaryKeyColumn: "id",
                conflictPolicy: .lastWriterWinsByHLC
            )
        ]
    )
}

// MARK: - Integration tests

@Suite("Skew integration — hold, replay, echo, events")
struct SkewIntegrationTests {

    // MARK: 1. hold-then-replay-after-version-bump

    @Test("hold-then-replay: future-schema record held during pull, applied on re-enable")
    func holdThenReplay() async throws {
        let storage = try await makeSkewStorage()
        let cloud   = CloudZoneFake()
        let engine  = CloudKitSyncEngine(containerIdentifier: nil)
        await engine.stateActor.setTestDatabase(cloud)

        // Seed a record with schemaVersion=2 into the cloud.
        _ = try await seedRecord(into: cloud, schemaVersion: 2, title: "Future row")

        // --- Phase 1: enable with v1 manifest, pull → record held ---

        let v1Manifest = makeManifest(schemaVersion: 1)
        try await engine.enable(manifest: v1Manifest, storage: storage)
        _ = try await engine.pull()

        // Record must be held in _ck_pending_skew, NOT in the items table.
        let held = try await SkewReplay.countHeld(
            from: storage,
            sideTable: CKSideSchema.pendingSkewTable
        )
        #expect(held == 1, "expected 1 held record, got \(held)")

        let itemsAfterV1Pull = try await storage.rowStore.query(table: "items", where: nil)
        #expect(itemsAfterV1Pull.isEmpty,
                "items table must be empty — record must not be applied with v1 manifest")

        // --- Phase 2: disable, re-enable with v2 manifest → replay applies record ---

        try await engine.disable()
        let v2Manifest = makeManifest(schemaVersion: 2)
        try await engine.enable(manifest: v2Manifest, storage: storage)

        // Replay happens during enable(). The queue should now be empty.
        let heldAfterReplay = try await SkewReplay.countHeld(
            from: storage,
            sideTable: CKSideSchema.pendingSkewTable
        )
        #expect(heldAfterReplay == 0,
                "pending-skew queue must be drained after enable() with v2 manifest")

        // And the record must have landed in the items table.
        let itemsAfterV2Enable = try await storage.rowStore.query(table: "items", where: nil)
        #expect(itemsAfterV2Enable.count == 1,
                "items table must have 1 row after replay, got \(itemsAfterV2Enable.count)")

        // Verify the replayed row carries the correct title (payload round-trip).
        if let row = itemsAfterV2Enable.first {
            if case .text(let title) = row["title"] {
                #expect(title == "Future row", "replayed row must carry original title")
            } else {
                Issue.record("title column missing or wrong type in replayed row")
            }
        }
    }

    // MARK: 2. downgrade-rejected

    @Test("downgrade-rejected: older-schema record counts as conflict, not held")
    func downgradeRejected() async throws {
        let storage = try await makeSkewStorage()
        let cloud   = CloudZoneFake()
        let engine  = CloudKitSyncEngine(containerIdentifier: nil)
        await engine.stateActor.setTestDatabase(cloud)

        // Seed a record with schemaVersion=0 — older than the estate's manifest v1.
        try await seedRecord(into: cloud, schemaVersion: 0, title: "Downgrade row")

        let v1Manifest = makeManifest(schemaVersion: 1)
        try await engine.enable(manifest: v1Manifest, storage: storage)
        let receipt = try await engine.pull()

        // The downgrade-schema record is a conflict, not a hold.
        #expect(receipt.conflicts >= 1,
                "downgrade record must increment conflict counter")

        // Must NOT appear in the skew queue.
        let held = try await SkewReplay.countHeld(
            from: storage,
            sideTable: CKSideSchema.pendingSkewTable
        )
        #expect(held == 0, "downgrade record must not be enqueued in pending-skew")

        // Must NOT appear in the items table.
        let items = try await storage.rowStore.query(table: "items", where: nil)
        #expect(items.isEmpty, "downgrade record must not be applied to items table")
    }

    // MARK: 3. echo-suppressed (outbox stays empty after replay)

    @Test("echo-suppressed: replayed records do not re-enter outbox")
    func echoSuppressed() async throws {
        let storage = try await makeSkewStorage()
        let cloud   = CloudZoneFake()
        let engine  = CloudKitSyncEngine(containerIdentifier: nil)
        await engine.stateActor.setTestDatabase(cloud)

        // Seed a future-schema record.
        try await seedRecord(into: cloud, schemaVersion: 2, title: "Echo test row")

        // Phase 1: hold during v1 pull.
        try await engine.enable(manifest: makeManifest(schemaVersion: 1), storage: storage)
        _ = try await engine.pull()

        // Outbox must be empty after pull — held records are not pushed back.
        let outboxAfterHold = try await OutboxStore.readBatch(from: storage)
        #expect(outboxAfterHold.isEmpty,
                "outbox must be empty after holding a future-schema record")

        // Phase 2: re-enable with v2 → replay.
        try await engine.disable()
        try await engine.enable(manifest: makeManifest(schemaVersion: 2), storage: storage)

        // Order the check after the items observer. The table has one in-order
        // observer task, so once a later local marker write has its own outbox
        // entry, every change the observer could have seen from the replay has been
        // handled. The marker's entry is then dropped, leaving only replay echoes.
        let marker = UUID()
        _ = try await storage.rowStore.upsert(
            table: "items", values: ["id": .uuid(marker), "title": .text("ordering marker")],
            conflictColumns: ["id"]
        )
        try #require(try await waitUntil {
            try await OutboxStore.readBatch(from: storage).contains { $0.rowKey == marker.uuidString }
        }, "the marker write must reach the outbox")
        _ = try await storage.transaction { txn in
            try await OutboxStore.deleteEntries(tableName: "items", rowKeys: [marker], in: txn)
        }

        // Outbox must still be empty — replay writes via upsertSync (.syncApply origin)
        // which the observer ignores (echo-suppression invariant, I-10).
        let outboxAfterReplay = try await OutboxStore.readBatch(from: storage)
        #expect(outboxAfterReplay.isEmpty,
                "outbox must stay empty after replay (echo-suppression must hold)")
    }

    // MARK: 5. correct-version record unaffected (sanity gate)

    @Test("same-version record applied normally — skew path not triggered")
    func sameVersionAppliedNormally() async throws {
        let storage = try await makeSkewStorage()
        let cloud   = CloudZoneFake()
        let engine  = CloudKitSyncEngine(containerIdentifier: nil)
        await engine.stateActor.setTestDatabase(cloud)

        // Seed a record with schemaVersion matching the manifest (v1 == v1).
        _ = try await seedRecord(into: cloud, schemaVersion: 1, title: "Normal row")

        try await engine.enable(manifest: makeManifest(schemaVersion: 1), storage: storage)
        let receipt = try await engine.pull()

        // Record applied normally.
        #expect(receipt.conflicts == 0)
        let items = try await storage.rowStore.query(table: "items", where: nil)
        #expect(items.count == 1, "same-version record must land in items table")

        // Skew queue must remain empty.
        let held = try await SkewReplay.countHeld(from: storage, sideTable: CKSideSchema.pendingSkewTable)
        #expect(held == 0, "skew queue must remain empty for same-version records")
    }
}
