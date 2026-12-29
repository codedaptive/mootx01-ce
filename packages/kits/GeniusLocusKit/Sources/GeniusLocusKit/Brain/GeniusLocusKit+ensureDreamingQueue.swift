// GeniusLocusKit+ensureDreamingQueue.swift — per-estate dreaming queue lifecycle.
//
// The lifecycle is:
//   - `ensureDreamingQueue(for:)` — lazy-mount and cache the handle's queue (this file).
//   - `sendRecallQueueJob` (GeniusLocusKit+sendRecallQueueJob.swift) — the one send path for the
//     recall's two jobs: `enqueueDreamingItem` (stream "dreaming", ≥ 2 distinct ids) and
//     `enqueueRecallTraceJob` (stream "recall-trace"). Frozen external recalls queue neither.
//   - `writeRecallTraceJobs` (GeniusLocusKit+writeRecallTraceJobs.swift) — the trace writer and the
//     readers' drain claim the "recall-trace" stream and move its rows into `recall_trace`.
//
// Backend selection mirrors `ensureScheduler` (GeniusLocusKit+ensureScheduler.swift):
//   - Non-frozen SQLite estate → shared encrypted queue.sqlite beside the estate.
//   - Frozen handle or other backend → transient in-memory queue.
// A handle not in the registry is not open on this kit (closed, closing, or
// never opened): it throws `estateNotOpen` and nothing is cached for it, also
// when a close, or a close and reopen, lands while the queue is being opened.
//
// HLC node_id derivation: first four UUID bytes big-endian → UInt32 bit-cast
// to Int32; deterministic across restarts.
//
// The dreaming lease is a drainer concern and is not acquired here. A durable
// mount takes each duty stream's claim lease once, only to reclaim the claims
// of a dead process (`reclaimDutyClaims`). No drain loop lives here.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitInMemory
import QueueKit
import SubstrateTypes
import LocusKit

internal extension GeniusLocusKit {
    /// Lazy-mount the per-estate dreaming queue and its HLC generator.
    ///
    /// Called by queue consumers and qualifying non-frozen external recalls.
    /// Subsequent calls return the queue cached for the handle.
    ///
    /// Backend selection (mirrors `ensureScheduler` for signals):
    ///   - Non-frozen SQLite estate → `cfg.queueSibling("queue.sqlite")` backed by
    ///     `SQLiteStorage` → `PersistenceKitBackend`. Same encrypted sibling
    ///     the encode and signals streams share — one queue, three streams.
    ///   - Frozen handle or other backend → transient `InMemoryStorage`-backed
    ///     backend. Frozen handles never derive or open the queue sibling.
    ///
    /// A handle not in the registry (closed, never opened on this kit, or
    /// mid-close: `close` drops the registry entry first and the storage
    /// last) throws `GeniusLocusKitError.estateNotOpen` before anything is
    /// built. The actor is reentrant, so a `close`, or a close and reopen, can
    /// run during the awaits below: before the cache writes the handle must
    /// still be registered and the same open (`isStillOpen`), or the queue opened is
    /// closed and dropped and `estateNotOpen` thrown before the cache writes.
    /// Either way no queue or HLC generator outlives the open it was built for.
    ///
    /// HLC nodeID derivation (mirrors `ensureScheduler`):
    ///   Assemble the first four UUID bytes big-endian into a UInt32, then
    ///   bit-cast to Int32.
    ///
    /// SQLite open or schema failure is logged via OSLog and falls back to a
    /// transient in-memory backend. The enqueue caller catches queue errors.
    ///
    /// Once per mount of the durable queue, after it is cached, the duty
    /// claims a dead process left in flight are reclaimed (`reclaimDutyClaims`:
    /// a stream whose claim lease another live holder has is left alone).
    /// Non-fatal. Frozen, in-memory and degraded queues do not run it.
    ///
    /// - Throws: `GeniusLocusKitError.estateNotOpen` for a handle not in the
    ///   registry or closed and reopened meanwhile; otherwise if the transient
    ///   in-memory queue's schema cannot be opened.
    func ensureDreamingQueue(for handle: EstateHandle) async throws -> (queue: QueueKit, hlc: HLCGenerator) {
        let storage = try openStorage(handle)
        let openGeneration = derivedRebuildGenerations[handle] // read before any await
        if let q = dreamingQueues[handle], let h = dreamingHLCs[handle] {
            return (q, h)
        }

        // Same nodeID formula as `ensureScheduler`.
        let b = handle.estateUUID.uuid
        let nodeID = Int32(bitPattern:
            (UInt32(b.0) << 24) | (UInt32(b.1) << 16) | (UInt32(b.2) << 8) | UInt32(b.3))
        let hlc = HLCGenerator(nodeID: nodeID)

        let cfg = storage.configuration
        let queue: QueueKit
        let queueStorage: any Storage
        var durable = false

        if !matrixFrozenHandles.contains(handle), case .sqlite = cfg.backend {
            // Persistent estate: open the shared queue.sqlite sibling (same file
            // the encode and signals streams use). One queue carries many isolated streams.
            // Decision 7. The sibling cfg carries the estate's encryption key so the
            // dreaming payloads (which include drawer ids) are encrypted at rest.
            do {
                let siblingCfg = try cfg.queueSibling(filename: "queue.sqlite")
                let qs = try SQLiteStorage(configuration: siblingCfg)
                try await PersistenceKitBackend.openSchema(on: qs)
                let backend = PersistenceKitBackend(storage: qs)
                queue = QueueKit(backend: backend)
                queueStorage = qs
                queue.estateTag = "dreaming"
                durable = true
            } catch {
                // SQLite open or schema failure: degrade to transient in-memory backend.
                // The dreaming lane becomes non-durable for this session; the recall
                // result is unaffected. The next open() will retry.
                GLKLog.kit.error(
                    "DreamingQueueAPI: failed to open queue.sqlite for dreaming (estate \(handle.estateUUID, privacy: .public)): \(error.localizedDescription, privacy: .public) — degrading to transient backend"
                )
                let qs = InMemoryStorage(configuration: EstateConfiguration(
                    estateID: cfg.estateID, backend: .inMemory))
                try await PersistenceKitBackend.openSchema(on: qs)
                let backend = PersistenceKitBackend(storage: qs)
                queue = QueueKit(backend: backend)
                queueStorage = qs
                queue.estateTag = "dreaming_inmemory"
            }
        } else {
            // Frozen handle, InMemory or PostgreSQL estate: transient backend,
            // no crash recovery or cross-process concerns. The store ID is the
            // configuration's `estateID`, for diagnostic correlation without a
            // nondeterministic UUID() at mount time. It only
            // labels this transient store and need not stay stable across opens: on
            // PostgreSQL `estateID` is minted per open and is not the estate's identity,
            // which is the manifest `estate_uuid` (R-25). On a PostgreSQL estate its
            // readers are this store ID, the signal queue's store ID and the
            // `EstatePreferenceTable` fallback audit ID.
            let qs = InMemoryStorage(configuration: EstateConfiguration(
                estateID: cfg.estateID, backend: .inMemory))
            try await PersistenceKitBackend.openSchema(on: qs)
            let backend = PersistenceKitBackend(storage: qs)
            queue = QueueKit(backend: backend)
            queueStorage = qs
            queue.estateTag = "dreaming_inmemory"
        }

        guard isStillOpen(handle, since: openGeneration) else {
            await queueStorage.close()
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        if let cachedQueue = dreamingQueues[handle], let cachedHLC = dreamingHLCs[handle] {
            await queueStorage.close()
            return (cachedQueue, cachedHLC)
        }
        dreamingQueues[handle] = queue
        dreamingHLCs[handle] = hlc
        if durable { await reclaimDutyClaims(handle, queue: queue) }
        return (queue, hlc)
    }
}
