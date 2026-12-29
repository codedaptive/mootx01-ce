// CloudKitEngineDropTests.swift
//
// A released CloudKit engine ends its observer subscriptions. `CloudKitStateActor.enable`
// starts one observer Task per table that is not pull-only, and each Task iterates a storage
// observer stream. `disable()` cancels those Tasks. The observer Tasks hold the state actor
// weakly, so the actor can be released while they still run. When the engine is released
// without `disable()`, the state actor's deinit must cancel them. Either way the streams
// terminate.
//
//   1. releasedEnabledEngineTerminatesObserverStreams: enable, then release the engine with
//      no disable(). Every observer stream it opened must terminate: the state actor's
//      deinit cancels each observer Task.
//   2. disableThenReleaseTerminatesObserverStreams: enable, disable, release. Every observer
//      stream must terminate: disable() cancels each observer Task, so the release finds
//      none left to cancel.
//
// The seam is a test-local Storage wrapper, as in FederationEngineDropTests. Its observer
// relays each base stream into a stream of its own and counts the streams it opened and the
// ones that terminated. AsyncStream runs `onTermination` when a consumer cancels or drops the
// stream, so the terminated count moves only when a subscription really ends.
//
// Entry point: the shipped CloudKitSyncEngine.enable and disable, against the CloudZoneFake
// cloud. Polling is left off, so the only observer streams are the ones enable() opens for
// the `items` table.

import Testing
import Foundation
import Synchronization
@testable import ConvergenceKitCloudKitTestSupport
@testable import ConvergenceKitCloudKit
import ConvergenceKit
import PersistenceKit

/// Counts the observer streams a wrapped storage opened and how many terminated.
/// The counts sit behind a lock because the observer's termination handlers run on
/// arbitrary tasks.
private final class CloudKitStreamTally: Sendable {
    private struct Counts: Sendable {
        var observed = 0
        var terminated = 0
    }

    private let counts = Mutex<Counts>(Counts())

    func recordObserved() { counts.withLock { $0.observed += 1 } }
    func recordTerminated() { counts.withLock { $0.terminated += 1 } }
    var observed: Int { counts.withLock { $0.observed } }
    var terminated: Int { counts.withLock { $0.terminated } }
}

/// Relays each stream of `upstream` into a stream of its own. The relay records the
/// stream as observed when it opens, and as terminated when the consumer cancels it.
/// Its relay Task is cancelled with it, so the upstream subscription ends too.
private struct CloudKitTallyingObserver: StorageObserver {
    let upstream: any StorageObserver
    let tally: CloudKitStreamTally

    func observe(table: String, events: Set<StorageEvent>) -> AsyncStream<TableChange> {
        let source = upstream.observe(table: table, events: events)
        let (stream, continuation) = AsyncStream<TableChange>.makeStream()
        let relay = Task {
            for await change in source {
                continuation.yield(change)
            }
            continuation.finish()
        }
        let counter = tally
        counter.recordObserved()
        continuation.onTermination = { _ in
            relay.cancel()
            counter.recordTerminated()
        }
        return stream
    }

    func observeBlobs() -> AsyncStream<BlobChange> { upstream.observeBlobs() }

    func observeDirtyChain() -> AsyncStream<DirtyChainEvent> { upstream.observeDirtyChain() }
}

/// A storage that forwards everything to `base`, except that `observer` wraps the
/// base observer so every stream it opens is counted in `tally`.
private final class CloudKitObserverTallyStorage: Storage, @unchecked Sendable {
    let base: any Storage
    let tally: CloudKitStreamTally

    init(base: any Storage, tally: CloudKitStreamTally) {
        self.base = base
        self.tally = tally
    }

    var configuration: EstateConfiguration { base.configuration }
    var rowStore: any RowStore { base.rowStore }
    var blobStore: any BlobStore { base.blobStore }
    var auditLog: any AuditLog { base.auditLog }
    var observer: any StorageObserver { CloudKitTallyingObserver(upstream: base.observer, tally: tally) }
    var datasetStore: any DatasetStore { get throws { try base.datasetStore } }
    var encryptionPending: Bool { base.encryptionPending }
    func open(schema: SchemaDeclaration) async throws { try await base.open(schema: schema) }
    func openExisting(schema: SchemaDeclaration) async throws { try await base.openExisting(schema: schema) }
    func openExistingForUpgrade(schema: SchemaDeclaration) async throws { try await base.openExistingForUpgrade(schema: schema) }
    func close() async { await base.close() }
    func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        try await base.captureInventorySnapshot(limits: limits)
    }
    func currentSchemaVersion() async throws -> Int { try await base.currentSchemaVersion() }
    func currentSchemaVersion(for kitID: String) async throws -> Int { try await base.currentSchemaVersion(for: kitID) }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await base.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    func migrate(to schema: SchemaDeclaration) async throws { try await base.migrate(to: schema) }
    func tableExists(_ name: String) async throws -> Bool { try await base.tableExists(name) }
    func withBulkWrites<T: Sendable>(_ body: @Sendable () async throws -> T) async throws -> T {
        try await base.withBulkWrites(body)
    }
    func withDeferredCheckpoints<T: Sendable>(
        walPages: Int, _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await base.withDeferredCheckpoints(walPages: walPages, body)
    }
    func transaction<T: Sendable>(isolation: IsolationLevel,
                                  _ block: @Sendable (any StorageTransaction) async throws -> T) async throws -> T {
        try await base.transaction(isolation: isolation, block)
    }
}

@Suite("CloudKit: a released engine ends its observer streams")
struct CloudKitEngineDropTests {

    private func makeManifest() -> SyncManifest {
        SyncManifest(
            kitID: "TestKit",
            schemaVersion: 1,
            zoneIdentifier: "zone-test",
            tables: [SyncedTable(name: "items", primaryKeyColumn: "id",
                                 conflictPolicy: .lastWriterWinsByHLC)]
        )
    }

    /// Poll for at most 30 seconds, in 20 ms steps, until every observed stream has
    /// terminated. Returns as soon as the counts match; the bound only ends a failure.
    private func waitForTermination(_ tally: CloudKitStreamTally) async throws {
        let deadline = ContinuousClock.now.advanced(by: .seconds(30))
        while tally.terminated < tally.observed && ContinuousClock.now < deadline {
            try await Task.sleep(for: .milliseconds(20))
        }
    }

    @Test("a released enabled engine terminates every observer stream it opened, with no disable")
    func releasedEnabledEngineTerminatesObserverStreams() async throws {
        // Pins: releasing an enabled engine without disable() ends the observer streams
        // it opened. The state actor's deinit cancels each observer Task, and the
        // cancelled Task stops iterating, which terminates its stream.
        let tally = CloudKitStreamTally()
        let base = try await TwoEstateFixture.makeStorage()
        let storage = CloudKitObserverTallyStorage(base: base, tally: tally)
        var engine: CloudKitSyncEngine? = CloudKitSyncEngine(containerIdentifier: nil)
        await engine?.stateActor.setTestDatabase(CloudZoneFake())
        try await engine?.enable(manifest: makeManifest(), storage: storage)
        try #require(tally.observed == 1, "one non-pull-only table opens one observer stream")

        engine = nil
        try await waitForTermination(tally)
        #expect(tally.terminated == tally.observed,
                "every observer stream the released engine opened must terminate")
    }

    @Test("a disabled engine terminates every observer stream it opened, once released")
    func disableThenReleaseTerminatesObserverStreams() async throws {
        // Pins: disable() followed by release leaves no observer subscription.
        // disable() cancels each observer Task, which ends its stream, and the deinit
        // that follows has no Task left to cancel.
        let tally = CloudKitStreamTally()
        let base = try await TwoEstateFixture.makeStorage()
        let storage = CloudKitObserverTallyStorage(base: base, tally: tally)
        var engine: CloudKitSyncEngine? = CloudKitSyncEngine(containerIdentifier: nil)
        await engine?.stateActor.setTestDatabase(CloudZoneFake())
        try await engine?.enable(manifest: makeManifest(), storage: storage)
        try #require(tally.observed == 1, "one non-pull-only table opens one observer stream")

        try await engine?.disable()
        engine = nil
        try await waitForTermination(tally)
        #expect(tally.terminated == tally.observed,
                "disable() must end every observer stream before the engine is released")
    }
}
