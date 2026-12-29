// VectorStore.swift
//
// Over 150 lines: the actor's stored properties alone pass 150 lines; Swift keeps
// them, the initializer and deinit in the main declaration. Methods live in
// VectorStore/VectorStore+<Concern>.swift, except `_buildResidentCandidate`
// (extension at the end of this file): it writes `sidecarRebuildCount`, whose
// `private(set)` setter is reachable only from this file.
//
// Storage layer for SynapseKit, backed by PersistenceKit.
//
// Schema (version 7; `schemaDeclaration` in VectorStore/VectorStore+SchemaDeclaration.swift
// is the authoritative form):
// ```
// vectors (
//   id             UUID PRIMARY KEY,
//   item_id        TEXT NOT NULL,      -- the owning item (drawer/chunk UUID)
//   vector_index   INTEGER NOT NULL DEFAULT 0,  -- multi-vector: 0 for single-vector
//   model_id       TEXT NOT NULL,
//   model_version  TEXT NOT NULL,
//   kind           INTEGER NOT NULL DEFAULT 0,  -- VectorKind raw value (0 binary, 1 float32, 2 int8, 3 container)
//   dim            INTEGER NOT NULL DEFAULT 256,
//   payload        BLOB NOT NULL,               -- 32 bytes for binary; dim*4 for float32
//   scale          REAL,                        -- int8 dequant scale; NULL otherwise
//   filed_at       TIMESTAMP NOT NULL,
//   ext            TEXT,                        -- nullable JSON slot; span rows store their span metadata here
//   generation     INTEGER NOT NULL DEFAULT 0   -- shadow-swap generation of the row
// )
// UNIQUE(item_id, vector_index, model_id, generation)
// INDEX(item_id)
// INDEX(model_id, item_id)
// INDEX(filed_at, item_id)   -- covers recentItemIDs ORDER BY filed_at DESC, item_id ASC
// INDEX(model_id, generation)
// INDEX(item_id, model_id, kind, generation)
//
// hnsw_graph (device-local, never in ConvergenceKit sync manifests):
// hnsw_graph (
//   model_id       TEXT NOT NULL,     -- which modelID partition this node belongs to
//   node_idx       INTEGER NOT NULL,  -- sequential Int32 node index within this partition
//   node_id        TEXT NOT NULL,     -- item_id of the originating VectorRecordKey
//   layer          INTEGER NOT NULL,  -- HNSW graph layer (0 = densest)
//   neighbours     BLOB NOT NULL,     -- packed Int32 array of neighbour node_idx values
//   generation     INTEGER NOT NULL DEFAULT 0  -- generation of the vectors the graph indexes
// )
// PRIMARY KEY (model_id, node_idx, layer)
//
// vector_generations (model_id PRIMARY KEY, serving_generation, shadow_generation,
//   shadow_state) -- the shadow-swap registry
// ```
//
// Storage goes through PersistenceKit's RowStore + BlobStore protocols.
// Dense-embedding k-NN is SynapseKit's own concern; PersistenceKit backends
// (SQLite, PostgreSQL, InMemory) only accommodate vector storage.
// Backends are selected at the application layer via EstateConfiguration.
//
// Telemetry: IntellectusLib metrics are emitted at operation boundaries in
// addVector, findNearest, and findByKeyword, after the result is computed, so
// the mathematical behavior is unchanged. When monitoring is disabled (the
// default), Intellectus.report(_:) short-circuits after a single Atomic<Bool>
// load; the startTime clock read is the only unconditional overhead per operation.
//
// HOT-PATH WIRING: findNearest scans a resident ResidentVectorArray via a
// DenseIndex (BruteForceIndex or MIHIndex). Initial loading validates the .vec
// sidecar when present or builds from a storage snapshot. Ordinary writes mirror
// the array; caller-supplied transaction batches install through post-commit
// notifications. Recovery can rebuild this cache on the same handle, with the
// `vectors` table remaining the durable source of truth.
//
// INDEX SELECTION POLICY (`mihThreshold`, default in SYNAPSEKIT_INTERFACE.md §2):
//   Below `mihThreshold` live binary vectors:  BruteForceIndex.
//     → O(N) resident-array scan.
//   At/above `mihThreshold` live binary vectors: MIHIndex.
//     → EXACT Hamming KNN with an O(N) scan fallback; same results as brute-force, bit-for-bit.
//
// Both indexes are EXACT. The MIHIndex conformance gates (MIHBruteForceGateCanonical, MIHFuzzGate)
// prove MIHIndex == BruteForceIndex on the §1.10 canonical vectors and on seeded
// fuzz inputs. findNearest results
// are IDENTICAL regardless of which index is active — the only difference
// is query latency at large N.
//
// Default threshold: 50_000 binary vectors. MIH can reduce candidate checks
// and cache pressure when bucket probes are selective; near-constant probe
// counts are not guaranteed. The default enumeration budget is max(n, 2^20)
// flip masks. If the next radius would exceed it before the result is exact,
// MIH falls back to an O(n) scan. At 50k, m=16 (sub_bits=16) gives expected
// bucket fill ≈ 50000/65536 ≈ 0.76 for uniformly distributed codes. The
// threshold is overridable on init for callers that measure different estate
// sizes.
//
// I-7 satisfied: both BruteForceIndex and MIHIndex delegate ALL Hamming
// arithmetic to EngramLib → SubstrateKernel (four-way conformance-gated).

import Foundation
import MootProductIdentity
import OSLog
import PersistenceKit

// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated implementations of every primitive listed in
// docs/engineering/HARNESS_REFERENCE.md. If you
// need SimHash, Hamming, OR-reduce, Fingerprint256 ops, HammingNN
// top-K, HLC, AuditGate, MatrixDecay, AuditLogFold, Bradley-Terry,
// NMF, FFT, eigenvalue centrality, or any other substrate primitive,
// it's already in SubstrateTypes / SubstrateKernel / SubstrateML.
// CI catches drift four ways. See packages/libs/Substrate{Types,
// Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────

/// Storage for model-tagged vectors. Wraps a PersistenceKit Storage
/// instance; the kit does not see backend selection.
///
/// Concurrency: VectorStore is an actor. RowStore calls are async;
/// the public API mirrors PersistenceKit's async surface.
///
/// The `vectors` table carries multi-vector rows (`item_id`, `vector_index`,
/// `kind`, `dim`, `scale`, `payload`) and a nullable `ext` JSON slot.
///
/// Hot-path: findNearest dispatches through a DenseIndex seam. Below
/// `mihThreshold` binary vectors the active index is BruteForceIndex.
/// At/above the threshold the active
/// index is MIHIndex (sub-linear EXACT). Both indexes produce
/// IDENTICAL results — the MIHIndex conformance gates check this on the §1.10
/// canonical vectors and on seeded fuzz inputs. The
/// array is initially built from a validated sidecar or table snapshot and can
/// be rebuilt on the same handle. Ordinary writes mirror resident state;
/// caller-supplied transaction batches install through post-commit notifications,
/// not at staging. The binary distance scan uses the resident array, not a
/// per-query vector table fetch. All Hamming arithmetic routes through EngramLib →
/// SubstrateKernel (I-7 absolute).
///
/// Telemetry: emits `synapsekit.*` metrics via IntellectusLib when
/// monitoring is enabled. Off by default; the emit call is a
/// short-circuited no-op (single Atomic<Bool> load) when disabled.
public actor VectorStore {

    let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "SynapseKit.VectorStore")
    let storage: any Storage
    nonisolated let shadowAdmission: ShadowMutationAdmission?
    var shadowEpochs: [String: ShadowMutationEpoch] = [:]
    var sessionCloseProbe: (@Sendable () -> Void)?

    // MARK: - Resident hot-path scan structures

    /// Sidecar-backed persistent store for the packed resident array.
    ///
    /// Present when the caller supplies a sidecarURL at init. When nil,
    /// the resident array is held purely in memory (rebuilt from the table
    /// on first use; not persisted between process restarts). Either way,
    /// the active DenseIndex scans the same array format — the sidecar is
    /// an optimisation for warm restart latency, not a correctness requirement.
    var arrayStore: ResidentArrayStore?

    /// Counts survive replacement of the private cache actors at an atomic install.
    var retiredSidecarWriteCount = 0

    nonisolated let residentRevision = VectorResidentRevision()
    var publicationOwed = false
    /// nil means every float lane; a scoped obligation preserves unrelated models.
    var publicationFloatModels: Set<String>?
    var publicationError: SynapseKitError?
    var publicationTurnHeld = false
    var publicationWaiters: [CheckedContinuation<Void, Never>] = []
    var committedChanges: [TableChange] = []
    /// Positions of serving float32 rows whose commit notification took the
    /// installed-snapshot shortcut: their membership bump ran at receipt, and
    /// the commit worker (or recovery) applies the committed row at each
    /// position to the float lanes (SPEC B-3f, B-13h).
    var notifiedFloatPositions: [VKLogicalPos] = []
    var commitPositions: [UUID: (position: VKLogicalPos, generation: Int64)] = [:]
    var commitObservation: Task<Void, Never>?
    var commitAddressesRecorded = false
    var commitWorker: Task<Void, Never>?
    var commitWorkerEntryHold: (@Sendable () async -> Void)?
    var recoveryCandidateAdoptionHold: (@Sendable () async -> Void)?
    var commitWorkerAdmissionProbe: (@Sendable (Bool) -> Void)?
    var committedChangeTap: (@Sendable (TableChange) -> Void)?
    var localWritesInFlight = 0
    struct MirroredVectorChange: Hashable {
        let key: RowKey
        let values: [String: TypedValue]

        init(key: RowKey, values: [String: TypedValue]) {
            self.key = key
            self.values = values.filter { ["item_id", "vector_index", "model_id", "model_version",
                "kind", "dim", "payload", "scale", "generation"].contains($0.key) }
        }
    }
    var locallyMirroredChanges: [MirroredVectorChange: Int] = [:]
    var locallyDeletedKeys: [RowKey: Int] = [:]
    var completedLocalChanges: [TableChange] = []
    var parkedLocalReceipts: [TableChange] = []
    var installedSnapshotRevision: UInt64?
    var installedBinaryRows: [RowKey: MirroredVectorChange] = [:]
    var installedBinaryPositions: Set<VKLogicalPos> = []

    /// Internal completion probe; tests still drive the real PK stream and read
    /// the installed index. It fires only after those notifications are
    /// installed, except that a serving float32 row taken by the installed-
    /// snapshot shortcut is reported at receipt, when its binary effect (none)
    /// and membership bump are done; the commit worker applies its float row.
    var notificationInstallProbe: (@Sendable ([TableChange]) -> Void)?


    /// Live binary vector count across all model partitions.
    ///
    /// Maintained by addPayload (increment) and _deleteAndTombstone /
    /// deleteAllVectors / destroyAllVectors (decrement). Used by
    /// _selectIndex to decide whether to promote to MIH or demote to
    /// brute-force after each write. Actor-serialised; no concurrent
    /// path touches this without holding the actor boundary.
    /// Actor-local transient state (not persisted to SQLite) — a stored
    /// integer counter is appropriate here; the no-Bool rule applies to entity fields.
    var liveBinaryCount: UInt32 = 0

    /// Threshold for index promotion (default: 50_000 binary vectors).
    ///
    /// Below this count: BruteForceIndex is active (O(N) scan).
    /// At/above: MIHIndex is built and active
    /// (sub-linear exact). Overridable at init for callers with
    /// different estate-size characteristics or test scenarios that must
    /// cross the threshold with a small corpus.
    ///
    /// Not persisted — the selection is re-derived from the live count on
    /// each mutation and at index-build time.
    public let mihThreshold: UInt32

    /// Band count for MIHIndex when active.
    ///
    /// m=16 (sub_bits=16) targets the 50k default threshold per §1.6:
    /// at 50k, log2(50000)≈15.6 ≈ 16. Callers may specify a different
    /// m at init if they override the threshold.
    let mihBandCount: MIHBandCount

    // MARK: - Active index (DenseIndex seam)
    //
    // The active index is always one of:
    //   • bruteForceIndex  — when liveBinaryCount < mihThreshold
    //   • mihIndex         — when liveBinaryCount >= mihThreshold
    //
    // Both are kept alive; only one is the hotIndex at any given time.
    // This avoids allocating a new actor on every threshold crossing.

    /// The brute-force oracle. Always correct; used as the
    /// conformance reference and as the active index below the threshold.
    var bruteForceIndex: BruteForceIndex

    /// Multi-Index Hashing, sub-linear EXACT Hamming k-NN.
    /// Activated when liveBinaryCount reaches mihThreshold.
    var mihIndex: MIHIndex

    /// The currently active DenseIndex. Swapped by _selectIndex when the
    /// liveBinaryCount crosses the threshold boundary.
    ///
    /// Declared as `any DenseIndex` so both actor types fit without a
    /// type-erasing wrapper. The concrete index is the actor itself —
    /// no boxing overhead beyond the existential metadata.
    var hotIndex: any DenseIndex

    /// True once the resident array has been loaded into the active index.
    ///
    /// Set by _ensureIndexBuilt() on the first findNearest or write call.
    /// Actor-serialised — a Bool is appropriate for actor-local control state.
    var indexBuilt: Bool = false

    /// Deferred-index (bulk-write) mode. While active, `addPayloads` appends to
    /// the durable `vectors` table and the resident array but SKIPS the resident
    /// MIH + brute-force index rebuild; `publishResidentIndex()` performs a single
    /// rebuild at the end of the burst. This turns a bulk import from O(N²) — a
    /// full rebuild over the whole accumulated snapshot on every write — into
    /// O(N): one rebuild after the last write. Activated by `beginDeferredIndex()`
    /// (the corpus ingest drain wraps a drain burst); the immediate per-write
    /// rebuild remains the default for single captures and every direct caller.
    var deferredIndexActive: Bool = false

    /// True when at least one deferred `addPayloads` has appended since the last
    /// publish. An empty window is a no-op only when no committed recovery is
    /// owed and no notification remains to install.
    var deferredIndexDirty: Bool = false

    /// Live full keys grouped by the schema's logical UNIQUE position. Grouping
    /// by `(itemID, vectorIndex, modelID)` is essential: a model-version change
    /// replaces the durable row and must also remove the old-version resident
    /// slot. Seeded from the published snapshot by `beginDeferredIndex()`.
    var deferredLiveKeys: [VKLogicalPos: Set<VectorRecordKey>]? = nil

    /// Full keys superseded during the current window. Needed when a model
    /// version changes at the same logical position and the small-delta
    /// publisher updates the resident indexes incrementally.
    var deferredReplacedKeys: Set<VectorRecordKey> = []

    /// Memory-only deferral buffer. With NO sidecar `arrayStore`, deferred
    /// `addPayloads` calls accumulate their binary records here (an O(batch)
    /// append) and `publishResidentIndex()` merges them all into the resident
    /// index in ONE pass at burst end — so a bulk import that spans several drain
    /// passes pays one rebuild, not one per pass. (With a sidecar the records go
    /// to the array store instead and this stays empty.) Without a sidecar the
    /// resident array is memory-only, so the deferral buffer is memory-only too.
    ///
    /// Bound: capped at `deferredPendingLimit` records. When a `addPayloads` call
    /// in deferred memory-only mode would push the buffer past the cap, an
    /// intermediate flush (`_flushDeferredPending()`) merges the accumulated
    /// records into the resident index and clears the buffer before continuing.
    /// This bounds peak RAM use during a long burst and prevents DoS / OOM when
    /// callers hold the deferred window open indefinitely.
    var deferredPendingRecords: [(key: VectorRecordKey, bytes: [UInt8])] = []

    /// Small bursts update both resident indexes incrementally. A periodic
    /// full materialization compacts BruteForce tombstones and bounds overlay
    /// history without making every single-Drawer capture O(estate).
    static let incrementalPublishLimit = 256
    static let incrementalCompactionInterval = 1_024
    var incrementalPublicationCount = 0

    /// Maximum number of records that `deferredPendingRecords` may hold before
    /// an intermediate flush is triggered (memory-only deferred path only).
    ///
    /// Default is 50_000 — matches the default MIH threshold; at this scale
    /// the resident array justifies a rebuild and the buffer's RAM footprint
    /// (~50k × (key + 32 bytes) ≈ ~6 MB) is bounded to a safe level.
    /// Configurable at init time (via `deferredPendingLimit:` parameter) so
    /// tests can set a small value to exercise the flush path quickly without
    /// flooding the index with production-scale record counts.
    let deferredPendingLimit: Int

    // MARK: - Float lane resident scan

    /// Float lane: the in-house exact float indices (FloatBruteForceIndex), ONE PER
    /// modelID, over the float32 rows in the `vectors` table. Production exact
    /// path: floats live in resident float arrays scanned by FloatBruteForceIndex —
    /// no external engine.
    ///
    /// ## Why per-modelID
    ///
    /// FloatBruteForceIndex requires a SINGLE stride (one dimension) per index,
    /// and `search` throws `invalidPayload` when the probe dimension does not
    /// match the array stride. Different models emit different float dimensions
    /// (RI/PPMI high-dim, FDC its own dim, MiniLM 384, …). With an N-provider
    /// corpus the `vectors` table holds float rows for several models at once,
    /// so a SINGLE shared index built from the first record's stride would be
    /// corrupt for every other model and throw on query. Spec I-4 already keeps
    /// models on disjoint partitions and forbids cross-model comparison, so the
    /// correct structure is one index per modelID: each is built from that
    /// model's rows only (uniform stride) and scanned in isolation. For a
    /// single-model corpus the map holds exactly one entry.
    ///
    /// The float lane is reproducible-within-config, NOT four-way bit-identical
    /// (SPEC B-13) — distinct from the binary Hamming lane's four-way
    /// determinism. It is therefore kept on its own indices, separate from
    /// bruteForceIndex/mihIndex (which are binary-only, I-7).
    ///
    /// Built lazily per modelID on the first `findNearestFloat` for that model;
    /// the entry's presence in the map is the "built" flag (no separate bool).
    ///
    /// Every removal from this map, at any site in any file, runs the observer
    /// below, which credits the dropped model's charge back to
    /// `residentMemoryLedger`. The observer does not read `oldValue`, so a
    /// mutation stays in place and does not copy the dictionary.
    var floatIndices: [String: FloatBruteForceIndex] = [:] {
        didSet { _releaseDroppedFloatIndexCharges() }
    }

    /// Generation fetched by each resident exact float index. Read only while
    /// its index is present; every install overwrites the stamp.
    var floatIndexGenerations: [String: Int64] = [:]

    /// HNSW approximate nearest-neighbour index per modelID (float lane).
    ///
    /// One HNSWIndex per modelID partition, activated when the live float count
    /// for that model reaches `hnswThreshold`. Loaded from the `hnsw_graph` table
    /// on the first qualifying query (via `_loadHNSWGraphIfPresent`); built via
    /// `rebuildHNSWIndex` (a retrain's post-publish rebuild, a shadow swap); dropped by `evictFloatIndices` and
    /// the lane invalidations (`_invalidateHNSWLane`, `_invalidateAllHNSWLanes`).
    /// Updated incrementally on the encode path when a graph is already in memory.
    ///
    /// Search through this index is APPROXIMATE; `FloatBruteForceIndex` is the
    /// exact oracle and is always kept for farthest queries and recall validation.
    /// Above the threshold, nearest queries route through HNSW (sub-linear);
    /// below it, nearest queries use `FloatBruteForceIndex` (exact, O(N)).
    var hnswIndices: [String: HNSWIndex] = [:]

    /// Generation fetched by each resident HNSW graph, captured with the graph
    /// before crossing its actor boundary. Every install overwrites the stamp.
    var hnswLaneGenerations: [String: Int64] = [:]

    /// Number of times an HNSW graph was rebuilt from float vector records (not loaded from rows).
    ///
    /// Incremented by each rebuild attempt that installs a graph
    /// (`_rebuildHNSWIndexAttempt(for:)`, run once by `rebuildHNSWIndex(for:)`
    /// and up to three times by `publishShadowGeneration`); an attempt the
    /// install guard abandons does not count. NOT incremented when the graph is
    /// loaded from `hnsw_graph` rows via `_loadHNSWGraphIfPresent`. Used by
    /// the HNSW persistence tests to assert that a reopen serves from stored
    /// rows without triggering a rebuild. Exposed at `internal` visibility so tests
    /// can read it via `@testable import`.
    internal var hnswBuildCount: [String: Int] = [:]

    /// modelID partitions whose in-memory HNSW graph has been modified since the
    /// last `flush()`. Encode-path inserts (write mirrors) mark the partition
    /// dirty, and so does a reconciled load that installs a graph with new
    /// members (SPEC B-13h); `flush()` persists dirty partitions to the
    /// `hnsw_graph` table and clears the set.
    var hnswGraphDirty: Set<String> = []

    /// Live float vector count per modelID partition.
    ///
    /// Initialised from the record count when `floatIndices[modelID]` is first
    /// built; incremented by `addPayload` for each float32 write that adds a
    /// new position to an already-built partition (a replacement leaves it
    /// unchanged). Used by `_findNearestFloatCached` to
    /// decide when to activate the HNSW index. An actor-local transient count
    /// (not persisted; rebuilt from the table count at first-access time).
    var liveFloatCounts: [String: UInt32] = [:]

    // MARK: - Shadow-swap generation state

    /// Per-model serving generation cached from the vector_generations table.
    /// Loaded on demand (a read that overlaps an open publish flip is not
    /// cached) and set by beginShadowGeneration and by publishShadowGeneration
    /// after its flip commits. Absent key ⇒ not read yet; the read returns 0
    /// for a model with no registry row.
    var servingGenerations: [String: Int64] = [:]

    /// Per-model active shadow generation. Set by beginShadowGeneration;
    /// cleared by publishShadowGeneration. Absent key ⇒ no shadow active.
    var shadowGenerations: [String: Int64] = [:]

    /// Number of `publishShadowGeneration` flips whose storage transaction is
    /// open right now. Plain reads on SQLite and InMemory can see the open
    /// flip's rows; other backends may serve committed rows or wait. Generation
    /// reads overlapping a flip are not cached. A binary pair built during a
    /// flip carries its read's generation stamp and leaves `indexBuilt` false,
    /// so the first access after the flip rebuilds from committed rows unless
    /// a committed install has already replaced it. Float/HNSW builds also
    /// refuse to retain a candidate whose read overlapped a flip.
    var registryFlipsOpen = 0

    /// Distinguishes committed pair installs even when their revision is equal.
    var residentInstallCount: UInt64 = 0

    /// Registry selection used to build the serving binary pair, not a cache
    /// of the latest registry read. Captured with the index before a search.
    var binaryPairGenerations: GenerationStamp = [:]

    /// Bumped when a flip's transaction opens and again when it closes,
    /// committed or rolled back. A read that sees the same epoch before and
    /// after, with no flip open, overlapped no flip; see
    /// `_registryReadIsCommitted(since:)`.
    var registryFlipEpoch: UInt64 = 0

    /// Per-model HNSW membership epoch: the install guard of SPEC B-13h.
    /// Bumped, after the table commit, by every serving change to a model's
    /// float rows that a graph must reflect: the single-row float write (ahead
    /// of its mirror), a batch's serving float rows (right after its upserts),
    /// a serving float row installed from a commit notification (at receipt,
    /// and again when the worker or recovery applies it), each apply of float
    /// rows to the lanes (`_applyServingFloatRows`), and every drop of the
    /// model's HNSW lane (`_invalidateHNSWLane`: deletes, `replaceModelVectors`,
    /// a write or notification that leaves a non-float row at its key, the
    /// publish that swaps the model).
    /// A rebuild or load, and the query-path build of the exact float index,
    /// stamps it before its table read and installs only if the stamp still
    /// matches; otherwise it abandons. A swap retries its abandoned rebuild
    /// first, three attempts in all (SPEC B-13h, `swapHNSWRebuildAttempts`);
    /// after any other abandon, or a swap's third, the next query loads or
    /// builds. The float write's bump runs after the table commit and before any
    /// suspension, so a graph or index installed inside the window between
    /// the bump and the mirror was stamped after the bump and read the
    /// committed row, and every build that read before the bump is abandoned;
    /// a graph or index installed before a drop is dropped with the lane.
    /// Never reset: a reset could let a stale stamp match again.
    var hnswMembershipEpochs: [String: UInt64] = [:]

    /// Store-wide companion of `hnswMembershipEpochs`, bumped where every
    /// model's lane is dropped at once (`_invalidateAllHNSWLanes`,
    /// `destroyAllVectors`), so a model with no
    /// per-model entry is covered too.
    var hnswMembershipEpochAll: UInt64 = 0

    /// Test-only interleave seam for the B-13h install guard (internal, reached
    /// through `@testable import`; never public). One-shot: armed with
    /// `_armHNSWInstallInterleave(at:_:)`, it runs once at the named site,
    /// between that rebuild attempt's, load's or exact float-index build's table read
    /// and its install, and clears
    /// itself before running. Production code never arms it.
    var hnswInstallInterleave: (site: HNSWInstallSite, hook: @Sendable (VectorStore) async throws -> Void)?

    /// Test-only interleave seam for write mirrors and resident deletions
    /// (internal, reached through `@testable import`; never public). One-shot:
    /// `_armWriteMirrorInterleave(at:_:)` arms the next matching site and the
    /// hook clears itself before running. Production code never arms it.
    var writeMirrorInterleave: (site: WriteMirrorSite, hook: @Sendable (VectorStore) async throws -> Void)?

    /// The write-mirror turn of SPEC B-13h mirror order: held by the one
    /// `addPayload` mirror running from its row read to its last lane
    /// mutation, across the awaits between them, so single-row mirrors apply
    /// one at a time and each applies the row the table holds when its turn
    /// starts. Actor-local control state, never persisted.
    var writeMirrorTurnHeld: Bool = false

    /// The mirrors waiting for the write-mirror turn, resumed first in,
    /// first out.
    var writeMirrorTurnWaiters: [CheckedContinuation<Void, Never>] = []

    /// Per-model shadow state text ('building', 'pending-reclaim', or
    /// 'abandoned' after a registry load). Begin/publish/reclaim update it;
    /// abandon removes the entry.
    var shadowStates: [String: String] = [:]

    /// Per-model generation of the last graph instance that answered a float
    /// nearest query. Written at query time from graph.generation; read via
    /// lastServedGraphGeneration(for:). Tests read it to verify that a publish
    /// promoted the graph to the new serving generation before the query.
    var lastServedGraphGen: [String: Int64] = [:]

    /// Running total of shadow-vector payload bytes written during the current
    /// (or most recent completed) beginShadowGeneration window per model.
    /// Begin resets it and abandon removes it; recovery and publish retain it.
    /// Delayed caller-commit notifications can still add bytes after publish.
    /// Exposed via peakShadowStorageBytes for test and metrics use.
    var shadowPayloadBytes: [String: Int64] = [:]

    /// Only unacknowledged caller writes in the current or last build are kept.
    /// Consuming the write's unique row ID makes replay harmless without a seen-ID
    /// history. Begin and abandon discard tickets for rolled-back or retired builds.
    var pendingShadowPayloadBytes: [String: [UUID: Int64]] = [:]

    // MARK: - Float-index admission accounting

    /// The process-wide ledger this store charges for its float indexes
    /// (PERSISTENCEKIT_SPEC I-22a). `ResidentMemoryLedger.shared` unless the
    /// initialiser was given another, so every store in the process, across
    /// every mounted estate, shares one cap.
    let residentMemoryLedger: ResidentMemoryLedger

    /// This store's owner name on `residentMemoryLedger`: the estate ID plus a
    /// per-instance UUID, so two stores over one estate never share charges.
    /// Each charge is keyed by modelID under this owner.
    let residentLedgerOwner: String

    /// The bytes this store holds charged on `residentMemoryLedger`, per
    /// modelID: the projection reserved for each resident float index, and for
    /// each build in flight. The map mirrors the ledger's charges for
    /// `residentLedgerOwner`; an entry is added only when the ledger admitted
    /// it and removed only when it is released.
    var floatIndexFootprints: [String: Int] = [:]

    /// Float-index builds in flight per modelID. A build holds its charge
    /// while it fetches and builds without an entry in `floatIndices`; the
    /// release pass skips a model with a build in flight so the charge is
    /// not credited back under it.
    var floatIndexBuildsInFlight: [String: Int] = [:]

    /// Cumulative count of float-index admission refusals since this
    /// VectorStore was opened. Incremented each time an index build is
    /// skipped because `residentMemoryLedger` refused its charge.
    /// Exposed so tests can assert that refusals occurred without inspecting
    /// log output.
    var floatIndexAdmissionRefusalCount: Int = 0

    /// Live float vector count per modelID above which HNSWIndex activates.
    ///
    /// Default `hnswDefaultThreshold` (5 000) — see hnswDefaultThreshold.swift §Crossover
    /// for the derivation. Overridable at init time (via `hnswThreshold:`)
    /// so tests can cross the threshold with a small corpus.
    public let hnswThreshold: UInt32

    /// Retained memory pressure source (Apple platforms only). Releasing this
    /// reference would stop future pressure deliveries. The handler creates a
    /// Task that crosses the actor boundary via `await self.evictFloatIndices()`.
    /// `nonisolated(unsafe)` is required because Swift 6 actor init assigns
    /// this after capturing `[weak self]`, placing the write outside the actor's
    /// isolation boundary. The write happens once in `init`; no concurrent
    /// mutation exists, so the `unsafe` annotation is correct here.
    #if canImport(Darwin)
    nonisolated(unsafe) private var memoryPressureSource: (any DispatchSourceProtocol)?
    #endif

    /// True when MIHIndex is the active hot index; false when BruteForceIndex
    /// is active. Tracks the routing decision so _selectIndex can detect
    /// no-op transitions without comparing `any DenseIndex` existentials
    /// (which Swift does not support).
    var isMIHActive: Bool = false

    /// Number of times the sidecar was detected as stale and rebuilt from
    /// the `vectors` table in the lifetime of this VectorStore instance.
    ///
    /// Incremented by `_buildResidentCandidate` on each stale-sidecar path. Zero
    /// means the sidecar was current on load (the normal path). Exposed
    /// for test assertions only — callers should not use this value to
    /// drive application logic.
    public private(set) var sidecarRebuildCount: Int = 0

    // MARK: - Init

    /// Construct against an already-opened Storage with optional sidecar persistence.
    ///
    /// Internal: reachable from tests through `@testable import SynapseKit`,
    /// not as public API. A directly constructed store is a second store over
    /// its storage, which SPEC § 11 forbids in production; production code
    /// obtains the storage's one store from `VectorStore.shared(for:sidecarURL:)`,
    /// which calls this initializer with its defaults.
    ///
    /// - Parameters:
    ///   - storage: A PersistenceKit Storage instance. The `vectors` table must
    ///     already be present (opened by the caller).
    ///   - sidecarURL: Optional path to a `.vec` packed binary sidecar.
    ///     When supplied, the resident array is loaded from this file on
    ///     first use (one OS read via mmap, amortised) and kept in sync on
    ///     every write. The sidecar is accepted only when its generation
    ///     stamp equals the registry's and its live-slot count (counted from
    ///     the loaded tombstone bitmap) equals the table's serving-generation
    ///     binary-row count; otherwise the array is rebuilt from the table
    ///     and the sidecar is rewritten (comparing live-vs-live avoids
    ///     spurious rebuilds after tombstone operations).
    ///     When nil, the array is built from the table on first use and held
    ///     in memory only (rebuilt each process start). Callers with a stable
    ///     file path alongside the SQLite file should supply a sidecarURL.
    ///   - mihThreshold: Live binary-vector count at which the store promotes
    ///     from BruteForceIndex to MIHIndex. Default 50_000.
    ///     Below the threshold, the store uses brute-force rather than paying
    ///     the MIH build cost. At/above the threshold, MIH is
    ///     sub-linear and faster. Both indexes are EXACT — results are identical.
    ///   - mihBandCount: MIH band count m used when the MIH index is active.
    ///     Default .m16 (sub_bits=16), optimal for the 50k default threshold
    ///     per §1.6 (log2(50000)≈15.6 → m=16). Pass a different value if you
    ///     override mihThreshold significantly.
    ///   - residentMemoryLedger: The ledger the float-index admission gate
    ///     charges (PERSISTENCEKIT_SPEC I-22a). Default
    ///     `ResidentMemoryLedger.shared`, the one cap for the whole process; a
    ///     host sets that cap once at startup. Pass a private ledger only to
    ///     isolate a store's accounting, as the admission tests do. A store
    ///     from `shared(for:sidecarURL:)` always charges the shared ledger.
    init(
        storage: any Storage,
        sidecarURL: URL? = nil,
        mihThreshold: UInt32 = 50_000,
        mihBandCount: MIHBandCount = .m16,
        deferredPendingLimit: Int = 50_000,
        hnswThreshold: UInt32 = hnswDefaultThreshold,
        residentMemoryLedger: ResidentMemoryLedger = .shared
    ) {
        self.storage               = storage
        self.shadowAdmission       = ShadowMutationAdmission.shared(for: storage)
        self.residentMemoryLedger  = residentMemoryLedger
        self.residentLedgerOwner   = "\(storage.configuration.estateID.uuidString)/\(UUID().uuidString)"
        self.mihThreshold          = mihThreshold
        self.mihBandCount          = mihBandCount
        self.hnswThreshold         = hnswThreshold
        self.arrayStore            = sidecarURL.map { ResidentArrayStore(sidecarURL: $0) }
        self.deferredPendingLimit  = deferredPendingLimit
        // Start with a private index pair; committed snapshot installation can
        // replace the pair atomically without mutating a serving index at awaits.
        let bf  = BruteForceIndex()
        let mih = MIHIndex(bandCount: mihBandCount)
        self.bruteForceIndex = bf
        self.mihIndex        = mih
        self.hotIndex        = bf   // starts as brute-force; promoted by _selectIndex
        // Float indices are built lazily per modelID on first findNearestFloat;
        // the map starts empty (no pre-built index).

        // Register for critical memory pressure on Apple platforms. The handler
        // evicts all cached float-lane indexes and falls back to the table scan.
        // The DispatchSource is retained for the actor's lifetime so deliveries
        // continue across the actor's existence. A Task is used to cross the
        // actor-isolation boundary safely.
        #if canImport(Darwin)
        let src = DispatchSource.makeMemoryPressureSource(
            eventMask: .critical,
            queue: .global(qos: .utility)
        )
        src.setEventHandler { [weak self] in
            guard let self else { return }
            Task { await self.evictFloatIndices() }
        }
        src.resume()
        self.memoryPressureSource = src
        #endif
    }

    /// Credit every charge this store holds back to `residentMemoryLedger`, so
    /// a released store leaves no bytes reserved against the shared cap.
    deinit {
        commitObservation?.cancel()
        commitWorker?.cancel()
        residentMemoryLedger.releaseAll(owner: residentLedgerOwner)
    }

    /// Rows per page forced by a test so a small table crosses page boundaries;
    /// 0 means the byte-budget default (`floatScanPageRows`).
    var floatScanPageRowsOverride = 0
}

// Here, not in VectorStore+ResidentCandidate.swift: it writes `sidecarRebuildCount`,
// whose `private(set)` setter only this file can reach.
extension VectorStore {

    func _buildResidentCandidate(
        _ snapshot: CommittedResidentSnapshot, revision: UInt64, allowSidecar: Bool
    ) async throws -> ResidentCandidate? {
        let candidateStore = arrayStore.map { ResidentArrayStore(sidecarURL: $0.sidecarURL) }
        var array = ResidentArrayStore.buildArray(from: snapshot.records, kind: .binary, stride: 32)
        if let candidateStore {
            var useSidecar = false
            if allowSidecar {
                try await candidateStore.load()
                guard residentRevision.value == revision else { return nil }
                let loaded = await candidateStore.snapshot()
                guard residentRevision.value == revision else { return nil }
                let stamp = await candidateStore.currentGenerationStamp()
                guard residentRevision.value == revision else { return nil }
                useSidecar = stamp == snapshot.generations && loaded.liveCount == array.liveCount
                if useSidecar { array = loaded }
            }
            if !useSidecar {
                try await candidateStore.rebuild(from: snapshot.records, generations: snapshot.generations)
                guard residentRevision.value == revision else { return nil }
                if allowSidecar { sidecarRebuildCount += 1 }
            }
        }
        let bruteForce = BruteForceIndex()
        let mih = MIHIndex(bandCount: mihBandCount)
        await bruteForce.build(from: array)
        guard residentRevision.value == revision else { return nil }
        await mih.build(from: array)
        guard residentRevision.value == revision else { return nil }
        return ResidentCandidate(store: candidateStore, array: array, bruteForce: bruteForce, mih: mih)
    }
}
