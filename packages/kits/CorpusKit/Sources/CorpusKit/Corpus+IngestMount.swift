// Corpus+IngestMount.swift
//
// Mount of the Corpus ingest queue and its encode and import drain workers
// (overview: Corpus+IngestEnqueue.swift).

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import QueueKit

public extension Corpus {

    func mountIngestQueue() async throws {
        guard ingestQueue == nil else { return }
        let backend: any QueueBackend
        var newLease: DrainLease? = nil

        let cfg = storage.configuration
        if case .sqlite = cfg.backend {
            let siblingCfg = try cfg.queueSibling(filename: "queue.sqlite")
            let qs = try SQLiteStorage(configuration: siblingCfg)
            try await PersistenceKitBackend.openSchema(on: qs)
            backend = PersistenceKitBackend(storage: qs)

            let estateDir = siblingCfg.backend.sqliteURLForShards!.deletingLastPathComponent()
            newLease = DrainLease(
                directory: estateDir,
                stream: "encode",
                instanceToken: "\(ObjectIdentifier(self))"
            )
            importDrainLease = DrainLease(
                directory: estateDir,
                stream: "import",
                instanceToken: "\(ObjectIdentifier(self))"
            )
            let importQS = try SQLiteStorage(configuration: siblingCfg)
            try await PersistenceKitBackend.openSchema(on: importQS)
            let importBackend = PersistenceKitBackend(storage: importQS)
            let iq = QueueKit(backend: importBackend)
            iq.estateTag = "corpus_import"
            importQueue = iq
        } else {
            let qs = InMemoryStorage(configuration: EstateConfiguration(
                estateID: Self.ingestQueueStoreID,
                backend: .inMemory))
            try await PersistenceKitBackend.openSchema(on: qs)
            backend = PersistenceKitBackend(storage: qs)
        }
        let queue = QueueKit(backend: backend)
        queue.estateTag = "corpus_encode"
        ingestQueue = queue
        drainLease = newLease

        let worker = Task { [weak self] in
            var state = DrainLoopState()
            while !Task.isCancelled {
                guard let next = await self?.ingestDrainPass(state) else { return }
                state = next.state
                if next.pause > .zero { try? await Task.sleep(for: next.pause) }
            }
        }
        ingestDrainWorker = worker

        let importWorker = Task { [weak self] in
            var state = DrainLoopState()
            while !Task.isCancelled {
                guard let next = await self?.importDrainPass(state) else { return }
                state = next.state
                if next.pause > .zero { try? await Task.sleep(for: next.pause) }
            }
        }
        importDrainWorker = importWorker
        let duty = BM25RebuildDuty(queue: queue, gate: claimGate, store: invertedIndex)
        rebuildDuty = duty
        await duty.mount(on: invertedIndex)
    }

    /// Fixed estate identity for the transient in-memory ingest-queue backend.
    /// The backend is per-Corpus and never shared, so the id is cosmetic; a
    /// constant avoids UUID() nondeterminism in the engine. InMemory estates do not persist,
    /// so cross-session identity does not matter.
    private static var ingestQueueStoreID: UUID {
        // swiftlint:disable:next force_unwrapping — compile-time constant UUID literal
        UUID(uuidString: "C0B0C0DE-0000-0000-0000-000000000000")!
    }
}
