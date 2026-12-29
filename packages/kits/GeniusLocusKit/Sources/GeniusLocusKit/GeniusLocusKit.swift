// GeniusLocusKit.swift
//
// Over 150 lines: the actor's stored properties and its designated init stay in
// the primary declaration (an actor cannot add stored properties in an
// extension). Its methods live in GeniusLocusKit+<name>.swift.

import ConvergenceKit
import CorpusKit
import CorpusKitProviders
import FactExtractionKit
import LatticeLib
import Foundation
import LocusKit
import PersistenceKit
import QueueKit
import SubstrateML
import SubstrateTypes
import SynapseKit

/// The composition layer for the GeniusLocus substrate.
///
/// `GeniusLocusKit` is the public actor that coordinates N estates on
/// one device. Each estate is its own composed substrate (LocusKit with
/// SynapseKit and CorpusKit wired in) with its own manifest and its own
/// injected storage. Estates are isolated from one another: a handle
/// reaches exactly one estate's data.
///
/// Public surface:
///
/// - Lifecycle: `open(storage:owner:)` to admit a new estate into the
///   registry; `close(_:)` to remove it; `handles` to list what is
///   currently open.
/// - Nine-verb surface: `capture`, `recall`, `mutate`,
///   `withdraw`, `expunge`, `reanchor`, `propose`, `associate`,
///   `learn` — all implemented and dispatching to the underlying estate.
/// - Lattice-scoped read fan-out: `fanOutRecall(_:region:)` routes a
///   `RecallFrame` to every open estate whose zoom window overlaps the
///   query region, then aggregates results.
///
/// The per-estate unified audit log is read from the estate's
/// `_storagekit_audit` table by `auditLog(for:)`, not held in memory. Audit
/// chain verification is provided through the `verifyAuditChain` verb. The
/// Brain layer (standing-signal scheduler, matrix tier,
/// dreaming/maintenance daemons) is live.
///
/// Per the standing-signal serial-dispatch decision, the public type is an
/// actor so the registry is serialized by the actor model. No caller should
/// assume concurrent mutation of a single estate's state.
public actor GeniusLocusKit {

    /// Trace retention window in seconds: 30 days.
    ///
    /// Matches the dreaming daemon's prune window so any still-live trace
    /// row for a drawer is within the mark window used by `markRecallUsed`.
    /// Internal — only the verb surface and tests reference this constant.
    internal static let traceRetentionSeconds: TimeInterval = 30 * 24 * 60 * 60

    /// The production distillation function for the consolidation sweep:
    /// `defaultDistillFn`, the intra-item reduction with the contract-pinned
    /// default extractor. Named for the host outside the module (the ARIA
    /// resident) that passes it to `consolidationSweepReport` when it wires
    /// the consolidation standing signal.
    public static var consolidationDistillFn: @Sendable (SubstrateML.DistillationInput) -> DistillationOutput {
        defaultDistillFn
    }

    // MARK: - Per-estate registries
    //
    // ADDING A PER-ESTATE REGISTRY
    //
    // Every `[EstateHandle: …]` stored property below is a PER-ESTATE
    // REGISTRY, and a handle is equal across reopens of the same estate
    // (`EstateHandle.estateUUID` comes from the manifest, so estate identity
    // is a property of the substrate, not of the open). A registry that
    // `close` does not clear therefore survives into the next open of that
    // estate and resolves to state the caller never re-registered.
    //
    // A new registry needs a clearing line in BOTH of `close`'s paths in
    // `GeniusLocusKit+close.swift` — the estate-flush failure and the success
    // path — teardown-ordered if the value owns a worker, a lease, or a
    // connection (see `corpusKits` and `schedulers` there for the two live
    // examples). Both paths also clear the single `recallSettingsHandle` slot
    // when it names the handle, and then reset `recallSettingsState` to
    // `.unset`; a handle not open clears nothing.
    //
    // Close must clear every per-estate registry in both paths.
    // `EstateCloseCompletenessTests.closeClearsEveryPerEstateRegistry` checks
    // the success path: after close, reflection finds no registry holding the
    // handle, which catches a registry that test populates and close leaves.
    // Teardown ordering remains the author's judgement.

    /// Registry of currently-open estates keyed by handle.
    ///
    /// Package-level so that the coordinator and read-fan-out extensions in
    /// sibling files, and the package's test support, can reach the live
    /// `Estate` references without exposing them to callers outside the
    /// package. Production callers go through
    /// `estate(for:)` which round-trips the lookup with a clear error.
    package var registry: [EstateHandle: LocusKit.Estate] = [:]

    /// Registry of per-estate standing-signal schedulers. Empty until
    /// the first `registerStandingSignal` call against a given handle;
    /// the scheduler is minted lazily by `ensureScheduler(for:)` in
    /// `Brain/GeniusLocusKit+ensureScheduler.swift`. One scheduler per estate so the
    /// single-serial-lane decision applies per-estate, never across estates.
    internal var schedulers: [EstateHandle: StandingSignalScheduler] = [:]


    /// Registry of active and terminal COW branches keyed by `BranchID`.
    ///
    /// Branches are inserted on `glkDeriveBranch` and retained through
    /// all lifecycle states (`.active`, `.won`, `.merged`, `.discarded`)
    /// so that `glkPromoteBranch` and `glkMergeDrawers` can resolve a
    /// `BranchHandle` to its concrete `EstateBranch`. The in-memory
    /// estate is held here as long as the kit is alive; terminal branches
    /// are not automatically evicted (the audit trail must remain
    /// accessible per GLK SPEC I-7). A disqualification marker lives on the
    /// same `EstateBranch`, so it is kept with the entry: it survives a parent
    /// close and reopen on this kit instance. A process restart drops the
    /// registry, and with it every marker.
    internal var branches: [BranchID: EstateBranch] = [:]

    /// The caller-supplied `Storage` for each open estate, retained so
    /// the grant surface can build a `GrantStore` backed by the estate's
    /// own database. Captured in `open`, dropped in `close`. The
    /// coordinator never shares a storage across estates, so this keeps
    /// grants in the same backend as the estate they belong to.
    package var storages: [EstateHandle: any Storage] = [:]

    /// Per-estate `CorpusContentEngine` instances for BM25 and embedding
    /// recall lanes (attached mode: whole-Drawer index units, Drawer IDs across
    /// every lane).
    ///
    /// Populated via `registerCorpus(_:for:)` after an estate is opened.
    /// The RecallDirector reads this registry to drive `corpusOnly` and
    /// `hybrid` BM25/vector lanes. Dropped when the estate is closed.
    package var corpusKits: [EstateHandle: CorpusContentEngine] = [:]

    /// Per-estate cache of the encode lane's unqueued-owed count, so a status
    /// poll stays cheap (see `encodeUnqueuedOwedForStatus`): the count, when it
    /// was computed, and the indexed (`corpus.count()`) and blocked
    /// (`ingestBlockedOwed`) counts it was computed from. Dropped when the
    /// estate is closed.
    internal var encodeOwedCache:
        [EstateHandle: (value: Int, computedAt: Date, indexed: Int, blocked: Int)] = [:]

    /// Wall clock the owed-count cache ages against; a property so tests inject
    /// time.
    internal var owedClock: @Sendable () -> Date = { Date() }

    /// How many drawer-status counts ran for the owed count (test seam: a
    /// status poll that skips the count leaves this unchanged).
    internal var owedCountCalls = 0

    /// Seconds `reindexMissing` waits on an encode queue whose outstanding
    /// count is not falling before it stops waiting (see
    /// `defaultReindexStallWindow`). Instance state so a test can shorten it.
    internal var reindexStallWindow: TimeInterval = GeniusLocusKit.defaultReindexStallWindow

    /// How long one encode-drain wait in `reindexMissing`'s small-delta tail
    /// goes without progress before it times out and
    /// `awaitDrainRetryingTimeout` checks the budget, then waits again. Each
    /// retry logs a warning, so 30 s keeps those lines sparse while the drain
    /// is held up. Instance state so a test can shorten it.
    internal var reindexDrainWindow: Duration = .seconds(30)

    /// Estates with a derived-state rebuild span in flight (reindexMissing
    /// backfill and/or a corpus basis retrain via reindexCorpus). A DEPTH,
    /// not a flag: nested/overlapping spans (reindexMissing's own retrain
    /// tail) increment and decrement symmetrically, and a close carrying a
    /// stale generation token (one issued before the estate's current open,
    /// or on a handle that was not open) is ignored and moves no count.
    /// Backs `derivedRebuildActive(for:)`, the `moot_rebuild_status` surface.
    /// Rebuild status is its own vocabulary, never a drain lane: a drain is a
    /// queue, a rebuild is an operation.
    internal var derivedRebuildDepth: [EstateHandle: Int] = [:]
    /// The derived-rebuild span generation per open estate: assigned fresh by
    /// `open` (`assignDerivedRebuildGeneration`, from
    /// `derivedRebuildGenerationSerial`) and carried by every span token
    /// issued during that open. Dropped in `close`, so a token issued before
    /// a close closes nothing after it, reopen or not.
    package var derivedRebuildGenerations: [EstateHandle: UInt64] = [:]
    /// Source of the span generations: incremented per generation assigned,
    /// never reused, so no two opens of any estate share one. The first
    /// generation assigned is 1, so generation 0 is never an estate's and
    /// serves as the token of a span opened on a handle that is not open.
    internal var derivedRebuildGenerationSerial: UInt64 = 0
    /// The running rebuild's progress per estate: the latest report (read by
    /// `moot_rebuild_status` as `data.progress`, cleared when the span closes)
    /// and the host's observer. A lock-guarded box rather than actor state so
    /// the retrain's progress closure records and notifies synchronously on
    /// the corpus executor, in order, with no hop back to this actor.
    internal var rebuildProgressBoxes: [EstateHandle: RebuildProgressBox] = [:]
    /// The host's container-centroid rebuild observer per estate.
    internal var centroidRebuildProgressObservers: [EstateHandle: CentroidRebuildProgressObserver] = [:]
    /// Open `beginDeferredFactVectors` scopes per estate.
    internal var factVectorDeferrals: [EstateHandle: Int] = [:]
    /// Containers the encode rider's coalesced room rollup has not rolled up
    /// yet, with the `now` each stamps (`rollupRoomsCoalesced`).
    internal var pendingRoomRollups: [EstateHandle: [UUID: Date]] = [:]
    internal var rootRebuildsOwed: Set<EstateHandle> = []
    internal var roomRollupsLanded: [EstateHandle: UInt64] = [:]
    internal var roomRollupsInFlight: [EstateHandle: Int] = [:]
    /// Estates whose `close` is still running. `close` drops the registry
    /// entry before its first await and clears the rest of the estate's state
    /// after its awaits, so `open` refuses an estate in this set as well as
    /// one in the registry: an open that landed during close would have its
    /// state wiped by close's later clearing.
    internal var closingHandles: Set<EstateHandle> = []
    /// Room container listings the anomaly sweep has made (`anomalyContainers`),
    /// a test seam: the per-batch debt read must make none.
    internal var anomalySweepRoomListings = 0
    /// The WAL bound, in pages, duty batches defer the estate and queue
    /// checkpoints to: `dutyCheckpointWALPages`, lowered only by the test seam
    /// `setDutyCheckpointWALPages(_:)` so a small estate can cross it.
    internal var dutyCheckpointWALBound = GeniusLocusKit.dutyCheckpointWALPages
    /// The largest admitted cohort this coordinator builds a wing lexicon for:
    /// `wingLexiconMaxDocuments`, lowered only by the test seam
    /// `setWingLexiconBudgetForTests(_:)`. Every wing-lexicon reader uses it.
    internal var wingLexiconBudget: Int = GeniusLocusKit.wingLexiconMaxDocuments
    /// The most sub-span windows one unionBest step 5.8 scoring call embeds on
    /// this coordinator: `SubSpanBudget.defaultMaxWindows`, lowered only by the
    /// test seam `setSubSpanWindowBudgetForTests(_:)`.
    internal var subSpanWindowBudget: Int = SubSpanBudget.defaultMaxWindows
    /// How deep the unionBest lexical lane reads on this coordinator:
    /// `SpanRerankStage.lexicalDepth`, lowered only by the test seam
    /// `setLexicalDepthForTests(_:)`. The plan carries it as the bm25 depth.
    internal var lexicalDepth: Int = SpanRerankStage.lexicalDepth
    /// The per-pass limit `reindexMissing` uses on this coordinator:
    /// `reindexMaxJobsDefault`, lowered only by the test seam
    /// `setReindexMaxJobsForTests(_:)`.
    internal var reindexMaxJobs: Int = GeniusLocusKit.reindexMaxJobsDefault
    /// The budget `reindexCorpus` retrains every estate of this coordinator
    /// under in place of its backstop budget; nil (the backstops) unless the
    /// test seam `setRetrainingBudgetOverride(_:)` set one.
    internal var retrainingBudgetOverride: RetrainingBudget?
    /// The serving transport per estate; `.stdio` until the resident host
    /// says otherwise. Read by the import tails.
    internal var serveTransports: [EstateHandle: ServeTransport] = [:]

    /// Subject-backfill producer registry: the pluggable producer that
    /// writes subjects for subject-debt rows. The registry starts empty;
    /// tests inject stubs. While empty for a handle, the
    /// `subject_backfill` drain lane does not render (barrier-safety:
    /// the benchmarker gates unknown lanes) and the sweep refuses.
    internal var subjectProducers: [EstateHandle: any SubjectProducer] = [:]

    /// Subject-backfill lane waits: the wait an `.unavailable` producer
    /// answer records, per estate, in memory only. Replacing the producer
    /// leaves it; `close` drops it.
    internal var subjectBackfillWaits: [EstateHandle: SubjectBackfillWait] = [:]

    internal var spanEncodeFailing: [EstateHandle: SpanEncodeFailing] = [:]

    /// Opaque fault token used by optional migration targets' resume proofs.
    /// The core stores no historical migration type or state machine.
    internal var _migrationFaultTokenStorage: String? = nil

    #if DEBUG
    /// Test seam: runs before every receiver acceptance and fails it with the
    /// error it throws. Compiled into debug builds only.
    internal var receiverAcceptanceFault: (@Sendable (String) throws -> Void)? = nil

    /// Test seam: the gate that decided each estate's last receiver
    /// acceptance; `close` drops the estate's entry. Compiled into debug builds only.
    internal var receiverAcceptanceDecisions: [EstateHandle: ReceiverAcceptanceDecision] = [:]
    #endif

    /// Per-estate `VectorStore` instances for Hamming nearest-neighbour recall.
    ///
    /// Populated via `registerVectorStore(_:for:)`. Expected to be keyed by
    /// drawer IDs (not chunk IDs) so RecallDirector hits join directly to
    /// LocusKit `Drawer` rows. Dropped when the estate is closed.
    internal var vectorStores: [EstateHandle: VectorStore] = [:]

    /// Per-estate index state of the registered Corpus (`corpus_index_state` on
    /// the storage the Corpus was opened over). Every read of the shared
    /// VectorStore drops the content ids CorpusKit has tombstoned there
    /// (`LiveContentFilter`). Populated by `registerCorpusIndexState(_:for:)`
    /// when the estate opens with a Corpus; dropped when the estate is closed.
    internal var corpusIndexStates: [EstateHandle: CorpusIndexStateStore] = [:]

    /// Per-estate `SpanEncoder` for the recall rerank stage and the
    /// `spanEncode` duty. Populated by `activateSpanEncoder(for:seedIfAbsent:)`
    /// when the estate's `embedding_provider` is `"encoder"`, an active
    /// `encoder_models` row is recorded and the model loads; absent otherwise
    /// (lexical-only recall). Dropped when the estate is closed. See
    /// GeniusLocusKit+EncoderActivation.swift.
    internal var spanEncoders: [EstateHandle: any SpanEncoder] = [:]
    internal var bulkSpanEncoders: [EstateHandle: BulkSpanEncoderSlot] = [:]
    internal var spanEncoderMaker: SpanEncoderMaker?
    internal var pairScorerMaker: PairScorerMaker?
    /// Test seam: when set, `activeEncoderModelRecord(for:)` answers through
    /// this instead of the estate's `encoder_models` registry, so tests drive
    /// activation without an open estate's storage. Production code never
    /// sets it.
    internal var testActiveEncoderModelRecord: (@Sendable (EstateHandle) async throws -> EncoderModelRow?)?
    /// Test seam: when set, `provisionedEncoderBatch(for:)` answers through
    /// this instead of the estate manifest. Production code never sets it.
    package var testEncoderBatchRead: (@Sendable (EstateHandle) async -> Int)?
    /// Test seam: when set, span-encoder activation reads the thread setting
    /// (`SpanEncoderThreads.configured(environment:)`) from this instead of
    /// the process environment. Production code never sets it.
    package var testEncoderEnvironment: [String: String]?
    /// The compute unit each encoder lane asks for, from the estate settings
    /// (`setEncoderComputeUnits(_:)`); both on the Neural Engine by default.
    /// Read when an encoder is built. See EncoderComputeUnits.swift.
    internal var encoderComputeUnits = EncoderComputeUnits.default
    /// The recall effort and candidate pick in force, read by every recall
    /// (RecallSettings.swift); unset (low, score) until a host installs them,
    /// and again when `close` clears the slot.
    internal var recallSettingsState = RecallSettings.unset
    /// Where `setRecallEffort` / `setCandidatePick` persist: the estate whose
    /// preferences table `installRecallSettings(for:)` read. `close` clears it
    /// when it names the closing estate, and resets `recallSettingsState`.
    internal var recallSettingsHandle: EstateHandle?
    internal var runtimeAccountingContext: RuntimeModelAccountingContext?

    /// Handles whose encoder lane has been logged OFF this open (the
    /// `encoder_models` registry holds no active row, or the registry read
    /// failed on an open handle). The span-encode duty and the fact-vector
    /// pass retry activation every cycle while no encoder is registered; this
    /// set keeps the lane-off line to one per handle per open. Dropped when
    /// the estate is closed, so a reopen logs again, and never written for a
    /// handle that is not in the estate registry. See GeniusLocusKit+EncoderActivation.swift.
    internal var encoderLaneOffLogged: Set<EstateHandle> = []
    internal var encoderLaneOffLines = 0

    /// Per-estate runtime and active recipe for the distilled-fact standing
    /// duty. Registration is explicit; no model loads inside the long-lived
    /// server merely because an estate opens.
    internal var factExtractors: [EstateHandle: any FactExtractor] = [:]
    internal var localExecutionInputProviders: [EstateHandle: LocalExecutionInputProvider] = [:]
    internal var preferredWorkerConfigurations: [EstateHandle: PreferredWorkerConfiguration] = [:]
    internal var factExtractorRecipeIDs: [EstateHandle: String] = [:]
    internal var latticeScorers: [EstateHandle: LatticeScorerActivation] = [:]
    internal var factQualifiers: [EstateHandle: any FactQualifier] = [:]
    internal var factQualificationPolicies: [EstateHandle: FactQualificationPolicy] = [:]
    internal var factQualificationLanguages: [EstateHandle: String] = [:]

    /// Where encoder model directories live on this device. The product
    /// installs the production resolver via
    /// `setModelDirectoryResolver(_:)`; the default answers `nil` for every
    /// model id, so an estate provisioned with `"encoder"` on a device
    /// without the model runs lexical-only.
    internal var modelDirectoryResolver: any ModelDirectoryResolving = NilModelDirectoryResolver()
    /// Per-estate span rerank seams (encoder + span rows + head), registered by
    /// `registerSpanRerank(_:spanVectors:head:for:)`. Absent ⇒ the unionBest
    /// lane skips the span rerank stage (lexical-only, contract sheet §7).
    internal var spanRerankSources: [EstateHandle: SpanRerankSource] = [:]
    /// Checkpoint rows (lane rows and member rows) read by `updateLaneCentroids`
    /// since the kit was created. A test seam: a fold must read O(batch) rows,
    /// not every container in the estate.
    internal var centroidCheckpointRowsRead = 0
    /// Bytes of those rows read, and bytes of checkpoint rows the fold wrote.
    /// A test seam: a fold's bytes must not grow with the size of the
    /// containers it touches.
    internal var centroidCheckpointBytesRead = 0
    internal var centroidCheckpointBytesWritten = 0
    /// Test seam: the next N container-centroid commits are treated as lost
    /// races. The commit is skipped and `updateLaneCentroids` throws exactly
    /// as it does when a concurrent fold changed a lane row first, so a test
    /// can drive the post-commit retry in `foldDerivedSourceMutation` and
    /// `foldCapturedDrawerCentroids` deterministically. Production never sets it; zero means no effect.
    internal var centroidCommitLossesForTests = 0
    /// Test seam: taken and run once by `enqueueMissingInPasses` at the start of
    /// a pass (`setReindexPassStartHookForTests`), so a test can run a rival
    /// sweep between the sweep and the pass. Production never sets it; nil
    /// means no effect.
    internal var reindexPassStartHookForTests: (@Sendable () async throws -> Void)?
    /// Test seam: rivals `markContainerCentroidsDirty` writes to the refresh
    /// checkpoint, one per attempt, between its read and its compare-and-swap,
    /// so a test can make the marker lose its race deterministically
    /// (`forceCentroidDirtyMarkerRivalsForTests`). Production never sets it;
    /// empty means no effect.
    internal var centroidDirtyMarkerRivalsForTests: [CentroidDirtyMarkerRival] = []

    /// Per-estate cross-encoder lane: checked at open, loaded by the first
    /// rerank, released when idle, retried after a failed load, or registered
    /// by a host or test (`registerPairScorer(_:for:)`). Absent until a check
    /// runs. Dropped in `close`. See CrossEncoderLifecycle.swift.
    internal var pairScorers: [EstateHandle: CrossEncoderLane] = [:]
    /// The idle-unload and retry-wait values the lane runs under: the named
    /// constants by default, shorter ones from a test.
    internal var crossEncoderTimings = CrossEncoderTimings()
    /// Per-estate cross encoder of the bulk lane (whole-pool cross scoring
    /// under the developer signal log), held only when the two compute units
    /// differ (`pairScorer(profile:for:now:holding:lane:)`). Dropped in `close`.
    internal var bulkPairScorers: [EstateHandle: BulkEncoderSlot<any PairScorer>] = [:]

    /// Per-estate grant persistence. Built lazily on the first
    /// grant verb against a handle via `ensureGrantSurface(for:)`; the
    /// `grants` table lives in the estate's storage. Dropped in `close`.
    internal var grantStores: [EstateHandle: GrantStore] = [:]

    /// Per-estate scope-key custody. Built lazily alongside the
    /// `GrantStore`. Mode-1 scope keys live here in memory only; the
    /// vault is dropped in `close`, which discharges all held keys.
    internal var scopeVaults: [EstateHandle: ScopeKeyVault] = [:]

    /// Per-estate diary `DrawerStore` facade (dreaming sink). Built lazily
    /// by `ensureDiaryStore(for:now:)` on the first `addDiaryEntry(in:_:now:)`,
    /// `readDiaryEntries(in:agentName:lastN:)` or `proposeSystemState` call
    /// against a handle; the store is backed by the same `Storage` as the
    /// estate's LocusKit tier. Dropped in `close` (`GeniusLocusKit+close.swift`).
    internal var diaryStores: [EstateHandle: DrawerStore] = [:]

    /// Per-estate KGFact `DrawerStore` facade (verb surface). Built lazily
    /// by `ensureKGStore(for:now:)` on first use against a handle (the KG
    /// verbs, the Brain filing seams and the recall sensitivity count). Mirrors `diaryStores` — same backing `Storage`,
    /// separate facade to avoid cross-concern entanglement. Dropped in `close`.
    internal var kgStores: [EstateHandle: DrawerStore] = [:]

    /// Per-estate matrix tier snapshots for recall scoring.
    ///
    /// Populated via `registerMatrixTier(_:for:)` after an estate is opened
    /// and the caller has built or loaded a `MatrixTier` from the estate's
    /// unified audit log. The RecallDirector reads this registry to populate
    /// the `fieldFit`, `coOccurrence`, and `temporal` score columns during
    /// the `unionBest` lane's scoring pass. When absent, all three columns
    /// remain 0.0 (no matrix priors — correct behaviour for a fresh estate).
    /// Dropped when the estate is closed.
    internal var matrixTiers: [EstateHandle: MatrixTier] = [:]

    /// Per-estate graph cache snapshots for recall scoring.
    ///
    /// Populated via `registerGraphCache(_:for:)` after an estate is opened
    /// and the dreaming cycle has produced a graph projection. The
    /// RecallDirector reads this registry to populate the `graph` score
    /// column during the `unionBest` scoring pass. When absent, the column
    /// remains 0.0 — correct behaviour for a fresh estate with no graph
    /// data. Dropped when the estate is closed.
    internal var graphCaches: [EstateHandle: any GraphCache] = [:]

    /// Per-estate preference store snapshots for recall scoring.
    ///
    /// Populated via `registerPreferenceStore(_:for:)` after an estate is
    /// opened and the training daemon has produced preference weights.
    /// The RecallDirector reads this registry to populate the `preference`
    /// score column during the `unionBest` scoring pass. When absent, the
    /// column remains 0.0 — correct behaviour for a fresh estate. Dropped
    /// when the estate is closed.
    internal var preferenceStores: [EstateHandle: any PreferenceStore] = [:]

    /// Per-estate node topology providers for the `.nodeTreeNative` recall mode.
    ///
    /// Populated via `registerNodeTopology(_:for:)`. When present, the GLK
    /// `recallTunnels` path calls `provider.treeEdges(scope: nil)` exactly once
    /// (G1 — read-once-and-freeze) and unions the returned containment edges with
    /// the estate's stored tunnel edges before delivering the StructureGraph to the
    /// structural lenses. When absent, `recallTunnels` returns only stored tunnels
    /// (existing behaviour, unchanged). Dropped when the estate is closed.
    ///
    /// Topology boundary invariant (G4): this registry stores ONLY the three-method
    /// GLKNodeTopologyProvider adapter — no content is accessible through it. Any
    /// node-content need routes through CorpusKit.
    internal var nodeTopologyProviders: [EstateHandle: any GLKNodeTopologyProvider] = [:]

    /// Per-estate mount lifecycle states.
    ///
    /// Tracks whether each open estate is fully mounted, quiesced, or draining.
    /// Set to `.mounted` on `open` or `provision`; updated by `quiesce`, `drain`,
    /// and `close`/`destroy`. `close` sets `.draining` right after dropping the
    /// registry entry and drops this entry after its awaits.
    ///
    /// The admin plane reads this registry via `mountState(for:)` to drive the
    /// Estates view lifecycle badges in the moot-mgr GUI (GENIUSLOCUSKIT_SPEC § PROVISION, EstateMountState).
    package var mountStates: [EstateHandle: EstateMountState] = [:]

    /// Per-estate DrawerStore facade for temporal reads.
    ///
    /// Built lazily by `ensureFingerprintStore(for:now:)` in `Brain/GeniusLocusKit+ensureFingerprintStore.swift` on the
    /// first `glkFingerprintsCaptured` or `glkFingerprintBitSeries` call. Follows the
    /// same pattern as `diaryStores` — backed by the same `Storage` as the estate,
    /// separate facade to avoid cross-concern entanglement. Dropped in `close`.
    internal var fingerprintStores: [EstateHandle: DrawerStore] = [:]

    internal var matrixRefreshWorkers: [EstateHandle: MatrixRefreshWorker] = [:]
    internal var matrixFrozenHandles: Set<EstateHandle> = []
    internal var matrixRecordStores: [EstateHandle: MatrixRecordStore] = [:]

    /// Per-estate dreaming QueueKit handles.
    ///
    /// Lazy-mounted by `ensureDreamingQueue(for:)`, including on qualifying
    /// non-frozen external recalls, and cached for the handle. Non-frozen SQLite
    /// estates open the shared encrypted queue.sqlite used by encode and signals
    /// (one queue, many streams), with stream_id = "dreaming". Frozen handles
    /// and other backends use a transient in-memory queue without opening the
    /// sibling. A handle not in the registry (closed, closing, or never opened)
    /// gets no entry: `ensureDreamingQueue(for:)` throws `estateNotOpen`. Frozen
    /// external recalls skip dreaming enqueue.
    /// Dropped in `close` so no handle outlives the estate.
    internal var dreamingQueues: [EstateHandle: QueueKit] = [:]

    /// Per-estate HLC generators for the dreaming queue.
    ///
    /// One HLC per estate, derived from the estate UUID the same way the signals
    /// scheduler derives its HLC (first four UUID bytes big-endian → Int32 nodeID),
    /// so each estate produces a distinguishable monotone HLC family. Minted
    /// alongside the dreaming queue in `ensureDreamingQueue(for:)`.
    /// Dropped in `close` alongside `dreamingQueues`.
    internal var dreamingHLCs: [EstateHandle: HLCGenerator] = [:]
    /// The recall-trace writer pass in flight per estate
    /// (GeniusLocusKit+writeRecallTraceJobs.swift): each new pass awaits the
    /// one before it, so a reader's drain never reads ahead of a writer
    /// transaction. Dropped in `close` alongside `dreamingQueues`.
    internal var recallTraceWriteChains: [EstateHandle: Task<RecallTraceWriteReport, Never>] = [:]
    /// The recall-trace writer's Calm scheduling back-off per estate
    /// (GeniusLocusKit+writeQueuedRecallTraces.swift): its no-progress pass
    /// count and next attempt; absent → base cadence. In memory only.
    /// Dropped in `close` alongside `dreamingQueues`.
    internal var recallTraceCalm: [EstateHandle: DutyCalm] = [:]
    /// Duties this process has queued and not yet drained, per estate: the
    /// single-occupancy guard for `enqueueDuty` (GeniusLocusKit+EnqueueDuty.swift).
    internal var dutyQueued: [EstateHandle: Set<DutyKind>] = [:]
    internal var pendingRetrainReasons: [EstateHandle: RetrainBasisReason] = [:]
    /// Host-supplied batch limits per estate (DutyLimits.swift); absent →
    /// `DutyLimits()`.
    internal var dutyLimitsByHandle: [EstateHandle: DutyLimits] = [:]
    #if MOOTX01_DEVELOPER
    /// Recall signal log per estate (RecallSignalLog.swift): the path and
    /// the run id its query header carries; absent → no log is written.
    /// Developer builds only. Dropped in `close`.
    internal var signalLogByHandle: [EstateHandle: RecallSignalLogTarget] = [:]
    #endif

    /// The union-best fetch cache per open estate (RecallFetchCache.swift,
    /// RECALL-PLAN-01 § 8.1): the last two fetched pools, served to a later
    /// call with the same fetch key within the window while the generation
    /// below is unchanged. Dropped by every generation bump and in `close`.
    internal var recallFetchCaches: [EstateHandle: RecallFetchCache] = [:]
    /// The recall mutation generation per estate: bumped by every write
    /// verb, duty run and registration that can change what a recall reads
    /// (`bumpRecallGeneration`), so a cached fetch never outlives a write.
    internal var recallGenerations: [EstateHandle: UInt64] = [:]
    /// The duty census's audit cursor as each running basis retrain found it
    /// (`basisRetrainBegan`), nil inside for a census with none yet; taken by
    /// `recordRetrainOutcome` to see whether a fold ran during the retrain.
    /// Dropped in `close`.
    internal var retrainEntryCensusCursors: [EstateHandle: HLC?] = [:]
    /// The reads the last union-best recall on each estate made
    /// (`RecallReadCounts`, the read-count contract's observation point).
    internal var lastRecallReadCounts: [EstateHandle: RecallReadCounts] = [:]
    /// The incremental duty census per open estate (DutyCensus.swift): the
    /// audit cursor last folded, the duties whose count may have changed,
    /// and the last count per duty. Dropped in `close`.
    internal var dutyCensusByHandle: [EstateHandle: DutyCensus] = [:]
    /// The anomaly sweep's retained owed set per open estate
    /// (GeniusLocusKit+anomalyFlagSweep.swift): listed from the tree once per open, fed by
    /// the audit fold and the dirty marks, drained by the batches. Dropped
    /// in `close`.
    internal var anomalySweepOwedByHandle: [EstateHandle: AnomalySweepOwed] = [:]
    internal var factVectorCursors: [EstateHandle: String] = [:]
    /// The span-encode duty's retired-fact sweep cursor per open estate
    /// (GeniusLocusKit+runFactVectorBatch.swift `runFactVectorBatch`): the last holder id the
    /// previous sweep read, so the next sweep reads the holders after it and
    /// a holder whose delete keeps failing cannot hold back the holders
    /// behind it. Absent → the sweep starts at the lowest holder id. In
    /// memory only: a restart starts from the lowest id again. Dropped in
    /// `close`.
    internal var retiredFactSweepCursors: [EstateHandle: String] = [:]
    internal var factsBackfillCursors: [EstateHandle: String] = [:]
    /// The detached fact pass of an import tail whose drawer pass had
    /// nothing to do (Intake/GeniusLocusKit+payOwedFactVectorsDetached.swift), per
    /// open estate: its task, so it can be awaited (`factVectorPassTask`)
    /// and cancelled; the serial naming this run, so a run that outlives a
    /// close (and a reopen of the same handle) never touches the next run's
    /// entry or span; and whether another import tail asked for a pass while
    /// this one ran, in which case it walks the debt once more before it
    /// finishes. Cancelled and dropped in `close`, both paths.
    internal var factVectorPasses: [EstateHandle: FactVectorPass] = [:]
    /// Source of `FactVectorPass.serial`: incremented per pass started.
    internal var factVectorPassSerial: UInt64 = 0
    /// Whether the MOST RECENT `reindexCorpus(handle:now:)` call for
    /// this estate fully completed (`true`) or was DEGRADED — a document or
    /// time backstop was reached and the serving basis was kept (`false`).
    /// Recorded by `reindexCorpus`; read by the resident's
    /// `enqueueOwedDuties`, which after a degraded retrain (`false`) does not
    /// queue the retrain again on this open. Absent (no retrain yet on this
    /// open) does not hold the retrain back: it is queued while owed.
    internal var lastReindexCompleted: [EstateHandle: Bool] = [:]

    // The encode queue, its drain workers and ingest retry live in CorpusKit
    // (Corpus+IngestEnqueue.swift). GLK reaches them through `corpusKits[handle]`:
    // it enqueues work and, via the Corpus `onEncoded` callback, rolls up the
    // touched LocusKit rooms.

    /// Per-estate active sync engine entry (ConvergenceKit backend + label).
    ///
    /// Registered via `registerSyncEngine(_:backendName:for:)` after `open(_:owner:)`.
    /// When present, `syncStateToken(for:)` queries `entry.engine.state` and formats
    /// the canonical token using `entry.backendName`. When absent the estate is
    /// local-only: `syncStateToken(for:)` returns `"local-only"`.
    ///
    /// `backendName` ("none", "cloudkit", "federation") is stored alongside the
    /// engine because `SyncEngine` is a protocol and GLK imports only the base
    /// `ConvergenceKit` module — it cannot recover the concrete type name without
    /// importing backend-specific targets. The caller supplies the label at
    /// registration time, keeping GLK's import surface minimal.
    ///
    /// Dropped in `close` so no engine reference outlives the estate.
    internal var syncEngines: [EstateHandle: SyncEngineEntry] = [:]

    // MARK: — Recall degradation test seams (P1 fail-loud contract)

    /// Test-only: when non-nil, the Hamming vector lane returns this error instead
    /// of calling `VectorStore.findNearest`. Consumed on the first call that checks
    /// it; subsequent calls behave normally. Never set in production code.
    ///
    /// Named with a `_test` prefix so future agents cannot mistake this for a
    /// production toggle. Visible to `@testable import GeniusLocusKit` only.
    var _testForceVectorHammingError: Error? = nil

    /// Test-only: when non-nil, `compileSketch` returns this error instead of
    /// calling `corpus.embed`. Consumed on the first call; subsequent calls behave
    /// normally. Never set in production code.
    var _testForceEmbedError: Error? = nil

    /// Test-only: when non-nil, the structured pool load (`estate.getDrawers` in
    /// step 5.5 of `recallUnionBest`) returns this error. Consumed on the first
    /// call; subsequent calls behave normally. Never set in production code.
    var _testForcePoolGetDrawersError: Error? = nil

    /// Test-only: when non-nil, the MMR body-hydration step (step 9.5 of
    /// `recallUnionBest`) returns this error. Consumed on the first call;
    /// subsequent calls behave normally. Never set in production code.
    var _testForceMMRHydrationError: Error? = nil

    /// Test-only: when non-nil, the returned-hits body-hydration step (step 10.5
    /// of `recallUnionBest`) returns this error. Consumed on the first call;
    /// subsequent calls behave normally. Never set in production code.
    var _testForceReturnHydrationError: Error? = nil

    /// Test-only: when non-nil, the hybrid lane's `estate.getDrawers` call for
    /// frontier candidates returns this error. Consumed on the first call;
    /// subsequent calls behave normally. Never set in production code.
    var _testForceHybridGetDrawersError: Error? = nil

    /// Test-only: when non-nil, the corpusOnly lane's `estate.getDrawers` call
    /// for fused candidates returns this error. Consumed on the first call;
    /// subsequent calls behave normally. Never set in production code.
    var _testForceCorpusOnlyGetDrawersError: Error? = nil

    // MARK: — Recall-trace queue test seams (GeniusLocusKit+RecallTraceTestSeams.swift)

    /// Test-only: when non-nil, the next `enqueueRecallTraceJob` logs this
    /// error and returns `.failed` with nothing queued. Consumed on use.
    /// Never set in production code.
    var _testRecallTraceEnqueueError: Error? = nil

    var _testRecallTraceInsertError: Error? = nil
    var _testRecallTraceInsertRecalledAtMillis: Int64? = nil

    /// Test-only: when set, the next batch the recall-trace writer commits is
    /// released instead of acked. Consumed on use. Never set in production code.
    var _testRecallTraceAckLoss = false

    /// Counts the foreground calls in flight; duty drains yield while it is busy.
    public nonisolated let foregroundGate = ForegroundGate()

    /// Construct an empty kit. The estate registry starts empty;
    /// callers admit estates via `open(storage:owner:)`.
    public init() {
        GLKLog.kit.debug("GeniusLocusKit initialized with empty registry")
    }
}
