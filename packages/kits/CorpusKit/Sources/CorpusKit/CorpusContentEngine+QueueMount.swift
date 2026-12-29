// CorpusContentEngine+QueueMount.swift
//
// Mount and drop of the engine's encode queue and drain worker
// (overview: CorpusContentEngine+QueueDrainPass.swift).

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import QueueKit

public extension CorpusContentEngine {

    #if DEBUG
    /// Install a nonblocking test observer and start a fresh observation window.
    internal func setDrainLeaseObserver(
        _ observer: (@Sendable (ContentDrainLeaseObservation) -> Void)?
    ) {
        drainLeaseObservation = ContentDrainLeaseObservation()
        drainLeaseObserver = observer
    }
    #endif

    /// Fixed store UUID for the in-memory queue backend (deterministic).
    private static var contentQueueStoreID: UUID {
        UUID(uuidString: "3D1FB0A5-52C6-4E7A-9B1B-6E1D5C0A7A42")!
    }

    /// A provider check opens only the queue, never the encode or BM25 workers.
    /// Its transient sibling must survive between engine opens on the same store.
    internal func contentQueue(forTraining: Bool) async throws -> QueueKit {
        let sibling: any Storage
        let cfg = storage.configuration
        if case .sqlite = cfg.backend {
            if let ingestQueue { return ingestQueue }
            sibling = try SQLiteStorage(configuration: cfg.queueSibling(filename: "queue.sqlite"))
        } else if forTraining {
            sibling = try CorpusProviderTrainDuty.transientSibling(for: storage)
        } else {
            sibling = InMemoryStorage(configuration: EstateConfiguration(
                estateID: Self.contentQueueStoreID, backend: .inMemory))
        }
        try await PersistenceKitBackend.openSchema(on: sibling)
        let queue = QueueKit(backend: PersistenceKitBackend(storage: sibling))
        queue.estateTag = "corpus_encode"
        return queue
    }

    /// Mount the content queue and start its encode and BM25 workers once.
    func mountIngestQueue() async throws {
        guard ingestQueue == nil else { return }
        let queue = try await contentQueue(forTraining: false)
        var newLease: DrainLease? = nil
        var committedQueue: PersistenceKitBackend? = nil
        if case .sqlite(let url, _) = storage.configuration.backend {
            committedQueue = try await Self.committedQueueReader(
                on: storage.configuration.queueSibling(filename: "queue.sqlite"))
            newLease = DrainLease(
                directory: url.deletingLastPathComponent(),
                stream: "encode",
                instanceToken: "\(ObjectIdentifier(self))")
        }
        guard ingestQueue == nil else { return }
        ingestQueue = queue
        ingestCommittedQueue = committedQueue
        drainLease = newLease
        #if DEBUG
        drainLeaseObservation = ContentDrainLeaseObservation()
        #endif

        ingestDrainWorker = Task { [weak self] in
            var state = DrainLoopState()
            while !Task.isCancelled {
                guard let next = await self?.contentDrainPass(state) else { return }
                state = next.state
                if next.pause > .zero { try? await Task.sleep(for: next.pause) }
            }
        }
        let duty = BM25RebuildDuty(queue: queue, gate: claimGate, store: invertedIndex)
        rebuildDuty = duty
        await duty.mount(on: invertedIndex)
    }

    func dropIngestQueue() async {
        ingestDrainWorker?.cancel()
        await rebuildDuty?.stop()
        rebuildDuty = nil
        _ = await ingestDrainWorker?.value
        ingestDrainWorker = nil
        drainLease?.release()
        drainLease = nil
        ingestQueue = nil
        ingestCommittedQueue = nil
    }

    /// Open a second connection to the SQLite queue file at `configuration`. It
    /// only reads, and SQLite shows another connection's rows only once they
    /// commit, so its counts are the committed queue state. `openExisting`
    /// registers the declaration without DDL; the queue's own opener created it.
    internal static func committedQueueReader(on configuration: EstateConfiguration) async throws -> PersistenceKitBackend {
        let reader = try SQLiteStorage(configuration: configuration)
        try await reader.openExisting(schema: QueueKitSchema.declaration())
        return PersistenceKitBackend(storage: reader)
    }

    /// Install (or clear) the `onEncoded` coordination callback. The second
    /// parameter is the queue session id that tagged the drain unit's batch
    /// claim — the A2 encode-completion marker's `session=<id>` bracket. The
    /// third is the encode-end instant, read once from `drainClock` after the
    /// unit's batch commits (S-521).
    func setOnEncoded(_ callback: (@Sendable ([String], String, Date) async -> Void)?) {
        onEncoded = callback
    }
}
