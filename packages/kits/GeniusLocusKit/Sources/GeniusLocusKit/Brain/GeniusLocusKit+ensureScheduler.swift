import Foundation
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated, byte-identical
// Swift+Rust implementations of every primitive listed in
// docs/engineering/HARNESS_REFERENCE.md. If you
// need SimHash, Hamming, OR-reduce, Fingerprint256 ops, HammingNN
// top-K, HLC, AuditGate, MatrixDecay, AuditLogFold, Bradley-Terry,
// NMF, FFT, eigenvalue centrality, or any other substrate primitive,
// it's already in SubstrateTypes / SubstrateKernel / SubstrateML.
// Specs: SUBSTRATETYPES_SPEC, SUBSTRATEKERNEL_SPEC and SUBSTRATEML_SPEC.
// Drift is caught by `make harness-validate-vectors`.
// ─────────────────────────────────────────────────────────────────
import SubstrateTypes
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import QueueKit

public extension GeniusLocusKit {
    // MARK: - Internals

    /// Lazy-mint the per-estate scheduler. The GLK actor isolates
    /// access to `schedulers`, so first-call concurrency is safe.
    ///
    /// Selects the queue backend based on the handle's frozen state and
    /// the estate's storage configuration:
    ///   - Non-frozen SQLite estate → the shared encrypted `queue.sqlite` sibling,
    ///     derived via `EstateConfiguration.queueSibling("queue.sqlite")`.
    ///     Signal jobs are durable across process restarts.
    ///   - Frozen handle, other backend or absent storage → transient in-memory
    ///     backend cached for the handle. A frozen handle never derives or opens
    ///     the queue sibling.
    ///
    /// Only the non-frozen SQLite lane supplies a `DrainLease` keyed `"signals"`
    /// to prevent processes from racing to claim jobs on the shared queue.
    /// Transient queues need no cross-process lease.
    ///
    /// - Throws: If the SQLite queue sibling cannot be derived, opened, or its schema
    ///   opened, or if the transient in-memory queue's schema cannot be opened.
    ///   `estateNotOpen` for a handle not in the registry (closed, never
    ///   opened on this kit, or mid-close), before any queue is opened; and
    ///   when a close, or a close and reopen, lands while the queue's schema
    ///   is being opened: that queue is closed and the scheduler not cached.
    internal func ensureScheduler(for handle: EstateHandle) async throws -> StandingSignalScheduler {
        if let existing = schedulers[handle] { return existing }
        _ = try estate(for: handle)
        let openGeneration = derivedRebuildGenerations[handle] // read before any await
        // The node id used by the scheduler's HLC generator is
        // derived from the estate handle's UUID so two estates on
        // one device produce distinguishable HLC streams. Stable per
        // handle so a scheduler opened from the same handle resumes
        // the same HLC family across restarts.
        // Assemble the first four UUID bytes big-endian into a UInt32, then
        // bit-cast to Int32. Each byte is widened to UInt32 BEFORE shifting —
        // shifting a UInt8 by 24/16/8 would mask the shift amount to the operand
        // width (24 & 7 == 0) and collapse to a single-byte value.
        let b = handle.estateUUID.uuid
        let nodeID = Int32(bitPattern:
            (UInt32(b.0) << 24) | (UInt32(b.1) << 16) | (UInt32(b.2) << 8) | UInt32(b.3))
        let hlc = HLCGenerator(nodeID: nodeID)
        let dispatcher = SchedulerDispatcher(kit: self)

        // Frozen handles use a transient queue regardless of estate durability.
        let queue: QueueKit
        let queueStorage: any Storage
        var signalDrainLease: DrainLease? = nil
        let cfg = storages[handle]?.configuration

        if !matrixFrozenHandles.contains(handle), case .sqlite = cfg?.backend {
            // Persistent estate: share the estate's `queue.sqlite` sibling
            // (same encrypted SQLite the encode stream uses). Signal jobs
            // become crash-durable — pending emissions survive a restart.
            // `queueSibling` is deterministic: same estate UUID → same path
            // and encryption key, so every process that re-opens this estate
            // mounts the same queue.sqlite.
            let siblingCfg = try cfg!.queueSibling(filename: "queue.sqlite")
            let qs = try SQLiteStorage(configuration: siblingCfg)
            queueStorage = qs
            try await PersistenceKitBackend.openSchema(on: qs)
            let backend = PersistenceKitBackend(storage: qs)
            queue = QueueKit(backend: backend)
            queue.estateTag = "signals"

            // Stream-keyed drain lease: prevents two processes from
            // racing to claim signal jobs on the same queue.sqlite.
            // Instance token = PID + handle's ObjectIdentifier so PID-reuse
            // after a crash does not impersonate the previous holder.
            let estateDir = siblingCfg.backend.sqliteURL!.deletingLastPathComponent()
            signalDrainLease = DrainLease(
                directory: estateDir,
                stream: "signals",
                instanceToken: "\(ObjectIdentifier(self))"
            )
        } else {
            // Frozen handle, InMemory or PostgreSQL estate, or absent storage:
            // transient queue, no crash recovery or cross-process lease.
            // The store ID is the configuration's `estateID`, else the handle's estate UUID, so
            // diagnostics correlate without a nondeterministic UUID(). It only
            // labels this transient store and need not stay stable across opens:
            // on PostgreSQL `estateID` is minted per open and is not the estate's
            // identity, which is the manifest `estate_uuid` (R-25). On a
            // PostgreSQL estate its readers are this store ID, the dreaming
            // queue's store ID and the `EstatePreferenceTable` fallback audit ID.
            let storeID = cfg?.estateID ?? handle.estateUUID
            let qs = InMemoryStorage(configuration: EstateConfiguration(
                estateID: storeID,
                backend: .inMemory))
            queueStorage = qs
            try await PersistenceKitBackend.openSchema(on: qs)
            let backend = PersistenceKitBackend(storage: qs)
            queue = QueueKit(backend: backend)
            queue.estateTag = "signals_inmemory"
        }

        let scheduler = StandingSignalScheduler(
            handle: handle,
            hlcGenerator: hlc,
            dispatcher: dispatcher,
            queue: queue,
            drainLease: signalDrainLease)
        // The schema open was an await. A close during it dropped this
        // estate's scheduler slot; caching now would leave a scheduler (and
        // its queue connection) for an estate that is gone, or hand the
        // earlier open's queue to a reopened one, so the queue is closed.
        guard isStillOpen(handle, since: openGeneration) else {
            await queueStorage.close()
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        schedulers[handle] = scheduler
        return scheduler
    }
}

private extension BackendConfiguration {
    /// Extract the SQLite file URL from a `.sqlite` backend.
    /// Returns nil for `.inMemory` and `.postgres` backends.
    /// Private to this file so the extension stays scoped here.
    var sqliteURL: URL? {
        if case let .sqlite(url, _) = self { return url }
        return nil
    }
}
