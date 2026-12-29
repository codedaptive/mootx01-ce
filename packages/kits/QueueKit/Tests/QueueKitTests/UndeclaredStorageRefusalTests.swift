// UndeclaredStorageRefusalTests.swift
//
// The S-205 opening contract for the PersistenceKit backend (S-197): a Storage
// refuses every row operation on a table that was not declared on that
// instance, and QueueKit surfaces that refusal as a QueueError, never as a raw
// StorageError and never as an empty queue, a zero count or nil.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
@testable import QueueKit
import QueueKitSharedTestSupport

/// States the S-205 opening contract on the Swift port.
///
/// Every test mounts `PersistenceKitBackend(storage:)` on an InMemory storage on
/// which `PersistenceKitBackend.openSchema(on:)` was never called, so
/// `queuekit_jobs` is undeclared there. InMemory already refuses row operations
/// on an unknown table (`StorageError.invalidQuery`, "... table queuekit_jobs
/// not found"), so these vectors are real today, before PersistenceKit push 2
/// makes every backend refuse an undeclared table.
///
/// The mapping each test asserts:
/// - `write` and `writeBatch` (and the facade's `send` forms): a storage
///   failure is `QueueError.writeFailed(underlying:)` carrying the StorageError.
/// - every other backend op, every `QueueCheckpointStore` op, and the facade's
///   reads, drains, replies and `awaitDrain` forms: `QueueError.backendUnavailable(detail:)`, whose
///   detail is the StorageError's description and names `queuekit_jobs`.
///
/// The last test is the positive half: after `openSchema(on:)` on the same
/// instance, write and pendingCount succeed.
@Suite("Undeclared-storage refusal (S-205 opening contract)", .timeLimit(.minutes(1)))
struct UndeclaredStorageRefusalTests {

    // MARK: - Fixtures

    /// An InMemory storage on which QueueKitSchema is never opened.
    func makeUnopenedStorage() -> InMemoryStorage {
        InMemoryStorage(
            configuration: EstateConfiguration(
                estateID: UUID(),
                backend: .inMemory))
    }

    func makeBackend() -> PersistenceKitBackend {
        PersistenceKitBackend(storage: makeUnopenedStorage())
    }

    func makeStore() throws -> QueueCheckpointStore {
        try QueueCheckpointStore(queue: QueueKit(backend: makeBackend()))
    }

    let stream = StreamID(rawValue: "s")
    let stamp = HLC(physicalTime: 1, logicalCount: 0, nodeID: 1)

    /// Asserts `body` throws `QueueError.backendUnavailable` whose detail names
    /// the undeclared table. Records the actual error otherwise, so a raw
    /// StorageError escaping is visible in the failure line.
    func expectBackendUnavailable(
        _ op: String,
        sourceLocation: SourceLocation = #_sourceLocation,
        _ body: () async throws -> Void
    ) async {
        do {
            try await body()
            Issue.record("\(op): returned without throwing; expected QueueError.backendUnavailable",
                         sourceLocation: sourceLocation)
        } catch QueueError.backendUnavailable(let detail) {
            #expect(detail.contains(queueKitTableName),
                    "\(op): backendUnavailable detail does not name \(queueKitTableName): \(detail)",
                    sourceLocation: sourceLocation)
        } catch {
            Issue.record("\(op): expected QueueError.backendUnavailable, got \(type(of: error)): \(error)",
                         sourceLocation: sourceLocation)
        }
    }

    /// Asserts `body` throws `QueueError.writeFailed` whose underlying error is
    /// the StorageError the storage raised.
    func expectWriteFailed(
        _ op: String,
        sourceLocation: SourceLocation = #_sourceLocation,
        _ body: () async throws -> Void
    ) async {
        do {
            try await body()
            Issue.record("\(op): returned without throwing; expected QueueError.writeFailed",
                         sourceLocation: sourceLocation)
        } catch QueueError.writeFailed(let underlying) {
            #expect(underlying is StorageError,
                    "\(op): writeFailed underlying is \(type(of: underlying)), not StorageError",
                    sourceLocation: sourceLocation)
        } catch {
            Issue.record("\(op): expected QueueError.writeFailed, got \(type(of: error)): \(error)",
                         sourceLocation: sourceLocation)
        }
    }

    // MARK: - PersistenceKitBackend: writes -> writeFailed

    @Test func backendWriteIsWriteFailed() async {
        let backend = makeBackend()
        await expectWriteFailed("write") { try await backend.write(indexedJob(0, stream: "s")) }
    }

    @Test func backendWriteBatchIsWriteFailed() async {
        let backend = makeBackend()
        await expectWriteFailed("writeBatch") { _ = try await backend.writeBatch([indexedJob(0, stream: "s"), indexedJob(1, stream: "s")]) }
    }

    // MARK: - PersistenceKitBackend: every other op -> backendUnavailable

    @Test func backendPendingCountIsBackendUnavailable() async {
        let backend = makeBackend()
        await expectBackendUnavailable("pendingCount") { _ = try await backend.pendingCount() }
    }

    @Test func backendPendingCountStreamIsBackendUnavailable() async {
        let backend = makeBackend()
        await expectBackendUnavailable("pendingCount(stream:)") { _ = try await backend.pendingCount(stream: stream) }
    }

    @Test func backendDrainAvailableIsBackendUnavailable() async {
        let backend = makeBackend()
        await expectBackendUnavailable("drainAvailable(limit:)") { _ = try await backend.drainAvailable(limit: 10) }
    }

    @Test func backendDrainAvailableStreamIsBackendUnavailable() async {
        let backend = makeBackend()
        await expectBackendUnavailable("drainAvailable(stream:limit:)") {
            _ = try await backend.drainAvailable(stream: stream, limit: 10)
        }
    }

    @Test func backendCompleteIsBackendUnavailable() async {
        let backend = makeBackend()
        await expectBackendUnavailable("complete") {
            try await backend.complete(JobID.generate(), status: .done, artifacts: [])
        }
    }

    @Test func backendCompleteBatchIsBackendUnavailable() async {
        let backend = makeBackend()
        await expectBackendUnavailable("completeBatch") {
            _ = try await backend.completeBatch([(jobID: JobID.generate(), status: .done)])
        }
    }

    @Test func backendCompleteSessionIsBackendUnavailable() async {
        let backend = makeBackend()
        await expectBackendUnavailable("completeSession") {
            _ = try await backend.completeSession(SessionID.mint(), status: .done)
        }
    }

    @Test func backendWatchIsBackendUnavailable() async {
        let backend = makeBackend()
        await expectBackendUnavailable("watch") {
            try await backend.watch { _, _ in }
        }
    }

    @Test func backendReclaimInFlightIsBackendUnavailable() async {
        let backend = makeBackend()
        await expectBackendUnavailable("reclaimInFlight(stream:)") {
            _ = try await backend.reclaimInFlight(stream: stream)
        }
    }

    @Test func backendReleaseJobsIsBackendUnavailable() async {
        let backend = makeBackend()
        await expectBackendUnavailable("releaseJobs") { _ = try await backend.releaseJobs([JobID.generate()]) }
    }

    @Test func backendInFlightIsBackendUnavailable() async {
        let backend = makeBackend()
        await expectBackendUnavailable("inFlight") { _ = try await backend.inFlight() }
    }

    @Test func backendInFlightCountIsBackendUnavailable() async {
        let backend = makeBackend()
        await expectBackendUnavailable("inFlightCount") { _ = try await backend.inFlightCount() }
    }

    @Test func backendInFlightCountStreamIsBackendUnavailable() async {
        let backend = makeBackend()
        await expectBackendUnavailable("inFlightCount(stream:)") { _ = try await backend.inFlightCount(stream: stream) }
    }

    @Test func backendOutstandingCountIsBackendUnavailable() async {
        let backend = makeBackend()
        await expectBackendUnavailable("outstandingCount") { _ = try await backend.outstandingCount() }
    }

    @Test func backendOutstandingCountStreamIsBackendUnavailable() async {
        let backend = makeBackend()
        await expectBackendUnavailable("outstandingCount(stream:)") {
            _ = try await backend.outstandingCount(stream: stream)
        }
    }

    @Test func backendCompletedIsBackendUnavailable() async {
        let backend = makeBackend()
        await expectBackendUnavailable("completed(streamID:)") { _ = try await backend.completed(streamID: nil) }
    }

    /// limit > 0, so the purge reaches storage: the refusal surfaces and is
    /// never a silent 0 (QUEUEKIT_SPEC B-10).
    @Test func backendPurgeCompletedIsBackendUnavailable() async {
        let backend = makeBackend()
        await expectBackendUnavailable("purgeCompleted") {
            _ = try await backend.purgeCompleted(stream: stream, submittedBefore: Date(timeIntervalSince1970: 1_700_000_000), limit: 10)
        }
    }

    @Test func backendLiveJobsIsBackendUnavailable() async {
        let backend = makeBackend()
        await expectBackendUnavailable("liveJobs(stream:)") { _ = try await backend.liveJobs(stream: stream) }
    }

    // MARK: - QueueKit facade over the backend

    @Test func facadeSendIsWriteFailed() async {
        let queue = QueueKit(backend: makeBackend())
        await expectWriteFailed("QueueKit.send") { try await queue.send(indexedJob(0, stream: "s")) }
    }

    @Test func facadeSendBatchIsWriteFailed() async {
        let queue = QueueKit(backend: makeBackend())
        await expectWriteFailed("QueueKit.send(batch:)") { _ = try await queue.send(batch: [indexedJob(0, stream: "s"), indexedJob(1, stream: "s")]) }
    }

    @Test func facadeDrainIsBackendUnavailable() async {
        let queue = QueueKit(backend: makeBackend())
        await expectBackendUnavailable("QueueKit.drain(limit:)") { _ = try await queue.drain(limit: 10) }
    }

    @Test func facadeDrainStreamIsBackendUnavailable() async {
        let queue = QueueKit(backend: makeBackend())
        await expectBackendUnavailable("QueueKit.drain(stream:limit:)") {
            _ = try await queue.drain(stream: stream, limit: 10)
        }
    }

    @Test func facadeReplyIsBackendUnavailable() async {
        let queue = QueueKit(backend: makeBackend())
        await expectBackendUnavailable("QueueKit.reply(to:)") {
            try await queue.reply(to: JobID.generate(), status: .done, artifacts: [])
        }
    }

    @Test func facadeReplySessionIsBackendUnavailable() async {
        let queue = QueueKit(backend: makeBackend())
        await expectBackendUnavailable("QueueKit.reply(session:)") {
            _ = try await queue.reply(session: SessionID.mint(), status: .done)
        }
    }

    @Test func facadeAwaitDrainIsBackendUnavailable() async {
        let queue = QueueKit(backend: makeBackend())
        // The first poll fails, so neither duration is waited out.
        await expectBackendUnavailable("QueueKit.awaitDrain") {
            try await queue.awaitDrain(pollInterval: .milliseconds(1), timeout: .milliseconds(50))
        }
    }

    @Test func facadeAwaitDrainStreamIsBackendUnavailable() async {
        let queue = QueueKit(backend: makeBackend())
        // The first poll fails, so neither duration is waited out.
        await expectBackendUnavailable("QueueKit.awaitDrain(stream:)") {
            try await queue.awaitDrain(stream: stream, pollInterval: .milliseconds(1),
                                       timeout: .milliseconds(50))
        }
    }

    // MARK: - QueueCheckpointStore: every op -> backendUnavailable

    @Test func checkpointReadIsBackendUnavailable() async throws {
        let store = try makeStore()
        await expectBackendUnavailable("checkpoint read") {
            _ = try await store.read(id: JobID(rawValue: "state"), stream: stream)
        }
    }

    @Test func checkpointCompareAndSwapIsBackendUnavailable() async throws {
        let store = try makeStore()
        await expectBackendUnavailable("checkpoint compareAndSwap") {
            _ = try await store.compareAndSwap(id: JobID(rawValue: "state"), stream: stream,
                                               expected: nil, payload: Data("x".utf8), stamp: stamp)
        }
    }

    @Test func checkpointCommitIsBackendUnavailable() async throws {
        let store = try makeStore()
        let write = QueueCheckpointWrite(id: JobID(rawValue: "state"), stream: stream,
                                         precondition: .payload(nil), payload: Data("x".utf8))
        await expectBackendUnavailable("checkpoint commit") {
            _ = try await store.commit([write], stamp: stamp)
        }
    }

    @Test func checkpointDeleteIsBackendUnavailable() async throws {
        let store = try makeStore()
        await expectBackendUnavailable("checkpoint delete") {
            _ = try await store.delete(id: JobID(rawValue: "state"), stream: stream)
        }
    }

    @Test func checkpointPayloadsIsBackendUnavailable() async throws {
        let store = try makeStore()
        await expectBackendUnavailable("checkpoint payloads(stream:)") {
            _ = try await store.payloads(stream: stream)
        }
    }

    @Test func checkpointPayloadsPrefixIsBackendUnavailable() async throws {
        let store = try makeStore()
        await expectBackendUnavailable("checkpoint payloads(stream:idPrefix:)") {
            _ = try await store.payloads(stream: stream, idPrefix: "st")
        }
    }

    @Test func checkpointPayloadsByIDIsBackendUnavailable() async throws {
        let store = try makeStore()
        await expectBackendUnavailable("checkpoint payloadsByID") {
            _ = try await store.payloadsByID(stream: stream, ids: [JobID(rawValue: "state")])
        }
    }

    @Test func checkpointHasCheckpointIsBackendUnavailable() async throws {
        let store = try makeStore()
        await expectBackendUnavailable("checkpoint hasCheckpoint") {
            _ = try await store.hasCheckpoint(stream: stream, idPrefix: "st")
        }
    }

    // MARK: - Positive half: opening the schema on the same instance

    @Test func openSchemaOnSameInstanceThenWriteAndCountSucceed() async throws {
        let storage = makeUnopenedStorage()
        try await PersistenceKitBackend.openSchema(on: storage)
        let backend = PersistenceKitBackend(storage: storage)
        try await backend.write(indexedJob(0, stream: "s"))
        #expect(try await backend.pendingCount() == 1)
    }
}
