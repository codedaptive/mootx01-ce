// CorpusContentEngine.swift
//
// The canonical indexing and recall engine.
//
// The engine consumes the content boundary (`CorpusContentSource`) and
// keys EVERY derived row — BM25 postings, vector items, checkpoints — by
// the canonical content ID (the Drawer ID in attached mode). There is no
// chunk identity lane, no chunk-to-content translation map, and no copied
// text anywhere in the engine's storage:
//
//   - `.wholeContent` (the default and the ONLY attached policy): one
//     index unit per content row, keyed by the content ID itself. Recall
//     returns content IDs directly.
//   - standalone `.tokenWindows`: index units use a token window + overlap
//     UTF-8 RANGES over canonical text (`corpus_passages` rows — no
//     copied text). Passage hits AGGREGATE to the canonical ID; the range
//     is carried as evidence and never changes result identity.
//
// The engine resolves text BY ID at work time. Queue payloads
// (`ContentIndexJob`) carry id/revision/digest/cursor only; a job whose
// (revision, digest) no longer matches the CURRENT record is rejected
// with `staleRevision` and the checkpoint does not advance — a stale job
// can never overwrite a newer revision.
//
// The legacy `Chunk`/`Chunker`/`BundleStore` surface remains a 1.0
// standalone compatibility surface on the `Corpus` actor only; nothing
// here reaches it. Vector writes are exact-key scoped
// (`deleteVectors(keys:)` + upserts) and every representation this
// engine produces is claimed in the `VectorRepresentationClaims` ledger
// under the "corpus" consumer.
//
// This file holds the actor's stored properties, its deinit and its
// designated initializer, which extensions cannot hold; with their doc
// comments they pass the small-files limit. The rest of the engine lives in
// the CorpusContentEngine+<Part>.swift extensions beside this file.
//

import EngramLib
import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import SubstrateTypes
import SynapseKit
import Synchronization

// MARK: - Engine

/// The canonical-ID indexing/recall engine. One engine serves BOTH
/// operating modes; only the content source and the (validated)
/// configuration differ.
public actor CorpusContentEngine {
    #if DEBUG
    var _testBM25QueryInvocations = 0
    #endif

    // Internal (not private) so the queue extension in
    // CorpusContentEngine+QueueMount.swift can reach the estate configuration.
    let storage: any Storage

    let configuration: CorpusContentConfiguration
    // Package-visible so the queue drain worker resolves records at work time.
    package let source: any CorpusContentSource
    let invertedIndex: InvertedIndexStore
    package let vectorStore: VectorStore
    let basisStore: BasisStore
    let countsStore: CorpusProviderCountsStore
    let indexState: CorpusIndexStateStore
    let coverageStore: CorpusProviderCoverageStore
    let providerConfigurationStore: CorpusProviderConfigurationStore
    let claims: VectorRepresentationClaims
    package var slots: [Slot]
    /// The re-embed chunk size in force. Tests shrink it to exercise
    /// chunk boundaries on a small estate.
    package internal(set) var reembedChunkSize = CorpusContentEngine.defaultReembedChunkSize

    /// Pause while another process holds the drain lease. Tests shorten lease handoffs.
    package internal(set) var drainStandbyPause: Duration = .seconds(3)
    /// Seconds between drain lease refresh attempts; production uses QueueKit's interval.
    package internal(set) var leaseRefreshInterval: TimeInterval = DrainLease.heartbeatInterval

    /// Cumulative time of whole-content batches: the parallel embed phase, then
    /// the durable writes (BM25 + vectors + coverage + checkpoints). The
    /// re-embed bench differences two readings to split a pass.
    package internal(set) var batchEmbedTime: Duration = .zero
    package internal(set) var batchWriteTime: Duration = .zero

    /// Set after an ambiguous counts/checkpoint transaction failure. The next
    /// queue attempt must rehydrate the in-memory accumulators from durable
    /// state before it can fold another content reference.
    var countsReloadRequired = false
    /// Actor methods are reentrant at storage awaits. Keep reference lookup,
    /// in-memory folding, and transactional publication in one logical
    /// admission critical section without serializing preparation or reindex.
    var countsAdmissionActive = false
    var countsAdmissionWaiters: [CheckedContinuation<Void, Never>] = []
    /// The reindex pass gate (CorpusContentEngine+ReindexPassGate.swift): held
    /// by the one reindex pass running, with the passes waiting for it in order.
    var reindexPassHeld = false
    var reindexPassWaiters: [CheckedContinuation<Void, Never>] = []
    /// In-memory mirror of corpus_bitmap_generation.basis_generation.
    /// Loaded from the store at init time and updated on every
    /// training pass (`trainSlots`). Used when writing coverage bitmap bits
    /// so generation is stamped without a store round-trip per content row.
    var currentBasisGeneration: Int64 = 0

    // MARK: - Content-reference ingest queue state
    //
    // The engine owns its encode pipeline: QueueKit jobs on the shared
    // per-estate queue.sqlite, one cross-process drainer per stream. The job
    // payload is a `ContentIndexJob` (id/revision/digest/cursor): Drawer
    // change references, never text.
    // See the CorpusContentEngine+Queue*.swift files for the methods.

    var rebuildDuty: BM25RebuildDuty?
    var ingestQueue: QueueKit?
    let claimGate: (any QueueClaimGate)?
    /// A second connection to the SQLite queue file, mounted and dropped with
    /// `ingestQueue`. It reads committed rows only, so the drain barrier never
    /// counts a terminal write that is still open on the queue's own connection.
    /// nil for an in-memory queue, which has no second connection.
    var ingestCommittedQueue: PersistenceKitBackend?
    /// The background drain worker; spawned in `mountIngestQueue`, cancelled
    /// in `dropIngestQueue`.
    var ingestDrainWorker: Task<Void, Never>?
    /// Process-local drain progress and the counter at the most recent busy-failed pass.
    /// One lock keeps timeout snapshots atomic without waiting behind the encode actor.
    nonisolated let ingestDrainProgress = Mutex((completed: UInt64(0), busyFailure: UInt64(0)))
    /// Engine queue writes (enqueue, claim, terminal reply) stay active until their
    /// calls return, after commit or rollback. Every exit changes the generation, so
    /// a queue-connection count read across a write is not trusted as committed.
    nonisolated let ingestDrainCompletion = Mutex((active: 0, generation: UInt64(0)))

    /// Single-drainer lease for durable estates ("encode" stream).
    var drainLease: DrainLease?
    #if DEBUG
    // Actor-isolated and per mount; release builds carry neither observer nor counters.
    var drainLeaseObservation = ContentDrainLeaseObservation()
    var drainLeaseObserver: (@Sendable (ContentDrainLeaseObservation) -> Void)?
    #endif
    /// Only queue stamps are used by this engine; it writes no chunk rows.
    /// The estate sequence is shared with Corpus and survives queue remounts.
    let ingestClock: EstateHLCClock
    /// Invoked AFTER a drained batch indexes, with the affected canonical
    /// content IDs (Drawer IDs), the drain unit's queue session id and the
    /// encode-end instant — GLK's room-rollup coordination hook. The instant is
    /// read once per drain unit from `drainClock`, after the batch commits (S-521).
    public var onEncoded: (@Sendable ([String], String, Date) async -> Void)?
    /// The clock the drain reads the encode-end instant from, once per drain
    /// unit that fires `onEncoded`. `Date()` is the outermost real-clock
    /// default; tests and hosts inject their own through `setDrainClock`.
    var drainClock: @Sendable () -> Date = { Date() }
    /// Content IDs whose queue job was replied `.blocked` — retry budget spent
    /// on a non-busy failure, or a permanent refusal that skipped the budget —
    /// mapped to the job kind that failed and the refusal, if any. A blocked
    /// reply is terminal in the queue (the job leaves both frontiers), so this
    /// is the only record that the content still owes its index work;
    /// `ingestBlockedOwed()` reads it against the durable index state. The
    /// refusal is the permanent one that blocked the job at once
    /// (`CorpusKitError.isPermanentRefusal`), or nil when the retry budget was
    /// spent; `ingestRefusedContent()` reads it.
    var blockedContent: [CorpusContentID: (kind: ContentIndexJob.Kind, refusal: CorpusKitError?)] = [:]

    /// Backfill crash-boundary hook (test seam), armed by `_armBackfillFaultHook`.
    var _backfillFaultHook: (@Sendable (BackfillFaultPhase, Int) throws -> Void)?

    /// The models whose building shadow the running settle abandoned before
    /// its pass (empty outside one). The pass never uses their coverage:
    /// see `settleCoverage`.
    var settleAbandonedModelIDs: Set<String> = []

    /// Test seam: when set, throws after the named provider's training commit
    /// (nil in production): counts with basis, or counts alone in a reindex
    /// pass, whose basis rows commit at publish. Exercises resume across the
    /// per-provider training boundary.
    var _trainFaultAfterModelID: String?

    /// Test seam: when set, throws BEFORE the named provider's basis
    /// commit (after accumulation/finalize). Exercises restart-from-zero.
    var _trainFaultBeforeCommitModelID: String?

    /// Test seam: when armed, the next reindex returns just before its publish
    /// transaction, with no publish, abandon or restore: the state a kill at
    /// that point leaves. One-shot; the reindex that consumes it clears it. A
    /// shadow the pass resumed is left building.
    var _reindexKillBeforePublish = false

    /// Test seam: awaited by every reindex after its re-embed, just before the
    /// publish transaction. A throw from it fails the reindex like any other
    /// error before publish (abandon, then restore). Nil clears it.
    var _beforeReindexPublish: (@Sendable () async throws -> Void)?

    /// Test seam: awaited by a young-basis settle that decided to retrain, just
    /// before its attempt at the reindex gate. Nil clears it. Its setter,
    /// `_setBeforeSettleGate(_:)`, is in CorpusContentEngine+BeforeSettleGate.swift.
    var _beforeSettleGate: (@Sendable () async -> Void)?

    // MARK: - Training path decision seam (types in TrainingPathDecision.swift and CorpusPathReason.swift)

    /// Per-modelID training decisions from the most recent training pass (`trainSlots`,
    /// which `trainTrainableSlots` and the reindex both run). Reset at the start of each pass. Internal (not private) so that
    /// `@testable` tests can read it.
    var _trainingPathDecisions: [String: TrainingPathDecision] = [:]

    /// Test-only: when non-nil, the next per-signal float call reports
    /// `.storeError(this)` for the DEFAULT slot (single-use), so GLK's dark-lane
    /// chain tests exercise the store-error contract. Never set in production.
    package var _forcedFloatError: Error? = nil

    /// Test-only ingest failure hook: invoked with the content ID BEFORE the
    /// drain processes a job; a throw simulates a failure of the index work
    /// (throw a busy-store error to exercise the deferral path, a permanent
    /// refusal (`CorpusKitError.counterExhausted`) to exercise the blocked-at-once
    /// path, anything else to exercise the attempt limit). nil in production.
    var _ingestFailureHook: (@Sendable (String) throws -> Void)?

    /// Cancel the drain worker and release the lease on teardown, without
    /// awaiting the worker's exit: `deinit` cannot await, and a release that
    /// lands mid-pass runs here on the worker once that pass has finished.
    /// Only `dropIngestQueue()` awaits the worker's exit (S-478); a host that
    /// needs the estate file closed calls it.
    ///
    /// Reachable while the queue is mounted because
    /// the worker resolves the engine for one pass at a time and the GLK rider
    /// captures it weakly.
    deinit {
        ingestDrainWorker?.cancel()
        drainLease?.release()
    }

    /// Construct the engine over a validated configuration and content
    /// source. In attached mode NO
    /// canonical content table is created.
    public init(
        storage: any Storage,
        configuration: CorpusContentConfiguration,
        source: any CorpusContentSource,
        models: [EmbeddingModel] = [.default],
        frozen: Bool = false,
        claimGate: (any QueueClaimGate)? = nil
    ) async throws {
        guard !models.isEmpty else {
            throw CorpusKitError.invalidConfiguration(
                "CorpusContentEngine requires at least one embedding model")
        }
        if frozen {
            guard configuration.mode == .attached else {
                throw CorpusKitError.invalidConfiguration("frozen corpus requires attached storage")
            }
            for schema in CorpusSchemaGate.engineDeclarations(configuration) {
                do {
                    try await storage.openExisting(schema: schema)
                } catch StorageError.frozenSchemaRequiresMigration(_, let stored, let required) {
                    throw CorpusKitError.migrationRequired(stored: stored, required: required)
                } catch {
                    throw CorpusKitError.storeUnavailable(
                        "read-only corpus open requires the existing \(schema.kitID) schema "
                        + "\(schema.version): \(error): run `mootx01 upgrade`")
                }
            }
        } else {
            try await CorpusSchemaGate.openCurrent(
                storage: storage, declarations: CorpusSchemaGate.engineDeclarations(configuration),
                formerKitIDs: CorpusSchemaGate.vectorFormerKitIDs)
#if CORPUSKIT_STANDALONE_PASSAGES
            if configuration.mode == .standalone {
                try await CorpusIndexConfigurationStore(storage: storage)
                    .bind(configuration.indexUnit)
            }
#endif
        }
        self.storage = storage
        self.claimGate = claimGate
        self.ingestClock = try EstateHLCClock.shared(storage: storage)
        self.configuration = configuration
        self.source = source
        self.invertedIndex = try InvertedIndexStore.shared(storage: storage)
        self.vectorStore = try CorpusVectorStoreLookup.shared(
            storage: storage, sidecarURL: frozen ? nil : VectorStore.defaultSidecarURL(for: storage))
        self.basisStore = BasisStore(storage: storage)
        self.countsStore = CorpusProviderCountsStore(storage: storage)
        self.indexState = CorpusIndexStateStore(storage: storage)
        self.coverageStore = CorpusProviderCoverageStore(storage: storage)
        self.providerConfigurationStore = CorpusProviderConfigurationStore(storage: storage)
        self.claims = VectorRepresentationClaims(storage: storage)

        var built: [Slot] = []
        built.reserveCapacity(models.count)
        for model in models {
            let fresh = model.makeProvider()
            let resolved = try await Corpus.resolveProvider(
                freshProvider: fresh,
                isTrainable: model.isTrainable,
                basisStore: basisStore,
                countsStore: countsStore)
            // Basis-generation digest: stateless slots derive it from the
            // model version; trainable slots from the PERSISTED basis blob the
            // slot was reconstructed from (empty until trained, and empty when
            // the persisted blob was refused for format-version skew — coverage
            // is never written untrained, so the retrain re-covers every row).
            let digest: String
            if model.isTrainable {
                if let served = resolved.servedBasis {
                    digest = CorpusContentDigest.digest(served)
                } else {
                    digest = Self.untrainedDigest
                }
            } else {
                digest = Self.statelessDigest(modelVersion: resolved.provider.modelVersion)
            }
            built.append(Slot(
                provider: resolved.provider,
                freshBasisBlob: resolved.freshBasisBlob,
                countsAccumulator: resolved.countsAccumulator,
                countsDocumentCount: resolved.countsDocumentCount,
                basisDigest: digest))
        }
        self.slots = built
        // A base counts blob is compacted only at provider publication. Replay
        // the reference-only deltas accumulated since that snapshot so reopen
        // restores the exact live growth anchor without rewriting estate-scale
        // blobs for every Drawer.
        try await reloadCountsFromStorage()
        try await invertedIndex.open()
        // Load the current basis-generation counter. Default 0 on first open
        // (no retrain yet). Updated after each training pass (`trainSlots`).
        self.currentBasisGeneration = try await indexState.basisGeneration()
    }
}
