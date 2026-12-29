// ContentDrainBusyStoreTests fixtures shared by the split files of the suite declared in ContentDrainBusyStoreTests.swift.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import SubstrateTypes
import Synchronization
import Testing
import CorpusKitTestSupport
@testable import CorpusKit

extension ContentDrainBusyStoreTests {
    /// The fixture's engine, named for the call sites in the suite's tests.
    func engine(_ f: BusyFixture) -> CorpusContentEngine { f.engine }

    /// The error a busy SQLite store surfaces through the storage layer: the
    /// `sqlite3_errmsg` text for SQLITE_BUSY, wrapped as a backend error.
    static let busyStoreError = StorageError.backendError(underlying: "step: database is locked")

    /// A failure that is not contention: the attempt limit applies.
    static let brokenStoreError = StorageError.backendError(underlying: "step: disk I/O error")

    /// Counts hook invocations across the drain's task boundaries.
    final class CallCounter: @unchecked Sendable {
        private let lock = NSLock()
        private var value = 0
        let changes = AsyncStream<Void>.makeStream(bufferingPolicy: .bufferingNewest(1))
        /// Increment and return the count BEFORE this call.
        func next() -> Int {
            lock.lock(); defer { lock.unlock() }
            defer {
                value += 1
                changes.continuation.yield(())
            }
            return value
        }
        var count: Int { lock.lock(); defer { lock.unlock() }; return value }
    }

    struct BusyFixture {
        let engine: CorpusContentEngine
        let store: CorpusDocumentStore
        let queue: QueueKit
        let record: CorpusContentRecord
        let now = Date(timeIntervalSinceReferenceDate: 1_500_000)

        static func make(id: String = "drawer-busy", mountWorker: Bool = false) async throws -> BusyFixture {
            let storage = InMemoryStorage(
                configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    #if CORPUSKIT_STANDALONE_PASSAGES
            try await migrateStandaloneProfile(storage)
    #else
            try await migrateStandaloneProfile(storage)
    #endif
            let store = CorpusDocumentStore(storage: storage)
            let record = try await store.put(
                "busy store fixture text", id: id,
                now: Date(timeIntervalSinceReferenceDate: 1_500_000))
            let engine = try await CorpusContentEngine(
                storage: storage,
                configuration: try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent),
                source: store)
            let queueStorage = InMemoryStorage(
                configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
            try await PersistenceKitBackend.openSchema(on: queueStorage)
            let queue = QueueKit(backend: PersistenceKitBackend(storage: queueStorage))
            if mountWorker {
                try await engine.mountIngestQueue()
            } else {
                await engine._testInstallQueue(queue)
            }
            return BusyFixture(engine: engine, store: store, queue: queue, record: record)
        }

        func enqueueUpsert(at offset: TimeInterval = 0) async throws {
            try await engine.enqueueChange(
                .upsert(id: record.id, revision: record.revision, digest: record.digest),
                cursor: nil, writeInstant: now.addingTimeInterval(offset))
        }

        func depth() async throws -> (pending: Int, inFlight: Int) {
            try await engine.ingestQueueDepth()
        }

        func completedCount() async throws -> Int {
            try await queue.completed(streamID: CorpusContentEngine.encodeStreamID).count
        }

        func isIndexed() async throws -> Bool {
            try await engine.indexedContentIDs().contains(record.id)
        }
    }

    /// The engine's process-local drain progress counter.
    func drainProgress(_ f: BusyFixture) -> UInt64 {
        f.engine.ingestDrainProgress.withLock { $0.completed }
    }

    /// How a bounded drain wait ended, mapped inside the waiting task.
    enum DrainWaitOutcome: Sendable, Equatable {
        case drained
        case timedOut
        case failed(String)
        case stillWaiting
    }
}

extension CorpusContentEngine {
    /// Install a queue without mounting the drain worker, so a test drives
    /// each pass by hand.
    fileprivate func _testInstallQueue(_ queue: QueueKit) {
        ingestQueue = queue
    }
}
