// Corpus.swift
//
// Public entry point for CorpusKit: the Corpus actor.
//
// The actor composes BundleStore (chunk persistence), InvertedIndexStore
// (durable SQLite-backed BM25 keyword recall), VectorStore (vector kNN),
// and an EmbeddingProvider (text → engram) behind a sealed surface.
// Callers see only documents and queries — no SynapseKit type is exposed
// on the public API.
//
// This file holds the actor's declaration, stored properties, designated
// initializers and deinit; its other members live in the Corpus+*.swift
// extension files. Stored properties and designated initializers must stay in
// the type body, which is why this file passes 150 lines.

import ConvergenceKit
import ConvergenceKitFederation
import EngramLib
import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import PersistenceKit
import PersistenceKitSQLite
import Synchronization
import QueueKit
import SubstrateLib
import SubstrateML
import SubstrateTypes
import SynapseKit

// MARK: - Corpus

/// Unified RAG entry point for CorpusKit.
///
/// Corpus composes BundleStore, InvertedIndexStore, VectorStore, and one OR MORE
/// EmbeddingProviders internally. The public surface exposes only
/// `ingest`, `recall`, `remove`, and `count`. No SynapseKit type
/// appears in any public signature — the sealed-vector principle is
/// enforced here, not by the caller.
///
/// Lifecycle: construct with a PersistenceKit Storage (`init` opens its
/// schemas at the current layout and refuses an older store), then call `ingest` to add documents and `recall` to query.
/// `remove(sourceID:)` clears the recall index (BM25 + vectors) without
/// deleting content rows. `expunge(sourceID:)` additionally zeroes chunk text.
///
/// ## N-provider capability
///
/// Corpus holds an ORDERED collection of provider slots, one per held
/// `EmbeddingModel`, each keyed by its `modelID`. The single-provider
/// `init(storage:model:)` is the N=1 special case: it builds a one-slot
/// corpus that behaves byte-identically to the single-provider
/// implementation. Multi-provider `init(storage:models:)` fans every
/// operation (ingest embed, reindex train, remove, destroy) across all slots,
/// each under its own `modelID`, so the VectorStore/BasisStore — already keyed
/// by (modelID, modelVersion) — hold the N providers' rows side by side with
/// no schema change.
///
/// The single-signal entry points (`recall`, `embed`, and `floatNearest`,
/// `embedFloat`, `modelID`, `supportsFloat`) delegate to the DEFAULT signal —
/// the first held slot — so existing callers are unaffected. The per-signal
/// fan-out for recall is exposed additively via `floatNearestPerSignal`; fusion is
/// not performed here.
public actor Corpus {

    /// `ingestBatch` transaction-window sizes. The corpus shares the estate's
    /// primary SQLite connection (single-writer at the file level), so committing
    /// every `commitChunkItems` items / `commitChunkRows` rows bounds how long a
    /// transaction holds the write lock — long enough to amortise the
    /// fsync/WAL-checkpoint cost ~chunk-fold, short enough not to starve
    /// concurrent LocusKit captures / the governor. Items are coarser than rows
    /// (~providers × lanes × sub-chunks per item), so the row window is larger.
    static let commitChunkItems = 512
    static let commitChunkRows = 4096

    /// The encode drain's SPEED (user/AI-declared via the import `mode`).
    /// `.foreground` (default) embeds across all logical cores; `.background`
    /// caps embed concurrency to ~a quarter of cores (see `embedConcurrencyCap`)
    /// so a very large import leaves the machine headroom. SPEED axis only — the
    /// write strategy is size-gated, not set here. Read when sizing the embed
    /// fan-out in `ingest` / `ingestBatch`; set via `setEncodeSpeed`.
    var encodeSpeed: EncodeSpeed = .foreground

    /// The estate's backing storage, retained so the ingest queue can choose a durable
    /// queue backend (file-backed SQLite estates) or a transient in-memory queue (in-memory
    /// estates). See `mountIngestQueue`. Internal (not private) so the `CorpusIngestQueue`
    /// extension in its own file can read the backend kind.
    let storage: any Storage
    package let bundleStore: BundleStore
    let invertedIndex: InvertedIndexStore
    package let vectorStore: VectorStore
    let basisStore: BasisStore
    /// Persisted, incrementally-maintained per-provider statistics (the counts
    /// table). Holds each trainable provider's additive state so it is grown on
    /// write and read back when the provider is restored instead of rebuilt from scratch.
    /// This store is the durable home.
    let countsStore: CorpusProviderCountsStore
    let removedSourceStore: RemovedSourceStore
    /// The erasure facts (`corpus_erasures`): one immutable row per source/stamp,
    /// written by `expunge(sourceID:now:)` and replicated by sync. Never
    /// cleared by re-ingest or `destroyRecallIndex()`.
    let erasureStore: CorpusErasureStore
    /// The ordered per-provider slots, one per held `EmbeddingModel`, in
    /// construction order. `slots[0]` is the DEFAULT signal that the
    /// single-signal entry points delegate to. Never empty: every init builds
    /// at least one slot. For N=1 this holds exactly one slot.
    package var slots: [ProviderSlot]
    let estateClock: EstateHLCClock
    package internal(set) var chunkSourceMap: [UUID: String] = [:]

    /// Test-only: when non-nil, `floatNearest` returns `.storeError(this)` immediately,
    /// bypassing the real vector store. Set via `_testForceFloatStoreError(_:)`.
    /// Never set in production code; documented here so future agents do not mistake
    /// this property for production logic.
    package var _forcedFloatError: Error? = nil

    // MARK: - Training path decision seam (standalone reindex)

    /// Per-modelID training decisions from the most recent `reindex` call.
    /// Reset at the start of each `reindex`. Test seam exposed via
    /// `_trainingPathDecision(for:)`.
    ///
    /// Uses the same `TrainingPathDecision`/`CorpusPathReason` types as
    /// `CorpusContentEngine` (both are in the CorpusKit module).
    var _trainingPathDecisions: [String: TrainingPathDecision] = [:]

    // MARK: - Ingest queue (the Corpus-owned encode pipeline)
    //
    // CorpusKit is a standalone database substrate: it owns the encode QUEUE,
    // its DRAIN worker, and the bounded WORKER POOL that feeds `ingestBatch`,
    // talking directly to QueueKit + PersistenceKit. A Corpus queues, drains,
    // and encodes itself with no orchestrator. GeniusLocusKit only COORDINATES
    // — it enqueues work and (via `onEncoded`) rolls up the touched LocusKit
    // rooms — it never performs the encode itself. The state below is the
    // per-corpus ingest pipeline; see the Corpus+Ingest*.swift files for the methods.

    var rebuildDuty: BM25RebuildDuty?
    var ingestQueue: QueueKit?
    let claimGate: (any QueueClaimGate)?

    /// The background drain worker that pulls every currently-available job off
    /// `ingestQueue` each pass and ingests the whole batch via `ingestBatch`
    /// (cross-document parallel compute, serial batched writes — the bounded
    /// worker pool). Spawned in `mountIngestQueue`, cancelled in
    /// `dropIngestQueue`. The poll loop runs at default priority; the heavy
    /// embedding work it spawns is throttled to the concurrency declared by
    /// `encodeSpeed` — all cores for foreground, ~a quarter for background (see
    /// `embedConcurrencyCap`, applied in `ingest` / `ingestBatch`).
    var ingestDrainWorker: Task<Void, Never>?

    /// Single-drainer lease for a file-backed estate. Non-nil only when the
    /// estate is durable (multiple processes can open it); `nil` for in-memory
    /// estates, which are single-process and need no lease. The drain loop drains
    /// a pass only while it holds this lease, so exactly one process drains the
    /// shared `encode` stream at a time. Stream-keyed (`"encode"`) so the dreaming
    /// drainer can hold its own lease concurrently. Released in
    /// `dropIngestQueue`. Uses the QueueKit-provided `DrainLease`.
    var drainLease: DrainLease?

    /// The discrete bulk-IMPORT drain worker — claims only `"import"` jobs off the
    /// SAME queue and ingests them via `ingestBatchImport` (chunk + BM25 only; no
    /// bootstrap train, no embed — the import cycle retrains + embeds once at the
    /// end via `reindex`). Daily-driving live captures stay on the encode worker
    /// above, untouched. Spawned in `mountIngestQueue`, cancelled in
    /// `dropIngestQueue`.
    var importDrainWorker: Task<Void, Never>?

    /// Single-drainer lease for the `"import"` stream — the import twin of
    /// `drainLease`, so each stream has exactly one cross-process drainer,
    /// independently. Non-nil only for durable estates.
    var importDrainLease: DrainLease?

    /// The import drainer's OWN queue facade over its OWN connection to the same
    /// queue.sqlite (SQLite estates). Both drainers run multi-statement
    /// transactions; sharing one connection lets one worker's BEGIN land inside
    /// the other's open transaction. A second connection moves arbitration to the
    /// file level (WAL + busy timeout) — SQLite's native single-writer contract.
    /// nil → the import worker shares `ingestQueue` (in-memory estates:
    /// transactions are no-ops there, and a second InMemoryStorage would be a
    /// DIFFERENT queue entirely).
    var importQueue: QueueKit?

    /// Queued writes the drain refused permanently
    /// (`CorpusKitError.isPermanentRefusal`), keyed by source ID with the refusal.
    /// Such a job is replied `.blocked` once and never retried; this map is the
    /// caller's read of why (`ingestRefusedContent()`). An entry leaves the map when
    /// a later ingest of the same source succeeds.
    var refusedIngest: [String: CorpusKitError] = [:]

    /// The estate queue sequence is independent of chunk stamps and survives
    /// every queue mount. The registry is shared with CorpusContentEngine.
    var ingestClock: EstateHLCClock { estateClock }

    /// When installed, invoked after batch processing and before terminal replies,
    /// with every decodable job's sourceID, including empty or refused jobs, and
    /// the encode-end instant, read once per drain pass from `drainClock` after
    /// the batch ingests (S-521). GeniusLocusKit can use it to coordinate room
    /// rollup without CorpusKit reaching into LocusKit. Batches with no decodable
    /// jobs skip the callback and read no clock.
    public var onEncoded: (@Sendable ([String], Date) async -> Void)?
    /// The clock the drain reads `onEncoded`'s encode-end instant from. `Date()`
    /// is the outermost real-clock default; `setDrainClock` injects another.
    var drainClock: @Sendable () -> Date = { Date() }

    /// The estate's single dense vector store (binary Engram + float32 lanes),
    /// owned by this Corpus. The composition layer (GeniusLocusKit) borrows THIS
    /// instance for its scored-recall vector lane instead of constructing a second
    /// `VectorStore` over the same `vectors` table — one store, one resident array,
    /// one on-disk sidecar. CorpusKit owns the dense vector lane; the orchestrator
    /// reaches it through this accessor rather than reaching around the kit.
    public var sharedVectorStore: VectorStore { vectorStore }

    /// Test-only ingest failure hook. When non-nil, the per-job retry path
    /// invokes it with the job's sourceID BEFORE ingesting; a throw simulates a
    /// transient ingest failure so the at-least-once retry/`.blocked` semantics
    /// are exercisable. nil in production (zero overhead). Set via
    /// `_armIngestFailureHook(_:)`.
    var _ingestFailureHook: (@Sendable (String) throws -> Void)?

    /// Test-only observation immediately before each source's chunk-clock stamp.
    /// Unlike the failure hook, this does not select the queue's serial retry path:
    /// it observes attempts in the batch/import fast paths and their fallbacks.
    var _ingestAttemptObserver: (@Sendable (String) -> Void)?

    /// Construct an N-provider Corpus against a PersistenceKit Storage.
    ///
    /// Builds one ordered provider slot per element of `models`, each keyed by
    /// its `modelID`. `models[0]` becomes the DEFAULT signal that the
    /// single-signal entry points (`recall`, `floatNearest`, `embed`,
    /// `embedFloat`, `modelID`, `supportsFloat`) delegate to. Every fan-out
    /// operation (ingest embed, reindex train, remove, destroy) runs across all
    /// slots, each under its own modelID — the VectorStore/BasisStore are
    /// already keyed by (modelID, modelVersion), so N providers' rows coexist
    /// with no schema change.
    ///
    /// For each slot: build the fresh provider, then — if it is a trainable
    /// distributional provider AND a basis was previously persisted for its
    /// (modelID, modelVersion) — reconstruct the trained provider from that
    /// blob so the dense lane is trained-ready immediately after restart,
    /// without re-running training on every open. A non-trainable provider, or
    /// a trainable provider with no persisted basis yet, keeps the fresh one.
    ///
    /// - Parameters:
    ///   - storage: A PersistenceKit Storage instance (schemas applied here).
    ///   - models: One or more embedding model selections, in priority order.
    ///     Must be non-empty, else `invalidConfiguration`; `models[0]` is the
    ///     default signal. Distinct `modelID`s are expected — two slots with the
    ///     same modelID would key the same vector/basis rows and is a caller error.
    public init(
        storage: any Storage,
        models: [EmbeddingModel],
        claimGate: (any QueueClaimGate)? = nil
    ) async throws {
        self.claimGate = claimGate
        guard !models.isEmpty else {
            throw CorpusKitError.invalidConfiguration("Corpus requires at least one embedding model")
        }

        try await CorpusSchemaGate.openCurrent(
            storage: storage, declarations: CorpusSchemaGate.corpusDeclarations,
            formerKitIDs: CorpusSchemaGate.vectorStoreFormerKitIDs)

        self.storage = storage
        self.bundleStore = BundleStore(storage: storage)
        self.estateClock = try EstateHLCClock.shared(storage: storage)
        self.invertedIndex = try InvertedIndexStore.shared(storage: storage)
        self.vectorStore = try CorpusVectorStoreLookup.shared(
            storage: storage, sidecarURL: VectorStore.defaultSidecarURL(for: storage))
        self.basisStore = BasisStore(storage: storage)
        self.countsStore = CorpusProviderCountsStore(storage: storage)
        self.removedSourceStore = RemovedSourceStore(storage: storage)
        self.erasureStore = CorpusErasureStore(storage: storage)

        // Build one slot per model, resolving each against any persisted basis.
        // The resolution per slot is exactly the single-provider resolve, so a
        // one-element `models` produces the byte-identical single-slot state.
        var built: [ProviderSlot] = []
        built.reserveCapacity(models.count)
        for model in models {
            let freshProvider = model.makeProvider()
            let resolved = try await Self.resolveProvider(
                freshProvider: freshProvider,
                isTrainable: model.isTrainable,
                basisStore: basisStore,
                countsStore: countsStore
            )
            built.append(ProviderSlot(
                provider: resolved.provider,
                freshBasisBlob: resolved.freshBasisBlob,
                countsAccumulator: resolved.countsAccumulator,
                countsDocumentCount: resolved.countsDocumentCount))
        }
        self.slots = built
        if estateClock.needsSeed {
            // Erasure stamps join the chunk stamps (the clock floor): no chunk
            // stamped from here on is at or before an erasure this estate holds.
            let seed = chunkClockSeed(chunks: try await bundleStore.seedStamps(),
                                      erasures: try await erasureStore.seedStamps())
            estateClock.seed(seed)
        }

        try await invertedIndex.open()

        // Warm-load chunkSourceMap from BundleStore.chunkSourcePairs(), which reads
        // full chunks rows (text column included) and keeps only (id, source_id). No
        // removed-source filter is applied here because the map is used for
        // source-level aggregation (a removed source that appears in the map but not
        // in the inverted index simply produces no BM25 hits, so its map entry is
        // harmless).
        let pairs = try await bundleStore.chunkSourcePairs()
        for pair in pairs {
            chunkSourceMap[pair.id] = pair.sourceID
        }

        try await bundleStore.recomputeAllCorpusMerkleRoots()
        try await reconcileErasureDerivedState()
    }

    /// Cancel the ingest drain worker and release the drain lease on actor teardown.
    ///
    /// Called by the Swift runtime when the last reference to this `Corpus` is
    /// released. Cancelling the worker Task stops the drain loop before its next
    /// pass, and releasing the `DrainLease` lets the next process that opens the
    /// same estate take the lease immediately rather than waiting out the TTL (15 s).
    /// `deinit` does not await the workers' exit: a release that lands mid-pass
    /// runs here on the worker once that pass has finished. Only
    /// `dropIngestQueue()` awaits the workers' exit (S-478); a host that needs the
    /// estate file closed calls it.
    ///
    /// A plain (non-isolated) `deinit` may read the actor's own stored properties
    /// directly — the runtime guarantees exclusive access at deinit — so the teardown
    /// touches `ingestDrainWorker`/`drainLease` inline rather than calling the
    /// actor-isolated `dropIngestQueue()`. The `isolated deinit` form (SE-0371) tripped
    /// an actor-isolation inference cycle in the cross-module SIL optimizer under
    /// release whole-module optimization (`error: circular reference` with no source
    /// location); inlining the field access avoids the cycle while preserving the exact
    /// teardown effect (cancel worker + release lease). `Task.cancel()` and the
    /// `DrainLease` struct's `release()` are both non-isolated, so neither needs actor
    /// hops. The explicit orchestrated-teardown path still calls `dropIngestQueue()`.
    ///
    /// Idempotent: both calls are no-ops when the queue was never mounted or was
    /// already dropped via an explicit teardown call (the normal path for
    /// orchestrated estates).
    ///
    /// Reachable while the queue is mounted because the drain workers resolve
    /// the corpus for one pass at a time (see `mountIngestQueue`) and never
    /// own it across the loop.
    deinit {
        ingestDrainWorker?.cancel()
        drainLease?.release()
        importDrainWorker?.cancel()
        importDrainLease?.release()
    }

    // MARK: - Test seams (internal — not part of the public surface)

    /// Test-only init that accepts an `EmbeddingProvider` directly.
    ///
    /// This seam exists so test suites can inject a custom provider (e.g. one that
    /// throws on `embedFloat`) without affecting production code paths. The public
    /// `init(storage:model:)` is the production entry point; this init is `internal`
    /// so `@testable import CorpusKit` tests can reach it while callers outside the
    /// module cannot.
    ///
    /// - Parameters:
    ///   - storage: A PersistenceKit Storage instance.
    ///   - provider: A directly-supplied `EmbeddingProvider`. The caller is
    ///     responsible for providing a provider whose `modelID` and `modelVersion`
    ///     are consistent with any pre-existing vectors in `storage`.
    init(storage: any Storage, provider: any EmbeddingProvider) async throws {
        self.claimGate = nil
        try await CorpusSchemaGate.openCurrent(
            storage: storage, declarations: CorpusSchemaGate.corpusDeclarations,
            formerKitIDs: CorpusSchemaGate.vectorStoreFormerKitIDs)

        self.storage = storage
        self.bundleStore = BundleStore(storage: storage)
        self.estateClock = try EstateHLCClock.shared(storage: storage)
        self.invertedIndex = try InvertedIndexStore.shared(storage: storage)
        self.vectorStore = try CorpusVectorStoreLookup.shared(
            storage: storage, sidecarURL: VectorStore.defaultSidecarURL(for: storage))
        self.basisStore = BasisStore(storage: storage)
        self.countsStore = CorpusProviderCountsStore(storage: storage)
        self.removedSourceStore = RemovedSourceStore(storage: storage)
        self.erasureStore = CorpusErasureStore(storage: storage)

        // This seam receives a directly-built provider rather than an
        // EmbeddingModel. Trainability is probed via the type-erasure cast
        // `as? any TrainableEmbeddingBasis`, then the same resolveProvider path
        // the production init uses applies: load-on-open reconstructs from a
        // persisted basis (capturing no trainable handle), else the fresh
        // trainable handle is captured for first-ingest/reindex. The injected
        // provider becomes the corpus's single (default) slot — N=1.
        let resolved = try await Self.resolveProvider(
            freshProvider: provider,
            isTrainable: provider is any TrainableEmbeddingBasis,
            basisStore: basisStore,
            countsStore: countsStore
        )
        self.slots = [ProviderSlot(
            provider: resolved.provider,
            freshBasisBlob: resolved.freshBasisBlob,
            countsAccumulator: resolved.countsAccumulator,
            countsDocumentCount: resolved.countsDocumentCount)]
        if estateClock.needsSeed {
            // Erasure stamps join the chunk stamps (the clock floor): no chunk
            // stamped from here on is at or before an erasure this estate holds.
            let seed = chunkClockSeed(chunks: try await bundleStore.seedStamps(),
                                      erasures: try await erasureStore.seedStamps())
            estateClock.seed(seed)
        }

        // Load the durable inverted index from SQLite and warm-load
        // chunkSourceMap via BundleStore.chunkSourcePairs(), which reads full chunks rows.
        try await invertedIndex.open()
        let pairs = try await bundleStore.chunkSourcePairs()
        for pair in pairs {
            chunkSourceMap[pair.id] = pair.sourceID
        }

        // Recompute roots as a read; write only missing or changed roots.
        try await bundleStore.recomputeAllCorpusMerkleRoots()
        try await reconcileErasureDerivedState()
    }
}
