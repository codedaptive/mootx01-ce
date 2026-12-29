// SkewIntegrationTests+Events.swift
//
// Schema-skew event emission: pull() emits recordsHeldForMigration when
// future-schema records are held; enable() emits it again when still-held
// records remain.

@testable import ConvergenceKitCloudKitTestSupport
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

// MARK: - Event collection helper

/// Actor-based collector for SyncEvents. Safely captures events from a
/// Task closure in Swift 6's strict concurrency model.
private actor EventCollector {
    private var collected: [SyncEvent] = []
    func add(_ event: SyncEvent) { collected.append(event) }
    func getAll() -> [SyncEvent] { collected }
}

/// Collect all SyncEvents emitted during an async block, then disable the engine.
///
/// `subscribeAttached()` returns once the subscriber is attached to the state
/// actor, so every event the block emits reaches the stream. After the block,
/// `disable()` finishes the stream; the collector drains what is buffered and
/// ends, so awaiting it returns every event emitted during the block. disable()
/// emits no event of its own.
///
/// The collector actor ensures the Task closure captures no non-Sendable
/// state (Swift 6 strict concurrency safe).
private func collectEvents(
    from engine: CloudKitSyncEngine,
    during block: () async throws -> Void
) async throws -> [SyncEvent] {
    let collector = EventCollector()
    let stream = await engine.subscribeAttached()
    let task = Task { [collector] in
        for await event in stream {
            await collector.add(event)
        }
    }
    try await block()
    try await engine.disable()
    await task.value
    return await collector.getAll()
}

// MARK: - Event emission

extension SkewIntegrationTests {

    // MARK: 4. event emission

    @Test("event emission: pull emits recordsHeldForMigration for future-schema records")
    func eventEmittedOnPull() async throws {
        let storage = try await makeSkewStorage()
        let cloud   = CloudZoneFake()
        let engine  = CloudKitSyncEngine(containerIdentifier: nil)
        await engine.stateActor.setTestDatabase(cloud)

        // Seed two future-schema records.
        try await seedRecord(into: cloud, schemaVersion: 2, title: "Hold A")
        try await seedRecord(into: cloud, schemaVersion: 2, title: "Hold B")

        try await engine.enable(manifest: makeManifest(schemaVersion: 1), storage: storage)

        let events = try await collectEvents(from: engine) {
            _ = try await engine.pull()
        }

        // At least one recordsHeldForMigration event must carry count 2.
        let heldEvents = events.compactMap { event -> Int? in
            if case .recordsHeldForMigration(let count) = event { return count }
            return nil
        }
        #expect(!heldEvents.isEmpty,
                "pull must emit at least one recordsHeldForMigration event")
        #expect(heldEvents.first == 2,
                "event count must equal number of held records (2), got \(String(describing: heldEvents.first))")
    }

    @Test("event emission: enable emits recordsHeldForMigration when future records remain unharvested")
    func eventEmittedOnEnableWhenStillHeld() async throws {
        let storage = try await makeSkewStorage()
        let cloud   = CloudZoneFake()
        let engine  = CloudKitSyncEngine(containerIdentifier: nil)
        await engine.stateActor.setTestDatabase(cloud)

        // Seed one v2 record and one v3 record.
        // After re-enable with v2 manifest, the v2 record is drained but v3 stays held.
        try await seedRecord(into: cloud, schemaVersion: 2, title: "v2 row")
        try await seedRecord(into: cloud, schemaVersion: 3, title: "v3 row")

        // Phase 1: pull with v1 → both held.
        try await engine.enable(manifest: makeManifest(schemaVersion: 1), storage: storage)
        _ = try await engine.pull()
        let beforeReplay = try await SkewReplay.countHeld(from: storage, sideTable: CKSideSchema.pendingSkewTable)
        #expect(beforeReplay == 2)

        // Phase 2: re-enable with v2 → drains the v2 entry, v3 stays.
        try await engine.disable()

        let enableEvents = try await collectEvents(from: engine) {
            try await engine.enable(manifest: makeManifest(schemaVersion: 2), storage: storage)
        }

        // v3 row still in queue.
        let afterReplay = try await SkewReplay.countHeld(from: storage, sideTable: CKSideSchema.pendingSkewTable)
        #expect(afterReplay == 1, "v3 row must remain held after v2 enable")

        // enable() must emit recordsHeldForMigration because 1 entry still held.
        let heldFromEnable = enableEvents.compactMap { event -> Int? in
            if case .recordsHeldForMigration(let count) = event { return count }
            return nil
        }
        #expect(!heldFromEnable.isEmpty,
                "enable() must emit recordsHeldForMigration when queue is non-empty after replay")
        #expect(heldFromEnable.first == 1,
                "event count must equal still-held count (1), got \(String(describing: heldFromEnable.first))")
    }
}
