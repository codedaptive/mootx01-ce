---
title: CorpusKit Interface
status: accepted-1.1-target
authors: MOOTx01 maintainers
date: 2026-12-28
spec_type: kit
version: 25.1.0
description: "Interface contract for CORPUSKIT. 9.1.0: MINOR. Version follows the SPEC's guard-6 sentinel rule (S-448, S-422(c)); no interface change. 9.0.0: MAJOR. Rust BM25 and inverted-index reads report failed loads, as Swift throws: `bm25_top_k_by_source{,_within}` return `CorpusKitResult`; `InvertedIndexStore` `build_index`/`top_k`/`top_k_within`/`document_count` return `StorageResult`; `try_top_k_within` removed. 8.0.0: MAJOR. BundleStore chunks schema version 5 (S-303 under R-322); stored CorpusKit 1-4 refused at open; backfill derivation added. 7.0.4: PATCH. Clarifies legacy Corpus callback ordering before terminal replies; no signature change. 7.0.3: PATCH. Rust counts path matches Swift on the three B-22 findings; no API change. 7.0.2: PATCH. Aligns the lifecycle refusal, records the R-315 erasure-fact caller contract, and updates twin test citations; no API change. 7.0.1: PATCH. Version follows the SPEC's R-319 disposition; no interface change. 7.0.0: MAJOR. S-211 defines immutable erasure facts, frontier-qualified chunk identity, bounded scrubbing, and transactional sync retirement; expunge requires the caller instant and the one-argument erasure key is removed. 6.1.0: MINOR. Adds the typed guard CorpusKitError.ingestAccountingMaintenanceRequired (Swift) / IngestAccountingMaintenanceRequired (Rust), the fourteenth error case; the internal accounting foundation in both ports, with no public signature (the CorpusKitIngestWork v1 declaration, the structural marker reader, the checkpoint and snapshot readers, the CIMV and CIAT frames, the checked epoch successor, and the counts and basis seams that take the caller's row store); and the attached accounting bootstrap entries, which are pending and have no approved signature. 6.0.0: MAJOR, S-187 as scoped by S-188. The chunk clock's full-width ordering key: the standalone BundleStore chunks table gains physical_time, logical_count and node_id (CorpusKit v3 declaration, no migration step; a store created by an earlier build of that declaration is not supported and must be rebuilt), indexed by idx_chunks_hlc; the packed chunks.hlc is kept for de-duplication only. The seed is the largest full-width stamp (selectChunkSeed), and seeding never fails. Chunker.chunk and chunk throw CorpusKitError.counterExhausted / CounterExhausted, the chunk clock's only refusal, instead of trapping. BundleStore.insert takes now and stamps created_at with it. A permanent refusal of a queued write is replied blocked once and recorded as refused content, read through ingestRefusedContent() on CorpusContentEngine (async throws, as ingestBlockedOwed) and Corpus. Copy-and-commit is per chunk-clock allocation, not whole-batch: direct batch ingest and serial import keep earlier committed bundle and keyword-postings windows, and sharded import allocates every item's stamps before any bundle or postings write, so a stamping refusal imports nothing. S-194 and S-202 ride the same MAJOR: `CorpusContentRecord` gains a required `filedAt` (Rust `filed_at_millis`, after `text`), filled by its content source, and every vector the content engine writes (indexing, the drain, reindex, the retrain backfill and the dense float recompose) is filed at its record's date. The enqueue's `writeInstant` / `write_instant_millis` (renamed from `capturedAt` / `captured_at_millis`) feeds only the submission stamp, and the work instant never files a vector (SPEC I-26, B-9). A source that cannot supply a date supplies the content's capture time, never a reindex's write instant. The standalone `CorpusDocumentStore` files a document at its `created_at` capture time. The Rust drain's counts commit and settle take the batch instant, not the wall clock. The Rust counts row's `updated_at` is epoch milliseconds (`updated_at_millis`; rows in the old seconds unit are rebuildable derived state, not converted), and `recomposeDenseVector(id:)` / `recompose_dense_vector(id)` take no instant. S-200 rewords SPEC I-2 (docs only). S-158: no public signature changes; a counts restore miss on an established basis records CorpusPathReason noCountsRow and retrains, forced or not, and basisRetrainOwed / basis_retrain_owed answers true for a trained slot with no counts row. S-197, S-205 and S-220 (declared reads): no public signature change; the frozen / read-only engine registers its declarations through openExisting / open_existing in both ports, WingLexiconStore opens its own payload declaration, the import queue opens QueueKit's schema on both connections, and the reindex latch's caller precondition (LocusKit's manifest, QueueKit's queue schema) is stated. The Swift-only rebuildAfterPhysicalRemoval deletes basis state before counts; no public signature change. 5.0.0: MAJOR, S-167. Chunker.chunk adds required now: Date with no default, and the public Rust chunk_with_default_hlc contract narrows to whole-sequence previews/tests in the same MAJOR. Separate internal storage-instance chunk and queue clocks apply SubstrateTypes I-28 to chunks.hlc and encode/import submissions, not the estate audit log. Chunk-only logical carry and zero clamp, plain full-width queue sends, leaf-lock discipline, identical serial/sharded stamps and the direct-insert, replica, simultaneous-instance and queue-reopen limits (SPEC I-26). An empty estate's chunk clock starts from the default fresh generator, so its first stamp at the clamped instant 0 has logical count 1. The engine work instant is derived from the job's submission stamp: for a non-negative captured instant it equals the captured instant while no earlier submission on the estate's queue clock carried a later instant; otherwise it is the later instant (a fresh clock starts at physical 0, so a negative captured instant yields physical 0; one opener's captures 1000 then 999 both stamp physical 1000; interleaved openers can do the same); the queue clock sends the caller instant as given, with no explicit clamp; unseeded stamping is invalidConfiguration / InvalidConfiguration. The bulk-import note covers both ports (Swift internal Corpus.ingestBatchImport; BM25 shards, no embedding), and the queue-clock tests join the inventory. The internal estate clocks leave the public-declaration concordance table for an anchored note after it, and the Chunker row gains file:line anchors and a named test binding for chunk_with_default_hlc. The canonical chunk_clock_vectors.json covers only the chunk clock. SPEC and INTERFACE move together. 4.1.1: documentation only, no API change. The retired-key counts operations (4.1.0) now state the actual file split: the Swift report types, the Swift store extension and the diagnostic inspection are in Sources/CorpusKit/CorpusCountsUpgrade.swift, and the Rust store methods and the implementation with its report types are in rust/src/corpus_provider_counts_store.rs and rust/src/counts_upgrade.rs. The Rust report and observation derive Debug, Clone, PartialEq and Eq, and the Rust enums derive Debug, Clone, Copy, PartialEq and Eq. Swift inspection reads without a transaction, while Rust inspection and deletion run in one Serializable transaction. A repeated delete reports no observation for the removed key and still reports every other row. A non-TEXT key column or non-BLOB counts column is a fatal storeUnavailable, and a malformed frame inside a BLOB is preserved. The frozen grammar is validated against the stable v1.0.40 source at 06574f2c377ef384cf814bb99286abd70dc860cd; the earlier receipt SHA was malformed. 4.1.0: MINOR, additive. Adds the owner upgrade operations on CorpusProviderCountsStore for retired-key counts rows in both ports (inspect_retired_legacy_counts / delete_retired_legacy_counts; inspectRetiredLegacyCounts / deleteRetiredLegacyCounts), their report type CorpusCountsUpgradeReport, and the observation, classification, reason and action types (SPEC B-14; S-150, S-155). No existing signature, helper, restore path or reindex latch changes. 4.0.5: documentation only, no API change. The Rust legacy Corpus ingest, ingest_batch and reindex paths pass the caller's now_millis to SynapseKit unchanged, matching Swift, so a vector row's filed_at is the caller's exact instant rather than that instant divided by 1000. 4.0.4: documentation only, no API change. The Swift tests for the seven engine invariants are back in CorpusContentEngineTests.swift under their Rust twins' names (R-14), the § 9 content-engine row drops the K-538 label, and SPEC and INTERFACE move together to one version (K-552, R-2). 4.0.3: documentation only, no API change. The unread fixture Tests/SharedVectors/n_provider_per_signal.json is deleted (its signals were retired providers and its readers are gone). 4.0.2: documentation only, no API change. The § 9 content-engine row and the 4.0.1 coverage note carry the label Known divergence (BUG K-538): the Swift port lost seven engine-invariant tests whose Rust twins run, and corpus-swift-engine-test-gaps restores them. 4.0.1: documentation only, no API change. The 11 zero-byte Swift test files left empty by the dense-lane retirement are removed; the test-command note and the § 9 concordance now say no Swift test reads embedding_provider_vectors.json; no test in either port reads n_provider_per_signal.json. 4.0.0: the removal verb takes the caller's clock in both ports (K-379, R-139): Swift removeContent(id:now:) loses its Date() default, and Rust remove_content(id, now_millis) replaces its SystemTime read, so the tombstone's updated_at is the caller's instant; the § 9 content-engine row drops remove_content from its known gaps (MAJOR; R-152 item 3). 3.21.3: the § 9 concordance row for the content engine states that rebuildAfterPhysicalRemoval is Swift-only by ruling R-71, not a gap; the other listed gaps are unchanged (documentation only, no API change). 3.21.2: the rebuildAfterPhysicalRemoval row and its paragraph cite R-71 (Swift-only, an accepted difference, not a gap); the EmbeddingModel selector, its legend and the § 7 paragraph cite R-241 for the platform split (documentation only); the drain-progress tests progressingBatchSettles / progressing_batch_settles no longer depend on wall-clock timing, and the Swift late-busy test takes its progress mark per busy pass, as the Rust twin does (test-only, both ports); no production code or signature change. 3.21.1: the legacy Corpus init (init(storage:models:) / Corpus::open_many) throws invalidConfiguration / InvalidConfiguration for an empty model list, where it threw storeUnavailable (SPEC § 6, K-283); the precondition names the error; both ports, no signature change. 3.21.0: § 4 states the kit-wide rule for unclassified lower-kit errors (SPEC § 6, R-220), with each port's own reporting; the engine and legacy drain notes cite it (documentation only, no code or API change). 3.20.0: the encode drain barrier restarts its wait on progress after the most recent busy-failed pass and reports a stalled window as drainTimeout / DrainTimeout (a new error case, SPEC B-31); the Rust await_ingest_drain_within(window) is added; the legacy Corpus.awaitIngestDrain throws drainTimeout; both ports. 3.19.4: the child-death clear names the mootai child (documentation only, no API change). 3.19.3: the compiled-cache text no longer describes an inline host (documentation only, no API change). 3.19.2: the three citations of the R-71 shared-families ruling read 'ruling R-71 (shared families)' (documentation only, no API change). 3.19.1: comments only, no API change. PersistenceKit 7.5.0 creates the partial index idx_corpus_index_state_shared_rows_retained after the migration ladder, so a v1 estate opens on PostgreSQL as well as SQLite; both ports. 3.19.0: the index-state store's retained-tombstone read (sharedRowsRetainedContentIDs) reads through the partial index idx_corpus_index_state_shared_rows_retained on corpus_index_state(content_id) WHERE (operational_bitmap & 65537) = 65537, created idempotently on open with no schema version change; both ports. 3.18.0: recall, the keyword reads and the float-lane nearest and farthest reads exclude tombstoned content IDs in every representation family (SPEC I-25); the index-state store gains removedContentIDs(among:), sharedRowsRetainedContentIDs(), clearSharedRowsRetained(contentIDs:) and a sharedRowsRetained flag on softRemove, and adds clearAllExceptRetainedTombstones, with clearAll unchanged; both ports. 2.9.0: adds bounded, cancellable LSA retraining and outcome reporting while preserving the existing unbounded reindex entry point. 3.0.0: the encoder factories and seams take a requested compute unit; ComputePlacement gains cpu, fallbackOrder, on(_:) and fallback(_:reason:) and drops gpuFallback(reason:); the Rust placement types, ONNX loads and candle placement are listed. 2.42.0: CorpusContentRecord.lexicalIndexText / lexical_index_text, the keyword-only reindex reindexKeywords(now:) / reindex_keywords() and KeywordReindexReport; both ports. 2.43.0: the scoped dense reads floatNearestPerSignalWithDiscrimination(query:queryVectors:limit:metric:within:) / float_nearest_per_signal_with_discrimination_within and floatFarthestPerSignal(query:limit:metric:within:) / float_farthest_per_signal_within; both ports. 3.6.2: combines two development lines (both changelogs kept)."
package: CorpusKit
languages: [swift, rust]
relates_to:
  - CORPUSKIT_SPEC.md  (the contract this interface implements)
  - the package-dependency rule  (authorizes the IntellectusLib dependency)
purpose: |
  Accepted 1.1 public API target for CorpusKit in both ports: the
  content-source contract, standalone content store, operating modes,
  canonical CorpusContentHit result, whole-content and optional standalone
  passage policies, BM25/vector retrieval, provider surfaces, and
  synchronization/migration seams. Chunk, Chunker, ScoredChunk, and
  BundleStore remain a standalone 1.0 compatibility surface and are not
  used by GeniusLocusKit.
---

# CorpusKit Interface

## RoomTopicStore

The implementation lives in `CorpusKitProviders` (Swift) and
`corpus-kit-providers::room_topic_store` (Rust), using the existing storage,
basis and vector abstractions.

| Public surface | Meaning |
|---|---|
| `RoomTopicDocument` | Source ID, chest ID, revision, digest, text, raw state and sensitivity. |
| `RoomTopicMembershipRow` | ID, chest ID, raw state and sensitivity, without document text. |
| `RoomTopicBuildOptions` | Rank, maximum iterations/documents/cells, seed and minimum sources. |
| `RoomTopicBuildReport` | Requested/covered counts, old/new generation, completion/reason, rank, iterations and reconstruction RMS. |
| `RoomTopicRead` | Generation, model ID, rank, topic labels and ranked chests with source IDs. |
| `modelID(roomID:)` / `model_id` | Canonical room-scoped NMF identifier. |
| `build` | Room, membership revision, cohort, options, time, current-cohort and cancellation inputs. |
| `isCurrent` / `is_current` | Compare the stored membership revision. |
| `membershipNeedsRebuild(roomID:membership:)` / `membership_needs_rebuild(room_id, membership)` | Without a serving basis, rebuild for at least three rows. With one, rebuild when any stored member was stored without a state or tier, when any stored ID is absent from the membership, or when a stored member's chest, state or tier differs from its row. Otherwise rebuild when added IDs reach 10% of the stored membership (at least one ID). A repeated ID: the last row counts. The read (`query`) is unavailable exactly when this returns true. |
| `needsRebuild(roomID:currentDocuments:)` / `needs_rebuild(room_id, current_documents)` | Without a serving basis, true at three or more documents. With one, true when any stored member was stored without a state or tier, when any stored ID is missing from the current documents, or when a current document's chest, revision, digest, state or tier differs from the stored member's. Otherwise true when added IDs reach 10% of the stored members (at least one ID). A repeated ID: the last row counts. The read (`query`) is unavailable exactly when this returns true. |
| `owedRooms` / `owed_rooms` | Sorted rooms needing a generation. |
| `query` | Room, query text, limit, current documents and optional allowed source IDs. Returns nil with no serving basis, and exactly when `needsRebuild` would return true: a stored member is missing from the current documents, differs in chest, revision, digest, state or tier, or was stored without a state or tier, or added IDs reach 10% of the stored members (at least one ID). Added IDs below that serve and are not part of the read. A repeated ID: the last row counts. |

Swift operations are asynchronous and throwing; Rust uses Result and its
existing synchronous store interface. `RoomTopicLabel` and `RoomTopicChest`
carry labels and authorized member evidence. Concrete `query` returns the
view; separate proposed `topicVector`/`labels` APIs are not implemented aliases.
Both ports preserve the distinction between stored membership checks and full read-time cohort validation.

## PPMI and wing lexicon values

The `SubstrateML` PPMI interface consists of `DirectedPairCount`,
`PPMIRequest`, `PPMINeighbour`, `PPMIResult`, and `PPMIError` in Swift and
their Rust counterparts. `PPMI.neighbours(request:)` /
`ppmi::neighbours(&request)` returns a bounded sparse top-N result;
`PPMI.encode(score:)` / `ppmi::encode(score)` writes the millibit Int16
payload. The shared numerical fixture and limits are specified in the
[CorpusKit SPEC](CORPUSKIT_SPEC.md#wing-ppmi-lexicon).

`WingLexiconStore` exposes the following local storage surface in
`CorpusKitProviders`:

```swift
public actor WingLexiconStore {
    public init(storage: any Storage)
    public static func modelID(wingID: String) throws -> String
    public func foldBatch(wingID: String, membershipRevision: String,
        documents: [WingLexiconDocument], now: Date, maxDocuments: Int) async throws -> WingLexiconBuildReport
    public func foldMutations(wingID: String, changes: [WingLexiconChange], now: Date,
        into rows: any RowStore) async throws
    public func markDirty(wingID: String, reason: String, now: Date) async throws
    public func rebuild(wingID: String, membershipRevision: String,
        cohort: [WingLexiconDocument], now: Date, maxDocuments: Int,
        stillCurrent: @escaping @Sendable () async throws -> Bool) async throws -> WingLexiconBuildReport
    public func neighbours(wingID: String, term: String, limit: Int = 32) async throws -> WingLexiconRead
    public func owedWings() async throws -> [String]
}
```

```swift
public struct WingLexiconChange: Sendable, Equatable {
    public let sourceID: String
    public let previous: WingLexiconDocument?
    public let current: WingLexiconDocument?
    public init(sourceID: String, previous: WingLexiconDocument?, current: WingLexiconDocument?)
}
/// Test seam, SPI `Testing` (`@_spi(Testing) import CorpusKitProviders`):
/// counts-row checkpoint decodes made while bound.
@_spi(Testing) public final class WingLexiconDecodeProbe: Sendable {
    @TaskLocal public static var current: WingLexiconDecodeProbe?
    public init()
    public var decodes: Int { get }
}
```

Rust provides matching `WingLexiconStore::new`, `model_id`, `fold_batch`,
`fold_mutations(&self, wing_id, changes: &[WingLexiconChange], now_secs, rows)`,
`mark_dirty`, `rebuild`, `neighbours`, and `owed_wings` methods, the
`WingLexiconChange { source_id, previous, current }` struct, and, behind the
`test-seams` feature only, `WingLexiconStore::counts_decodes_on_this_thread() ->
u64` (checkpoint decodes on the calling thread) and `WingLexiconStore::fold_pair_entries_on_this_thread() -> u64` (rollback-record pair entries `fold_mutations` held on the calling thread). The providers crate also adds, test-only and behind `test-seams` (unix), `engine_refusal::test_seams::{read_with_canary, logging_switched_off}`, which forward to the private live log read and its `OS_ACTIVITY_MODE` check. With `onnx` and `test-seams` it adds `OnnxGraphSet::open_under_rule_for_test(directory, artifact, model_id, cache_dir, unit, rule, refused_in_process, note_refusal)` (`open` under the given refusal rule and the two process calls, with the process's intra-op thread count; `cache_dir` is `open`'s, `&Result<PathBuf, OnnxRuntimeError>`), `OnnxGraphSet::set_last_reattempt_for_test(&self, last: Option<Duration>)` (sets the last engine re-attempt's stamp on the re-attempt clock, `None` for a re-attempt due), at the crate root `warm_engine_entry_for_test(dir, artifact, cache) -> Result<ModelCompiledEntry, EncoderError>` (opens the artifact's smallest graph on the engine rung with `cache` as the model cache directory, so the engine's compiled entry is written there, then returns ModelRuntimeKit's read of that entry, `onnx_compiled_entry_from_default`), and the module `deadline_test_seams` (the bounded-call gate, its classifiers, the fall-back watch and the re-attempt clock's `now`, for the integration program). Behind `test-seams` it also adds, at the crate root, `with_scoped_lsa_max_cells_on_this_thread(cells, body)` (runs `body` with the wing LSA matrix budget set to `cells` on the calling thread, restoring the previous value on exit and on panic). `foldMutations` folds one source transaction's changes to a
wing into the caller's rows; its rules are in the [CorpusKit
SPEC](CORPUSKIT_SPEC.md#wing-ppmi-lexicon). Builds accept
the captured cohort, membership revision and maximum document count; reads
return the published generation and encoded neighbors. GLK owns admission and
current-cohort revalidation. Dirty, absent or changed generations are typed
unavailable outcomes rather than successful empty neighbor lists.

The payload schema is admitted by the GLK 1.11→1.12 capsule and by fresh
estate provisioning. It is local aggregate state, not a sync artifact. Each store
registers `payloadSchemaDeclaration` / `payload_schema_declaration()` on its own
storage instance through `openExisting` / `open_existing` before its first payload
read or write, and reports an absent or incomplete payload table as
`WingLexiconError.unavailable` / `WingLexiconError::Unavailable` (see "Declared
reads" under § 1.1).

## Pure centroid fold

`ContainerCentroid` carries `nodeID`, `modelID`, numeric `generation`,
coefficient `sum`, `spanCount`, `distinctSourceCount`, computed `mean` and
`publishable`. `ContainerCentroidFold.fromSources` / `from_sources` folds
source ID to stored span-vector lists. `parent` folds compatible child sums
and counts. GLK supplies the admitted cohort and owns persistence and reads;
the fold itself has no source-access authority.

`IncrementalCentroid(spaceID:dimension:)` / `IncrementalCentroid::new(space_id,
dimension)` is the running fold of one container in one space: `sum`, `count`,
`members: SourceSetDigest`, `sourceCount` / `source_count()`, `needsRebuild`,
`publishable`, `mean`, `revision`. `add(sourceID:spaceID:revision:vectors:valueRevision:)`
adds a source that is not a member and returns its `Contribution` (`revision`,
`count`, `valueRevision`; Rust `CentroidContribution`), or nil for no vectors;
`remove(sourceID:contribution:knownSum:knownCount:knownRevision:)` (Rust
`remove(source_id, &contribution, Option<(&[f32], usize, &str)>)`) removes it. The
caller persists contributions; the accumulator does not hold them.
`SourceSetDigest` (`init()` / `Default`, `insert(_:)`, `remove(_:)`, `count`,
`hex`, `revision(label:)`) is the order-independent member digest; it encodes as
`{"count": n, "sum": "<64 hex>"}`.

## Scoped LSA surface

The provider target exposes the following concrete values; these are narrower
than the generic scoped-provider extensions. Rust uses snake_case
fields and `ScopedLsaDocument` / `ScopedLsaRead` / `ScopedLsaIndex` names.

| Value | Fields |
|---|---|
| `ScopedLSADocument` | `id`, `revision: Int64`, `digest`, `text` |
| `ScopedBuildRequest` | `wingID`, `membershipRevision`, `maxDocuments`, `now`; Rust `now_millis: i64` |
| `ScopedBuildReport` | `requested`, `covered`, optional `oldGeneration`, optional `newGeneration`, `completed`, optional `reason` |
| `ScopedLSARead` | basis-digest `generation`, `modelID`, `dimensions`, `[VectorMatch]` |

```swift
public actor ScopedLSAIndex {
    public static let maxCells: Int   // 2,000,000; Rust `SCOPED_LSA_MAX_CELLS`
    @TaskLocal public static var maxCellsForTests: Int?   // nil; a test binds a smaller matrix budget for its own task tree (`$maxCellsForTests.withValue`); Rust `with_scoped_lsa_max_cells_on_this_thread`
    public init(storage: any Storage, vectorStore: VectorStore)
    public static func modelID(wingID: String) throws -> String
    public func buildWingLSA(
        _ request: ScopedBuildRequest, cohort: [ScopedLSADocument],
        stillCurrent: @escaping @Sendable () async throws -> Bool
    ) async throws -> ScopedBuildReport
    public func queryWingLSA(
        query: String, wingID: String, limit: Int,
        currentDocuments: [ScopedLSADocument], allowedIDs: Set<String>? = nil
    ) async throws -> ScopedLSARead?
    public func reclaimEstateLSA() async throws
}
```

```rust
impl ScopedLsaIndex {
    pub fn new(storage: Arc<dyn Storage>, vectors: Arc<VectorStore>) -> Self;
    pub fn model_id(wing_id: &str) -> Result<String, String>;
    pub fn build_wing_lsa<F>(
        &self, request: &ScopedBuildRequest, cohort: &[ScopedLsaDocument],
        still_current: F,
    ) -> Result<ScopedBuildReport, String>
    where F: FnMut() -> Result<bool, String>;
    pub fn query_wing_lsa(
        &self, query: &str, wing_id: &str, limit: usize,
        current_documents: &[ScopedLsaDocument], allowed_ids: Option<&HashSet<String>>,
    ) -> Result<Option<ScopedLsaRead>, String>;
    pub fn reclaim_estate_lsa(&self) -> Result<(), String>;
}
```

`membershipRevision` names the caller's captured cohort; the supplied
`stillCurrent` callback performs revalidation. GLK is the composed admission
owner. Swift `ScopedLSAError` declares `invalidWingID`, `changedCohort` and
`generationMismatch`; Rust returns an error string, wrapped by GLK. Incomplete
builds report a reason instead of inventing a new generation. Read admission and
basis/vector coherence follow the SPEC's contract.

`CorpusContentEngine.scopedLSAResources()` returns the existing storage,
VectorStore and CorpusContentSource tuple; Rust `scoped_lsa_resources()` returns
the corresponding `Arc` tuple. This is an intra-composition resource seam, not a
public sync acceptance bypass. Existing unscoped reindex signatures are retained.

## Representation and scope values

`RandomIndexingProvider` accepts `RIRepresentation`; the no-argument/default
configuration remains FP32/2048. Profile IDs are `random-indexing-v1`,
`random-indexing-int8-2048-v1` and `random-indexing-int8-512-v1`.

`ProviderScope` represents estate, wing(node ID) or room(node ID).
`ScopedModelID` combines a model with scope; parsing requires the expected scope
kind, and scoped suffixes must be UUIDs. It does not infer a wing versus room from
the serialized model ID alone.

`SignalSpace` carries `modelId`, `generation`, `representationId`, `dimensions`
and `preparationId`. `CorpusContentEngine.storedSignalSpace(modelID:)` /
`stored_signal_space` returns optional metadata for a fully covered stored RI
space. It performs no query encoding or model invocation.


## § 1: Package layout

**Swift:** `packages/kits/CorpusKit/`

Three library products (`Package.swift` `products:`), each over one target:
`CorpusKit`, `CorpusKitProviders` and `CorpusKitWholeRecordDense`. Two package
traits, both off by default: `StandalonePassages` (defines
`CORPUSKIT_STANDALONE_PASSAGES`: token-window passages and the
`init(standaloneOn:indexUnit:models:)` constructor) and `AppleEncoders`
(defines `APPLE_ENCODERS`: the Apple NL providers). GeniusLocusKit forwards
`AppleEncoders` only, so passages are never compiled into the GLK build. Test
targets: `CorpusKitTests` (core and providers) and
`CorpusKitWholeRecordDenseTests`.

- `Sources/CorpusKit/`: core surface (no model weights):
  - `CorpusContentID.swift`, `CorpusContentDigest.swift`,
    `CorpusContentRecord.swift`, `CorpusContentChange.swift`,
    `CorpusContentChangeBatch.swift`, `CorpusContentSource.swift`,
    `CorpusContentStore.swift`: the type each file is named for
  - `CorpusIndexUnitPolicy.swift`, `CorpusOperatingMode.swift`,
    `CorpusContentConfiguration.swift`, `CorpusSchemaProfile.swift`: the type
    each file is named for
  - `CorpusContentEngine.swift` (+ `CorpusContentEngine+*.swift`):
    `CorpusContentEngine` (actor); `CorpusContentHit.swift`, `CorpusEvidence.swift`,
    `ContentIndexJob.swift`, `TrainingPathDecision.swift`, `CorpusPathReason.swift`:
    the type each file is named for
  - `CorpusContentEngineMode.swift`: `CorpusContentEngineMode` (the value the
    engine's `engineMode` read returns)
  - `CorpusContentEngine+Queue*.swift`: the engine's ingest-queue extensions
  - `CorpusDocumentStore.swift`: `CorpusDocumentStore` (standalone canonical store)
  - `CorpusIndexStateStore.swift` (+ `CorpusIndexStateStore+*.swift`):
    `CorpusIndexStateStore`; `CorpusIndexState.swift`,
    `CorpusIndexState+Operational.swift`, `CorpusIndexStateOperational.swift`:
    `CorpusIndexState`, its operational-bitmap accessors and its bit constants
  - `CorpusProviderConfigurationStore.swift`, `CorpusProviderCoverageStore.swift`,
    `BasisBlobFrame.swift`, `CorpusReindexLatch.swift`
  - `CorpusIndexConfigurationStore.swift`: the passage policy store, compiled
    only with `CORPUSKIT_STANDALONE_PASSAGES`
  - `SubSpanScoring.swift`, the scoped-centroid files (`ContainerCentroid.swift`,
    `ContainerCentroidError.swift`, `ContainerCentroidFold.swift`,
    `SourceSetDigest.swift`, `IncrementalCentroid.swift`), the scoped-signal files
    (`ProviderScopeKind.swift`, `ProviderScope.swift`, `ScopedModelID.swift`,
    `ScopedModelIDError.swift`, `SignalSpace.swift`), `SSCFacts.swift`,
    `ArcticSpanReader.swift`
  - `Encoder/`: span-encoder and cross-encoder seams (`SpanEncoder`, `Spanner`,
    `PairScorer`, `RerankDirective`, `CrossEncoderProfile`, `EncoderModelSpec`,
    `ComputePlacement`)
  - `Chunk.swift`: `Chunk`; `ScoredChunk.swift`: `ScoredChunk`
  - `Chunker.swift`: `Chunker`; `ChunkerConfiguration.swift`: `ChunkerConfiguration`
  - `EstateHLCClock.swift`, `EstateHLCClock+Init.swift`: internal Storage-instance
    chunk/queue clocks and registry; not public API
  - `BM25Index.swift`: `BM25Index` (actor)
  - `BundleStore.swift`: `BundleStore` (actor)
  - `BasisStore.swift`: `BasisStore` (actor); `PersistedBasis.swift`: `PersistedBasis`
  - `CorpusProviderCountsStore.swift`: `CorpusProviderCountsStore` (actor);
    `PersistedCounts.swift`, `PersistedCountsReference.swift`,
    `CountsGrowthAnchor.swift`: the type each file is named for
  - `CorpusCountsUpgradeReport.swift`, `CorpusCountsUpgradeObservation.swift`,
    `CorpusCountsUpgradeClassification.swift`, `CorpusCountsUpgradeReason.swift`,
    `CorpusCountsUpgradeAction.swift`: the owner upgrade report and value types
    each file is named for (all `Sendable` and `Equatable`);
    `CorpusProviderCountsStore+RetiredLegacyCounts.swift`: the
    `CorpusProviderCountsStore` extension methods `inspectRetiredLegacyCounts` and
    `deleteRetiredLegacyCounts`; `RetiredCountsUpgrade.swift`,
    `RetiredCountsUpgrade+Frame.swift`: the internal predicate and frozen validator
    (`RetiredCountsUpgrade`)
  - `RemovedSourceStore.swift`: `RemovedSourceStore` (actor)
  - `CorpusErasureStore.swift`: `CorpusErasureStore`, the standalone erasure
    record (`corpus_erasures`, kit-ID `"CorpusKitErasures"` v1; SPEC § 13)
  - `CorpusInboundSyncStorage.swift`: `CorpusInboundSyncStorage`, the inbound
    sync seam (a `Storage` wrapping the standalone storage; SPEC § 13.4)
  - `CorpusInboundRowStore.swift`: row operations including grouped counts
  - `CorpusSchemaGate.swift`, `Corpus+Migrate.swift`, `BundleStore+MigrateChunkHLC.swift`: schema checks and explicit upgrade
  - `DrainClaimGate.swift`: background claim checks
  - `HybridRecall.swift` (+ `HybridRecall+Recall.swift`): `HybridRecall`;
    `HybridRecallConfiguration.swift`: `HybridRecallConfiguration`
  - `Tokenizer.swift`: `Tokenizer` protocol; `Tokenizer+Defaults.swift`: default
    `keywordTokens`
  - `TrainableEmbeddingBasis.swift`: `TrainableEmbeddingBasis` protocol
  - `CorpusKitSync.swift`: `CorpusKitSync`
  - `CorpusKitError.swift`: `CorpusKitError`
  - `CorpusVectorStoreLookup.swift`: `CorpusVectorStoreLookup` (internal), the
    one place each opener resolves its `VectorStore` through the shared-per-storage
    lookup (SPEC I-24)
  - `EmbeddingModel.swift`, `EncodeSpeed.swift`, `Corpus.swift` (+ `Corpus+*.swift`),
    `CorpusPhysicalRemovalRebuildSummary.swift`: the type each file is named for
  - `../CorpusKitWholeRecordDense/` (the `CorpusKitWholeRecordDense` product: a
    separate library a consumer opts into by depending on it; no trait gates it):
    `FloatLaneOutcome`, `FloatDiscriminationSignal`, `StoredSignalReadError`,
    the public float query extensions of `Corpus` and `CorpusContentEngine`
  - `Corpus+Ingest*.swift`: ingest pipeline extensions on `Corpus`
  - `Engine/`: inverted-index engine types (`BM25Parameters`, `BM25Weighting`,
    `BM25ResidentIndex`, `KeywordPostingsChange`, `ImpactPosting`, `SparseHit`,
    `FusedHit`, `Fusion`, `InvertedIndex`, `InvertedIndexStore`, `LaneTag`) and the
    free function `quantizeImpact`; `KeywordIndexResidency.swift` sits beside them in
    `Sources/CorpusKit/`
- `Sources/CorpusKitProviders/`: provider sources including optional builds:
  - `DeterministicTokenizer.swift`: `DeterministicTokenizer`
  - `FdcProvider.swift`: `FDCProvider`, `fdcDimension`, `fdcProjectionSeed`,
    `fdcNodeVector` (**Not present in code**: neither port has this file or
    these symbols)
  - `MiniLMTextProvider.swift`, `MPNetTextProvider.swift`,
    `EmbeddingGemmaProvider.swift` (`MiniLMTextProvider.swift` is present;
    `MPNetTextProvider.swift` and `EmbeddingGemmaProvider.swift` are
    **Not present in code**)
  - `RandomIndexingProvider.swift`: `RandomIndexingProvider`
  - `PpmiProvider.swift`: `PpmiProvider` (**Not present in code**: neither
    port has this file or type)
  - `LsaProvider.swift`: `LsaProvider`
  - `NmfProvider.swift`: `NmfProvider` (**Not present in code**: neither port
    has this file or type)
  - `BasisWriter.swift`: `BasisWriter`; `BasisReader.swift` (+
    `BasisReader+Collections.swift`): `BasisReader`; `basisFormatVersion.swift`:
    `basisFormatVersion`
  - `DefaultEnsemble.swift`: `CorpusEnsemble`
  - `ScopedLSAIndex.swift`, `WingLexiconStore.swift`, `RoomTopicStore.swift`,
    `RoomTopicMembershipRow.swift`, `RoomTopicStore+MembershipNeedsRebuild.swift`,
    `ModelDirectoryResolver.swift`, `EncoderModelSeed.swift`,
    `DistributionalPooling.swift`, `ReducedVocabulary.swift`,
    `selectReducedVocabulary.swift`, `defaultReducedVocabCap.swift`, `TermDocumentCounts.swift`,
    `CoreAIEngineGuard.swift`, `CoreAIEngineGuard+Purge.swift` (internal; the
    marker table and the purge clear are ModelRuntimeKitProviders':
    `CoreAIEngineMarkers`, `CoreAICompiledCache.purge`; a purge stays under the
    guard's `cacheRoot`)
  - `Encoder/`: the Core AI encoder stack (`SpanEncoderFactory`,
    `PairScorerFactory`, `CoreAISpanInference`, `CoreAIPairInference`,
    `WordPieceTokenizer`, `CorpusKitHosting`, the shape ladder;
    `CoreAICallBounds.swift` and `CoreAICallGate.swift`, internal: the call
    bounds and the per-model gate of § 10; `CoreAIEntrypointAsset.swift`,
    `EngineLoadPolicy+Placement.swift` and
    `ComputePlacement.Unit+ModelComputeUnit.swift`: the assets, placement and
    unit mapping of the load through ModelRuntimeKit's `CoreAIModelLoad.load`)
  - `NLEmbeddingProvider.swift`, `NLContextualEmbeddingProvider.swift`,
    `AppleNLProvider.swift`, `NeuralEmbedProvider.swift`
    (Swift-only, compiled only under the `AppleEncoders` trait, `#if APPLE_ENCODERS`
    at line 1 of each file: see the Apple embedding-provider contract)
- `Tests/CorpusKitTests/`, `Tests/CorpusKitWholeRecordDenseTests/`,
  `Tests/SharedVectors/`, `Tests/Conformance/`, `Package.swift`. Internal clock
  coverage: `CorpusChunkClockTests.swift`, `EstateHLCClockTests.swift`,
  `ChunkClockRefusalTests.swift` (the true-top refusal: seed at the top, queued
  writes replied blocked once, the refused-content reads and their healing),
  `QueueClockTests.swift` (queue clock) and
  `Tests/SharedVectors/chunk_clock_vectors.json` (chunk clock only). Erasure
  sync coverage: `CorpusErasureSyncTests.swift` (SPEC § 13.6).

**Rust:** `packages/kits/CorpusKit/rust/` (crate `corpus-kit`,
lib `corpus_kit`) + `packages/kits/CorpusKit/rust/providers/`
(crate `corpus-kit-providers`, lib `corpus_kit_providers`)

- core `src/` (a module split into one-item files is an index `<name>.rs` plus
  its `<name>/` folder): `chunk.rs`, `chunker.rs`, `bm25_index.rs`,
  `bundle_store.rs`, `hybrid_recall.rs`, `embedding_provider.rs`
  (**Not present in code**: the core crate has no such file),
  `tokenizer.rs`, `sync_manifest.rs`, `error.rs`, `lib.rs`; and one module per
  Swift area of the 1.1 engine: `content.rs`, `schema_profile.rs`,
  `content_engine.rs` (+ `content_engine/float_lane.rs`,
  `content_engine/drain_clock.rs`, `content_engine/with_drain_clock.rs`,
  `content_engine/engine_mode.rs`), `corpus_content_engine_mode.rs`
  (`CorpusContentEngineMode`, re-exported from `lib.rs`), `content_engine_queue.rs`,
  `document_store.rs`, `index_state_store.rs`, `index_state_operational.rs`,
  `index_configuration_store.rs` (passages only), `provider_configuration_store.rs`,
  `corpus_provider_counts_store.rs` (the owner upgrade methods `inspect_retired_legacy_counts`
  and `delete_retired_legacy_counts`, `corpus_provider_counts_store/retired_legacy_counts.rs:7-15`),
  `counts_upgrade.rs` and `counts_upgrade/` (the upgrade
  implementation, the frozen validator, and the report and observation types with their
  enums), `provider_coverage_store.rs`,
  `basis_store.rs`, `basis_blob_frame.rs`, `trainable_embedding_basis.rs`,
  `corpus.rs` (+ `corpus/float_lane.rs`, `corpus/with_drain_clock.rs`), `corpus_ingest_queue.rs`,
  `open_current_schemas.rs`, `corpus/migrate.rs`, `drain_claim_gate.rs`,
  `reindex_latch.rs`, `estate_clock.rs` (internal Storage-instance clock registry
  and chunk/queue clocks, not public API), `removed_source_store.rs`,
  `erasure_store/` (`CorpusErasureStore`), `inbound_sync_storage/`
  (`CorpusInboundSyncStorage`; both re-exported from `lib.rs`), `sub_span_scoring.rs`,
  `scoped_centroids.rs`, `scoped_signal_identity.rs`, `ssc_facts.rs`,
  `arctic_span_reader.rs`, `encoder/` (with the Rust-only `encoder_runtime.rs`),
  `engine/`
- core `tests/chunk_clock_tests.rs`, `tests/estate_clock_tests/`,
  `tests/queue_clock_tests.rs` (modules of the `main` test program) and the in-crate
  `estate_clock::{clock_vector_tests, stamp_tests, raise_tests}` unit tests (shared-vector,
  seed-selection, refusal and
  unseeded-error cases): internal chunk/queue clock coverage; the true-top refusal is also
  covered by `tests/chunker_tests.rs` (`chunk`) and the in-crate unit tests in
  `corpus_ingest_queue/tests/` (`refused_at_the_top.rs`, `refusal_healing.rs`) and
  `content_engine_queue/tests/` (queued writes replied blocked
  once and recorded, the refused-content reads); the shared chunk-clock vectors live
  at `Tests/SharedVectors/chunk_clock_vectors.json` in the kit root. Erasure sync
  coverage: `tests/corpus_erasure_tests/`, a module of the `main` test program
  (SPEC § 13.6).
- core features: `standalone-passages`, `canonical-test-seams`, `test-seams`.
  The float lane (`corpus/float_lane.rs`, `content_engine/float_lane.rs`) is
  always compiled; no feature gates it.
- providers `src/`: `deterministic_tokenizer.rs`, `text_providers.rs`
  (`MiniLMTextProvider`, `MPNetTextProvider`, `EmbeddingGemmaProvider`,
  `InferenceFn`; `MPNetTextProvider` and `EmbeddingGemmaProvider` are
  **Not present in code**, the module declares `MiniLMTextProvider` and
  `InferenceFn` only, in `text_providers/`), `lib.rs`; and `random_indexing.rs`, `lsa.rs`, `scoped_lsa.rs`,
  `default_ensemble.rs`, `basis_codec.rs`, `distributional_pooling.rs`,
  `reduced_vocab.rs`, `term_document_counts.rs`, `wing_lexicon_store.rs`,
  `room_topic_store.rs`, `model_directory_resolver.rs`, `encoder_model_seed.rs`,
  `span_encoder_factory.rs`, `pair_scorer_factory.rs`, `shape_ladder.rs`,
  `hosting.rs`, `runtime_accounting.rs`, `engine_refusal.rs`, the ONNX files
  (`onnx_span_inference.rs`, `onnx_pair_inference.rs`, `onnx_pair_form.rs` (`OnnxPairForm`), `onnx_tokenizer.rs`,
  `onnx_input_form.rs` (`OnnxInputForm { Ids, ThreePlane }`), `pad_chunk_planes.rs`,
  `onnx_graph_set.rs`, `onnx_call_bounds.rs` (`OnnxCallBounds`, the live
  `session.run` bound) and `onnx_call_gate.rs` (internal: the per-set gate of § 10); feature
  `onnx`) and `onnx_minilm_provider.rs` (`OnnxMiniLMProvider`, feature `onnx`)
- providers features: `onnx`, `test-seams`
- core depends on `substrate-types`, `substrate-lib`, `substrate-kernel`,
  `engram-lib`, `eidetic-lib`, `intellectus-lib`,
  `persistence-kit`, `convergence-kit`, `synapsekit`, `queuekit`, plus `uuid`,
  `serde` and `serde_json`; the inverted index persists through the estate
  storage and the import's postings shards through `persistence_kit::SqliteShard`
  (`rusqlite` is a dev-dependency only)

## § 1.1: Shared-content operating surface (implemented, both ports)

The types in this section are the common engine boundary for standalone
CorpusKit and GeniusLocusKit composition. Swift and Rust ship the same value
semantics and conformance traces.

### Canonical content values

Swift `CorpusContentID.swift`, `CorpusContentDigest.swift`,
`CorpusContentRecord.swift`, `CorpusContentChange.swift`,
`CorpusContentChangeBatch.swift`; Rust `content.rs` and `content/`.

```swift
public typealias CorpusContentID = String

/// Lowercase SHA-256 hex. Rust: `content_digest(&str)`, `content_digest_bytes(&[u8])`.
public enum CorpusContentDigest {
    public static func digest(_ text: String) -> String
    public static func digest(_ data: Data) -> String
    public static func digest(_ bytes: [UInt8]) -> String   // no Data copy
}

public struct CorpusContentRecord: Sendable, Equatable {
    public let id: CorpusContentID
    public let revision: Int64              // monotonic per id, starts at 1
    public let digest: String               // CorpusContentDigest.digest(text)
    public let text: String                 // verbatim; resolved by id at work time
    public let filedAt: Date                // the record's filed date from its source; every vector written for it is filed here (SPEC B-9)
    public let denseCompositionText: String?  // nil = embed the verbatim `text`, never the ssc_facts supplement
    public let sscFacts: String?            // BM25 supplement only
    public var effectiveDenseText: String { get }   // denseCompositionText ?? text
    public var lexicalIndexText: String { get }     // see "Keyword documents" below
    public init(id: CorpusContentID, revision: Int64, digest: String, text: String,
                filedAt: Date, denseCompositionText: String? = nil, sscFacts: String? = nil)
}

public enum CorpusContentChange: Sendable, Equatable {
    case upsert(id: CorpusContentID, revision: Int64, digest: String)
    case remove(id: CorpusContentID, revision: Int64)
    public var id: CorpusContentID { get }
    public var revision: Int64 { get }
}

public struct CorpusContentChangeBatch: Sendable, Equatable {
    public let changes: [CorpusContentChange]
    public let nextCursor: String?          // opaque; present iff changes is non-empty
    public init(changes: [CorpusContentChange], nextCursor: String?)
    public static let empty: CorpusContentChangeBatch
}
```

```rust
pub type CorpusContentId = String;
pub fn content_digest(text: &str) -> String;
pub fn content_digest_bytes(bytes: &[u8]) -> String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorpusContentRecord {
    pub id: CorpusContentId,
    pub revision: i64,
    pub digest: String,
    pub text: String,
    /// The record's filed date from its source, in epoch milliseconds (SPEC B-9).
    pub filed_at_millis: i64,
    pub dense_composition_text: Option<String>,
    pub ssc_facts: Option<String>,
}
impl CorpusContentRecord { pub fn effective_dense_text(&self) -> &str; }

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CorpusContentChange {
    Upsert { id: CorpusContentId, revision: i64, digest: String },
    Remove { id: CorpusContentId, revision: i64 },
}
impl CorpusContentChange { pub fn id(&self) -> &str; pub fn revision(&self) -> i64; }

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CorpusContentChangeBatch {
    pub changes: Vec<CorpusContentChange>,
    pub next_cursor: Option<String>,
}
impl CorpusContentChangeBatch { pub fn empty() -> Self; }
```

The change-feed cursor is an opaque `String` in both ports (Swift `String?`,
Rust `Option<String>` / `Option<&str>`); there is no separate cursor type.

### Content-source and standalone-store contracts

```swift
public protocol CorpusContentSource: Sendable {
    /// The CURRENT record for `id`, or nil when it no longer resolves. The source
    /// supplies the record's `filedAt`, its filed date (SPEC B-9).
    func record(for id: CorpusContentID) async throws -> CorpusContentRecord?
    /// Batch resolve; absent ids are omitted. Default: N serial `record(for:)`.
    func records(for ids: [CorpusContentID]) async throws
        -> [CorpusContentID: CorpusContentRecord]
    /// At most `limit` changes after `cursor` (nil = from the start), stable order.
    func changes(since cursor: String?, limit: Int) async throws
        -> CorpusContentChangeBatch
    /// Every live id, in an order the conformer keeps deterministic.
    func activeContentIDs() async throws -> [CorpusContentID]
    /// At most `limit` live ids in the same order. Default: prefix of the above.
    func activeContentIDs(limit: Int) async throws -> [CorpusContentID]
}

public protocol CorpusContentStore: CorpusContentSource {
    /// Insert or update; bumps the revision iff the text changed and journals
    /// an upsert. Re-putting identical text is a no-op.
    @discardableResult
    func put(_ text: String, id: CorpusContentID, now: Date) async throws
        -> CorpusContentRecord
    /// Remove and journal a remove change. Removing an absent id is a no-op.
    func remove(id: CorpusContentID, now: Date) async throws
}
```

```rust
pub trait CorpusContentSource: Send + Sync {
    /// The CURRENT record for `id`. The source supplies `filed_at_millis` (SPEC B-9).
    fn record(&self, id: &str) -> Result<Option<CorpusContentRecord>, CorpusKitError>;
    fn records_for(&self, ids: &[&str])
        -> Result<HashMap<String, CorpusContentRecord>, CorpusKitError>;   // default: serial
    fn changes(&self, cursor: Option<&str>, limit: usize)
        -> Result<CorpusContentChangeBatch, CorpusKitError>;
    fn active_content_ids(&self) -> Result<Vec<CorpusContentId>, CorpusKitError>;
    fn active_content_ids_limited(&self, limit: usize)
        -> Result<Vec<CorpusContentId>, CorpusKitError>;                  // default: truncate
}

pub trait CorpusContentStore: CorpusContentSource {
    fn put(&self, text: &str, id: &str, now_millis: i64)
        -> Result<CorpusContentRecord, CorpusKitError>;
    fn remove(&self, id: &str, now_millis: i64) -> Result<(), CorpusKitError>;
}
```

The standalone conformer is `CorpusDocumentStore` (Swift
`CorpusDocumentStore.swift`, Rust `document_store.rs`). It also stores the
optional dense-composition text: Swift `put(_:denseCompositionText:id:now:)`,
Rust `put_with_dense_text(text, dense_composition_text, id, now_millis)`
(`document_store/put_with_dense_text.rs:19`). A change to either text bumps the revision.

Standalone capture time (S-202): `CorpusDocumentStore` fills `filedAt` / `filed_at_millis`
from `corpus_documents.created_at`, which the first put writes and no later put changes.
Re-putting identical text returns the existing record. A changed-text re-put keeps the
original date and advances the revision and `updated_at`. A remove deletes the row, so a
later put of the same ID is a new document with its own date. No schema change.

`CorpusContentSource` is declared in CorpusKit core. LocusKit does not conform
directly and does not import CorpusKit; GeniusLocusKit owns the adapter that
projects active Drawers into these values.

### Index-unit policy and results

```swift
public enum CorpusIndexUnitPolicy: Sendable, Equatable {
    case wholeContent
#if CORPUSKIT_STANDALONE_PASSAGES
    case tokenWindows(windowTokens: Int, overlapTokens: Int)
#endif
}

public struct CorpusEvidence: Sendable, Equatable {
    public let passageID: String
    public let utf8Start: Int
    public let utf8Length: Int
}

public struct CorpusContentHit: Sendable, Equatable {
    public let id: CorpusContentID
    public let score: Float
    public let keywordScore: Float?
    public let vectorScore: Float?
    public let evidence: CorpusEvidence?
}
```

Rust exposes the equivalent `CorpusEvidence` (`passage_id`, `utf8_start: usize`,
`utf8_length: usize`) and `CorpusContentHit` (`id`, `score: f32`,
`keyword_score: Option<f32>`, `vector_score: Option<f32>`, `evidence`) in every
build (`content_engine/corpus_evidence.rs:6`, `content_engine/corpus_content_hit.rs:7`). Only `CorpusIndexUnitPolicy::TokenWindows
{ window_tokens: usize, overlap_tokens: usize }` is gated, by the
`standalone-passages` feature (`schema_profile.rs`).

`.wholeContent` is the standalone default and the only policy accepted by the
GeniusLocusKit adapter. `.tokenWindows` is compiled only with the Swift
`StandalonePassages` trait and is standalone-only. Its persisted rows carry
`content_id`, `revision`, `digest`, `policy_fingerprint`, and UTF-8 range
coordinates; they carry no text. The database also stores one
`corpus_index_configuration` authority row containing tokenizer identity,
window, overlap, and version. Every recall result is aggregated to its canonical
content ID.

### Schema profiles and component declarations (ADR 0299)

Both profile declarations are tables-free: each records only the profile version, and every table belongs to one
component declaration (CORPUSKIT_SPEC 13.9). A caller outside CorpusKit reaches the components only through the
two component calls below, never by naming a component.

| Surface | Swift | Rust | Notes |
|---|---|---|---|
| Standalone profile | `CorpusSchemaProfile.standaloneDeclaration()` | `standalone_declaration()` | No argument: the `passageIndexing:` parameter (Rust: the argument) is removed. Version 20, or 21 in the standalone-passages build. Breaking. |
| Attached profile | `CorpusSchemaProfile.attachedDeclaration` | the same declaration | Unchanged name, now tables-free; version 17. |
| Standalone components | `CorpusSchemaProfile.standaloneComponentDeclarations` | `standalone_component_declarations()` | New. The fixed components a standalone store opens before the profile. |
| Attached components | `CorpusSchemaProfile.attachedComponentDeclarations` | `attached_component_declarations()` | New. What GeniusLocusKit's provision, shared-content migration and replicator table list take. |
| Passages store | `CorpusPassagesStore` | `CorpusPassagesStore` | New, compiled only in the standalone-passages build (trait `StandalonePassages` / feature `standalone-passages`). Opens the optional `CorpusKitPassages` kit, version 1, outside the profile sum. |
| Provider train duty runner | `CorpusContentEngine.runProviderTrainDuty(now:)` | `run_provider_train_duty(now_millis)` | New. Runs the keyed `corpus-provider-train` duty (CORPUSKIT_SPEC I-21). |
| Provider train owed | `CorpusContentEngine.providerTrainOwed() async throws -> Bool` | `provider_train_owed(&self) -> CorpusKitResult<bool>` | New. True while a `corpus-provider-train` job, for any configuration fingerprint, is pending or claimed on the engine's queue. Claims nothing; reads the queue only, never the attestation. A failed queue read is the store's error, never `false`. The owning drain calls the runner whenever it is true (CORPUSKIT_SPEC I-21, ADR 0311). Not built yet: CorpusKit's Wave A re-anchor adds it. |
| Passages table | (none) | `schema_profile::passages_table` | Removed: the passages table belongs to its own component. |

### Operating modes and construction

Swift `CorpusOperatingMode.swift`, `CorpusContentConfiguration.swift`, `CorpusContentEngine.swift:55`,
`CorpusContentEngineMode.swift`; Rust `schema_profile.rs`, `content_engine.rs:224`,
`corpus_content_engine_mode.rs`, `content_engine/engine_mode.rs`.

```swift
public enum CorpusOperatingMode: Sendable, Equatable {
    case standalone
    case attached
}

public struct CorpusContentConfiguration: Sendable, Equatable {
    public let mode: CorpusOperatingMode
    public let indexUnit: CorpusIndexUnitPolicy
    /// Validating: attached + `.tokenWindows` throws `attachedModeViolation`;
    /// a non-positive window or an overlap outside [0, window) throws
    /// `invalidConfiguration`. Both rejections happen before any write.
    public init(mode: CorpusOperatingMode, indexUnit: CorpusIndexUnitPolicy) throws
    public var allowsContentMutation: Bool { get }   // mode == .standalone
}

/// The mode and index unit an engine was constructed with. No public init:
/// only the engine builds it.
public struct CorpusContentEngineMode: Sendable, Equatable {
    public let mode: CorpusOperatingMode
    public let indexUnit: CorpusIndexUnitPolicy
}

public actor CorpusContentEngine {
    public static let indexVersion: Int64            // 2
    public static let claimsConsumer: String         // "corpus"
    @TaskLocal public static var contentDrainClaimLimitForTests: Int?   // nil; a test binds a smaller content drain claim limit (default 2,048 jobs per pass) with `$contentDrainClaimLimitForTests.withValue`; the drain worker copies it at `mountIngestQueue`, so bind it around the mount (an estate open); Rust `with_content_drain_claim_limit_on_this_thread`

    /// Synchronous and non-throwing.
    public nonisolated var engineMode: CorpusContentEngineMode { get }

    /// Any mode. `models` must be non-empty (`invalidConfiguration`). `frozen`
    /// opens the existing attached schemas without migrating them and without
    /// a vector sidecar; it requires `.attached` (`invalidConfiguration`). It
    /// registers the attached profile, VectorStore and claims declarations on
    /// `storage` through `openExisting`. A mismatched ledger version or incomplete
    /// schema raises `storeUnavailable` naming `mootx01 upgrade`.
    public init(
        storage: any Storage,
        configuration: CorpusContentConfiguration,
        source: any CorpusContentSource,
        models: [EmbeddingModel] = [.default],
        frozen: Bool = false,
        claimGate: (any QueueClaimGate)? = nil
    ) async throws

    /// Standalone whole-content engine that owns its documents through a
    /// `CorpusDocumentStore` over the same storage.
    public init(standaloneOn storage: any Storage,
                models: [EmbeddingModel] = [.default]) async throws
#if CORPUSKIT_STANDALONE_PASSAGES
    public init(standaloneOn storage: any Storage, indexUnit: CorpusIndexUnitPolicy,
                models: [EmbeddingModel] = [.default]) async throws
#endif

    public func recall(_ query: String, limit: Int = 10, now: Date) async throws
        -> [CorpusContentHit]
}
```

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CorpusOperatingMode { Standalone, Attached }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CorpusContentConfiguration { /* private fields */ }
impl CorpusContentConfiguration {
    pub fn new(mode: CorpusOperatingMode, index_unit: CorpusIndexUnitPolicy)
        -> Result<Self, CorpusKitError>;                   // same validation as Swift
    pub fn mode(&self) -> CorpusOperatingMode;
    pub fn index_unit(&self) -> CorpusIndexUnitPolicy;
    pub fn allows_content_mutation(&self) -> bool;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CorpusContentEngineMode { /* private fields */ }
impl CorpusContentEngineMode {
    pub fn mode(&self) -> CorpusOperatingMode;
    pub fn index_unit(&self) -> CorpusIndexUnitPolicy;
}

pub const CONTENT_ENGINE_INDEX_VERSION: i64 = 2;
pub const CLAIMS_CONSUMER: &str = "corpus";

impl CorpusContentEngine {
    pub fn engine_mode(&self) -> CorpusContentEngineMode;   // infallible
    pub fn open(storage: Arc<dyn Storage>, configuration: CorpusContentConfiguration,
                source: Arc<dyn CorpusContentSource>, models: Vec<EmbeddingModelConfig>)
        -> CorpusKitResult<Self>;
    /// Opens existing compatible derived stores with no migration or policy
    /// write; the caller must not invoke mutating verbs. Registers the profile,
    /// VectorStore and claims declarations on `storage` through `open_existing`;
    /// a mismatched ledger version or an incomplete schema is `StoreUnavailable`.
    /// Closest twin of the Swift `frozen: true` construction (Rust does not
    /// require attached mode).
    pub fn open_readonly(storage: Arc<dyn Storage>, configuration: CorpusContentConfiguration,
                         source: Arc<dyn CorpusContentSource>, models: Vec<EmbeddingModelConfig>)
        -> CorpusKitResult<Self>;
    pub fn standalone_on(storage: Arc<dyn Storage>, models: Vec<EmbeddingModelConfig>)
        -> CorpusKitResult<Self>;
    #[cfg(feature = "standalone-passages")]
    pub fn standalone_on_with_policy(storage: Arc<dyn Storage>, index_unit: CorpusIndexUnitPolicy,
                                     models: Vec<EmbeddingModelConfig>) -> CorpusKitResult<Self>;
    pub fn recall(&self, query: &str, limit: usize) -> CorpusKitResult<Vec<CorpusContentHit>>;
}
```

`engineMode` / `engine_mode()` reports the mode and index unit the engine was
constructed with: an attached engine reports attached with whole-content (attached
accepts no other unit); a standalone engine reports standalone with its unit, which
is whole-content unless it was built with the passage policy (only under the
`StandalonePassages` trait / `standalone-passages` feature). It is the public way to
ask an engine its mode and index unit (for example GeniusLocusKit's register guard,
S-589); the engine's configuration itself stays private in both ports.

Both ports compose one keyword document: the content plus its `ssc_facts` supplement.
The vector lanes embed `effectiveDenseText` / `effective_dense_text()`, without it.

**The source feed: engine-side pull described, caller-driven push in code.**
This interface describes an engine-side pull of the source change feed:

```swift
public actor CorpusContentEngine {
    public func applySourceChanges(now: Date) async throws
}
```

Rust exposes the equivalent `apply_source_changes`.

**Not present in code** (both ports): neither port declares
`applySourceChanges(now:)` / `apply_source_changes`, and in the current code of
both ports the engine never calls `CorpusContentSource.changes(since:limit:)`
itself. The pull is an open gap between this contract and the code, not a
retired capability. What the code provides is the push surface below: a caller
(GLK, or a standalone host) reads the feed and hands each change to
`applyChange(_:cursor:now:)` / `apply_change` (direct) or to `enqueueChange` /
`enqueueChangeBatch` (queued, drained through `processJob` / `process_job`).
The engine records the applied cursor, readable through `appliedFeedCursor()`.
A full rebuild from the source is `reindex(now:laneScope:)`, which enumerates
`activeContentIDs()`.

#### Engine verbs (both ports unless marked)

Swift `async throws` with `now: Date` ↔ Rust sync `CorpusKitResult` with
`now_millis: i64`. Each line anchor names its file: a Swift `+Name.swift` is
`CorpusContentEngine+Name.swift`, and a Rust file with no folder is in `content_engine/`.

| Concern | Swift | Rust |
|---|---|---|
| engine mode and index unit | `engineMode: CorpusContentEngineMode` (nonisolated) `+EngineMode.swift:23` | `engine_mode() -> CorpusContentEngineMode` (`content_engine/engine_mode.rs:12`) |
| standalone ingest | `ingest(_:contentID:now:)` `+StandaloneIngest.swift:57` | `ingest(text, content_id, now_millis)` `engine_hooks.rs:8` |
| standalone ingest with dense text | `ingest(_:denseCompositionText:contentID:now:)` `+StandaloneIngest.swift:71` | `CorpusDocumentStore::put_with_dense_text` (`document_store/put_with_dense_text.rs:19`) then `index_content` |
| index one id (current record) | `indexContent(id:now:) -> Bool` `+IndexContent.swift:22` | `index_content(id, now_millis) -> bool` `index_content.rs:9` |
| structural index (stateless slots only) | `indexContentStructural(id:now:) -> Bool` `+IndexContent.swift:40` | `index_content_structural` `index_content.rs:31` |
| structural batch (attached whole-content only) | `indexContentStructuralBatch(ids:now:parallelism:) -> Int` `+IndexContent.swift:59` | `index_content_structural_batch(ids, now_millis) -> usize` `index_content.rs:51` |
| apply one change (stale gate) | `applyChange(_:cursor:now:)` `+ApplyChange.swift:19` | `apply_change(change, cursor, now_millis)` `apply_change.rs:9` |
| process one queue job | `processJob(_:now:)` `+ApplyChange.swift:55` | `process_job(job, now_millis)` `apply_change.rs:52` |
| dense float recompose (`CorpusKitWholeRecordDense` in Swift; always compiled in Rust) | `recomposeDenseVector(id:) -> Bool` (`packages/kits/CorpusKit/Sources/CorpusKitWholeRecordDense/CorpusContentEngine+FloatLaneRecompose.swift:45`) | `recompose_dense_vector(id) -> bool` (`content_engine/float_lane/recompose_dense.rs:29`) |
| queue job payload | `ContentIndexJob` `ContentIndexJob.swift:20` (`Kind`, `contentID`, `revision`, `digest?`, `cursor?`; `init(change:cursor:)`) | `ContentIndexJob` `content_index_job.rs:8`, `ContentIndexJobKind` `content_index_job_kind.rs:7`, `from_change` `content_index_job.rs:18` |
| applied feed cursor | `appliedFeedCursor() -> String?` `+FeedCursor.swift:25` | `applied_feed_cursor()` `feed_cursor.rs:21` |
| live indexed ids | `indexedContentIDs()` `+FeedCursor.swift:33`; `indexedSourceIDs()` `+GLKSurface.swift:38`; `indexedSourceIDs(among:)` `+GLKSurface.swift:46` | `indexed_content_ids` `feed_cursor.rs:31`; `indexed_source_ids` `engine_reads.rs:49`; `indexed_source_ids_among` `engine_reads.rs:57` |
| coverage attestations | `indexCoverageAttestations() -> [(contentID, revision, digest)]` `+GLKSurface.swift:55` | `index_coverage_attestations() -> Vec<(String, i64, String)>` `engine_reads.rs:99` |
| all index-state rows | `allIndexStates() -> [CorpusIndexState]` `+GLKSurface.swift:69` | `all_index_states()` `engine_reads.rs:123` |
| indexed count | `count() -> Int` `+GLKSurface.swift:76` | `count() -> usize` `engine_reads.rs:65` |
| keyword top-k | `bm25TopK(query:limit:)` `+BM25TopK.swift:18`; `bm25TopK(query:limit:within:)` `+BM25TopK.swift:29` | `bm25_top_k` `bm25_queries.rs:17`; `bm25_top_k_within` `bm25_queries.rs:25` |
| keyword top-k, source labels | `bm25TopKBySource(query:limit:)` `+GLKSurface.swift:21`; `(query:limit:within:)` `+GLKSurface.swift:30` | `bm25_top_k_by_source` `engine_reads.rs:33`; `bm25_top_k_by_source_within` `engine_reads.rs:39` |
| default-signal probe | `modelID` `+DeferredVectorIndex.swift:31`; `embed(_:) -> Engram` `+DeferredVectorIndex.swift:34` | `model_id()` `bm25_queries.rs:121`; `embed(text)` `engine_reads.rs:89` |
| shared vector store | `sharedVectorStore: VectorStore` `+GLKSurface.swift:83` | `shared_vector_store() -> Arc<VectorStore>` `engine_reads.rs:71` |
| scoped LSA resources | `scopedLSAResources()` `+EngineMode.swift:18` | `scoped_lsa_resources()` `engine_open.rs:7` |
| claims and providers | `registerClaims(now:)` `CorpusContentEngine+DesiredClaims.swift:23`; `reconcileConfiguredProviders(now:)` `+ReconcileProviders.swift:25` | `register_claims` `content_engine/desired_claims.rs:14`; `reconcile_configured_providers` `reconcile_configured_providers.rs:15` |
| full reindex | `reindex(now:laneScope:)` `+Reindex.swift:65` (`LaneScope { all, dense }` `+IndexScopes.swift:30`; the basis row is written with the shadow publish, § "Owned building shadows") | `reindex(now_millis)` `reindex_entry.rs:40` (no lane scope) |
| bounded reindex | `reindex(now:budget:laneScope:progress:) -> CorpusRetrainingReport` `+ReindexWithBudget.swift:26` | `reindex_with_budget` `reindex_entry.rs:97`; `reindex_with_budget_reporting` `reindex_entry.rs:128` |
| keyword-only reindex | `reindexKeywords()` `+ReindexKeywords.swift:42` | `reindex_keywords()` `reindex_entry.rs:59` |
| training | `trainTrainableSlots(now:force:budget:boundedIDs:) -> [String: String]` `CorpusContentEngine+TrainTrainableSlots.swift:43` (a non-forced call skips an established slot only when its counts restore does not miss; SPEC B-22; a direct call commits basis and counts together; it waits, in arrival order, while a reindex or young-basis settle pass runs, and never refuses for it) | `train_trainable_slots(now_millis, force) -> BTreeMap<String, String>` `content_engine/train_trainable_slots.rs:31` (waits while a reindex or settle pass runs, and never refuses for it) |
| retrain owed | `basisRetrainOwed() -> Bool` `CorpusContentEngine+BasisRetrainOwed.swift:32` (also true for a trained slot with no counts row; SPEC B-25) | `basis_retrain_owed()` `content_engine/basis_retrain_owed.rs:28` |
| coverage backfill | `backfillProviderCoverage(now:batchSize:parallelism:) -> Int` `CorpusContentEngine+BackfillCoverage.swift:34` | `backfill_provider_coverage(now_millis, batch_size) -> usize` `content_engine/backfill_coverage/backfill_provider_coverage.rs:16` |
| coverage and generations | `coveredCount(modelID:)` `+ProviderGenerations.swift:18`; `providerGenerations()` `+ProviderGenerations.swift:27` | `covered_count` `configuration_fingerprint.rs:8`; `provider_generations` `configuration_fingerprint.rs:17` |
| configuration fingerprint | `configurationFingerprint(mode:models:)` (static) `+ProviderGenerations.swift:50`; `configurationFingerprint()` `+ProviderGenerations.swift:62` | `configuration_fingerprint_for` `configuration_fingerprint.rs:34`; `configuration_fingerprint` `configuration_fingerprint.rs:90` |
| counts snapshot | `persistCountsSnapshot(now:)` `+MaintainedCounts.swift:111`; `maintainedVocabAnchor()` `+MaintainedCounts.swift:119`; `maintainedDocumentCount()` `+MaintainedCounts.swift:125` | `persist_counts_snapshot` `counts_persistence.rs:10`; `maintained_vocab_anchor` `counts_persistence.rs:49`; `maintained_document_count` `counts_persistence.rs:58` |
| remove derived state for one id | `removeContent(id:now:)` `+GLKSurface.swift:92` (no default; `now` stamps the tombstone's `updated_at`) | `remove_content(id, now_millis)` `engine_reads.rs:83` (`now_millis` stamps the tombstone's `updated_at`) |
| teardown | `destroyRecallIndex()` :4175 | `destroy_recall_index()` :1109 |
| encode speed | `setEncodeSpeed(_:)` :4163 (no effect: the drain is serial) | `set_encode_speed` :949 |
| sub-span rerank | `scoreSubSpans(query:candidateIDs:budget:) -> SubSpanScoringOutcome` :4258 | `score_sub_spans(query, candidate_ids, budget)` :4844 |
| blocked records owed | `ingestBlockedOwed() -> Int` `CorpusContentEngine+BlockedContent.swift:40` | `ingest_blocked_owed() -> usize` `content_engine/blocked_content.rs:45` |
| refused content (6.0.0) | `ingestRefusedContent() async throws -> [CorpusContentID: CorpusKitError]` (actor-isolated) at `CorpusContentEngine+BlockedContent.swift:53` | `ingest_refused_content() -> CorpusKitResult<BTreeMap<CorpusContentId, CorpusKitError>>` at `content_engine/blocked_content.rs:54` | a permanent refusal (`counterExhausted`) is replied `.blocked` once and held here; SPEC § 11 (S-187, S-188) |
| offline rebuild after physical removal | `@_spi(EstateMaintenance) rebuildAfterPhysicalRemoval(now:) -> CorpusPhysicalRemovalRebuildSummary` :3252 | **none** (Swift-only; accepted difference under R-71, not a gap) |

Rust `bm25_top_k_by_source` and `bm25_top_k_by_source_within` return `CorpusKitResult<Vec<(String, f32)>>`; a failed keyword load or tombstone read is `StoreUnavailable`, where Swift throws.

`rebuildAfterPhysicalRemoval` is Swift-only and SPI-gated
(`@_spi(EstateMaintenance)`): on a quiesced offline copy it deletes the vector rows of
each removed ID (indexed before, no longer active) under every slot, trainable and
stateless alike, clears that ID's coverage and passage rows, and soft-deletes its
index-state row. It then clears BM25, then basis state, then counts (bases before counts,
so a failure between the two deletes never leaves a basis without its counts; not a
transaction), and retrains and re-indexes
the surviving content through `reindex(now:)`. The Rust port has no twin. Under ruling
R-71 that is an accepted difference, not a gap: Rust has no physical-removal entry
point, and its expunge (`remove_content`) clears every slot, so Rust needs no rebuild
path.

#### Retrain owed (SPEC B-25)

Both ports, `CorpusContentEngine` only; the `Corpus` compatibility surface has no
retrain-owed read and no growth constants.

```swift
public actor CorpusContentEngine {
    /// B-25: whether a caller that asks should retrain. Per trainable slot:
    /// never trained; no basis row; no counts row under the current key (no
    /// growth threshold, S-158); or grown past max(25, 10%) of the trained
    /// count. A metadata read: it never loads the basis or counts payload, so
    /// it does not see a sentinel or stale counts frame (a train attempt does).
    public static let basisRetrainGrowthFloor: Int      // 25
    public static let basisRetrainGrowthFraction: Double // 0.10
    public func basisRetrainOwed() async throws -> Bool
}
```

```rust
impl CorpusContentEngine {
    /// B-25: whether a caller that asks should retrain, the same clauses in the
    /// same order as Swift (never trained; no basis row; no counts row under the
    /// current key, S-158; growth gate). A metadata read.
    pub const BASIS_RETRAIN_GROWTH_FLOOR: usize;    // 25
    pub const BASIS_RETRAIN_GROWTH_FRACTION: f64;   // 0.10
    pub fn basis_retrain_owed(&self) -> CorpusKitResult<bool>;
}
```

#### Recall tombstone filter (SPEC I-25)

Both ports, `CorpusContentEngine` only; the `Corpus` compatibility verbs are not named by I-25. A content ID whose index-state row carries the removed bit is absent from:

- `recall(_:limit:now:)` (Rust `recall(query, limit)`): dropped from each lane's per-content best before RRF fusion.
- `bm25TopK(query:limit:)` and `bm25TopK(query:limit:within:)`, and `bm25TopKBySource(query:limit:)` and `bm25TopKBySource(query:limit:within:)`. Rust: `bm25_top_k`, `bm25_top_k_within`, `bm25_top_k_by_source`, `bm25_top_k_by_source_within`.
- The float-lane reads `floatNearestPerSignal(query:limit:metric:)`, `floatFarthestPerSignal(query:limit:metric:)`, `floatNearestPerSignalWithDiscrimination(query:queryVectors:limit:metric:)`, their `within:` forms, and `queryStoredSignal`. They are `CorpusContentEngine` members in the `CorpusKitWholeRecordDense` product (Swift `packages/kits/CorpusKit/Sources/CorpusKitWholeRecordDense/CorpusContentEngine+FloatLane.swift` and `CorpusContentEngine+FloatLaneDiscrimination.swift`; Rust `content_engine/float_lane/per_signal_queries.rs` and `float_nearest.rs`), and each routes through the internal `floatPerSignal` (`CorpusContentEngine+floatPerSignal.swift`; Rust `float_per_signal`, `content_engine/float_lane/float_per_signal.rs:15`), where the filter sits.

The filter sits after a lane's hits are aggregated to canonical content IDs and before RRF fusion, ranking or the cut. Each lane pass reads its tombstones in one batched query through `removedContentIDs(among:)`.

Not filtered: `scoreSubSpans` / `score_sub_spans` and both `floatSimilarityPerSignal` forms (Rust `float_similarity_per_signal`, `float_similarity_per_signal_embedded`). They rank only the IDs the caller names and add no candidate, so a named tombstoned ID is answered for that ID. The state probes `allIndexStates()` and `indexCoverageAttestations()` read state, not ranked results.

Scoped float reads drop tombstoned IDs from the scope before reading rows. A signal whose every scope member is tombstoned reports what it reports for no rows (`.unavailableNoFloatRows`, and its Rust twin). A tombstone read error on the float lane reports that signal's `.storeError`; the lane never throws.

Limit honesty: each lane pass fetches k candidates (recall `max(limit * 4, 32)` per lane; keyword reads `limit * 4`; unscoped float reads `limit * 4` per signal). When fewer than `limit` live IDs remain after filtering and some lane returned a full k, the pass doubles k and runs again; recall reruns both lanes and filters again, and the query probe is embedded once. The pass stops when `limit` live IDs are held or no lane returned a full k. The loop is deterministic and terminates because the store is finite. The counts use saturating arithmetic: `limit * 4` saturates at the port's integer maximum (Swift `Int.max`, Rust `usize::MAX`), so a huge `limit` never overflows the computation. A doubling that would overflow is refused with `storeUnavailable` ("candidate window exceeds the representable bound"); a float-lane read reports it as that signal's `storeError`.

Retention and the release sweep:

- Removal keeps a representation family's vector rows while another consumer claims that family. The tombstone then carries bit 16, `shared_rows_retained`, set only together with the removed bit (`BITMAP_LAYOUT.md`).
- `reconcileConfiguredProviders(now:)` / `reconcile_configured_providers` runs the release sweep on every open, before its early return. It deletes the retained tombstones' vector rows by exact key in each family no longer claimed by another consumer, and clears bit 16 once no family remains shared. The removed bit stays. It also deletes the undecodable vector rows of the retained tombstones in every family (SPEC I-25 Retention).
- `destroyRecallIndex()` / `destroy_recall_index()` keeps retained tombstones (rows with both the removed bit and bit 16), so a retained tombstone still filters after destroy. Every other index-state row is deleted.

Open item (SPEC I-25): GeniusLocusKit reaches `sharedVectorStore` directly through the public accessor, at estate wiring (`wireSubstores`) and in its shared-content migration. Reads taken from that store, rather than from the engine, are outside I-25 and are not satisfied by it.

#### Index-state tombstone reads (both ports)

`CorpusIndexStateStore` (Swift `public actor`; Rust `CorpusIndexStateStore`). Added or changed in 3.18.0:

| Concern | Swift | Rust |
|---|---|---|
| removed IDs among candidates | `removedContentIDs(among: Set<CorpusContentID>) async throws -> Set<CorpusContentID>` | `removed_content_ids(&self, candidates: &HashSet<String>) -> Result<HashSet<String>, CorpusKitError>` |
| retained tombstones | `sharedRowsRetainedContentIDs() async throws -> [CorpusContentID]` (sorted ascending) | `shared_rows_retained_content_ids(&self) -> Result<Vec<String>, CorpusKitError>` (sorted) |
| clear bit 16 | `clearSharedRowsRetained(contentIDs: [CorpusContentID]) async throws` | `clear_shared_rows_retained(&self, ids: &[String]) -> Result<(), CorpusKitError>` |
| soft remove | `softRemove(contentID:now:sharedRowsRetained: Bool = false) async throws` | `soft_remove(id, now_millis, shared_rows_retained: bool)` |
| delete all except retained tombstones (added beside `clearAll`, which is unchanged) | `clearAllExceptRetainedTombstones() async throws` | `clear_all_except_retained_tombstones(&self) -> Result<(), CorpusKitError>` |
| bit-16 accessor | `CorpusIndexState.isSharedRowsRetained: Bool` | `CorpusIndexState::is_shared_rows_retained(&self) -> bool` |
| bitmap helper | `softRemovedBitmap(sharedRowsRetained: Bool = false)` (internal) | `soft_removed_bitmap(shared_rows_retained: bool) -> i64` |

- `removedContentIDs` with empty input returns an empty set and runs no query. A content ID with no state row is not removed. The query is chunked like `activeIndexedContentIDs(among:)`.
- `sharedRowsRetainedContentIDs` returns the IDs whose row carries the removed bit and bit 16. It reads through the partial index `idx_corpus_index_state_shared_rows_retained` (SPEC 3.19.0, I-25).
- `softRemove` writes nothing when no state row exists. With `sharedRowsRetained: true` it sets bit 16 together with the removed bit.
- `clearSharedRowsRetained` clears bit 16 only; the removed bit stays.
- Added: `clearAllExceptRetainedTombstones()` / `clear_all_except_retained_tombstones()` on the index-state store. It deletes every row except retained tombstones, and `destroyRecallIndex` calls it. `clearAll()` / `clear_all()` on the index-state store is unchanged and still deletes every row; it stays because GeniusLocusKit's shared-content migration and in-zone tests call it. `InvertedIndexStore::clear_all` and `CorpusProviderCoverageStore.clearAll()` are unchanged.

The dense float recompose takes no instant: `recomposeDenseVector(id:)` and
`recompose_dense_vector(id)`. The recomposed row is filed at the record's `filedAt`
(SPEC B-9, S-202), and no other write the call makes is dated.

Queue verbs (Swift `CorpusContentEngine+Queue*.swift`, `public extension`s;
Rust `content_engine_queue.rs`, with the Rust files below in `content_engine_queue/`):

| Swift | Rust |
|---|---|
| `mountIngestQueue()` `CorpusContentEngine+QueueMount.swift:34` | `mount_ingest_queue(self: &Arc<Self>)` `content_engine_queue/mount_ingest_queue.rs:10` |
| `dropIngestQueue()` `CorpusContentEngine+QueueMount.swift:90` | `drop_ingest_queue(&self)` `drop_ingest_queue.rs:9` |
| `setOnEncoded(_:)` (`packages/kits/CorpusKit/Sources/CorpusKit/CorpusContentEngine+QueueMount.swift:115`); `onEncoded: (@Sendable ([String], String, Date) async -> Void)?` (`packages/kits/CorpusKit/Sources/CorpusKit/CorpusContentEngine.swift:159`) | `set_on_encoded<F: Fn(&[String], &str, i64) + Send + Sync + 'static>` (`packages/kits/CorpusKit/rust/src/content_engine/engine_hooks.rs:43`); `pub type ContentOnEncoded = Box<dyn Fn(&[String], &str, i64) + Send + Sync>` (`packages/kits/CorpusKit/rust/src/content_engine/engine_hook_types/content_on_encoded.rs:8`) |
| `setDrainClock(_ clock: @escaping @Sendable () -> Date)` (in `packages/kits/CorpusKit/Sources/CorpusKit/CorpusContentEngine+DrainClock.swift`); default `{ Date() }` | `with_drain_clock(self, clock: DrainClock) -> Self` (in `packages/kits/CorpusKit/rust/src/content_engine/with_drain_clock.rs`); `pub type DrainClock = Arc<dyn Fn() -> SystemTime + Send + Sync>` (`corpus_kit::content_engine`, in `packages/kits/CorpusKit/rust/src/content_engine/drain_clock.rs`, re-exported from `content_engine.rs`, not re-exported at the crate root); default `SystemTime::now`, set at construction |
| `enqueueChange(_:cursor:writeInstant:)` `CorpusContentEngine+QueueEnqueue.swift:18` | `enqueue_change(self: &Arc<Self>, job: &ContentIndexJob, write_instant_millis: i64)` `enqueue_change.rs:13` |
| `enqueueChangeBatch(_ items: [(change, cursor, writeInstant)])` `CorpusContentEngine+QueueEnqueue.swift:27` | `enqueue_change_batch(self: &Arc<Self>, items: &[(ContentIndexJob, i64)])` `enqueue_change_batch.rs:10` |
| `awaitIngestDrain(timeout:)` `CorpusContentEngine+QueueDrainBarrier.swift:25` (`nonisolated`; throws `drainTimeout`) | `await_ingest_drain_within(window)` `await_ingest_drain_within.rs:17` (throws `DrainTimeout`); `await_ingest_drain(&self)` `await_ingest_drain.rs:9` is the 30-second form |
| `ingestQueueDepth() -> (pending, inFlight)` `CorpusContentEngine+QueueEnqueue.swift:54` | `ingest_queue_depth() -> (usize, usize)` `ingest_queue_depth.rs:9` |
| `liveEncodeContentIDs() -> Set<String>` `CorpusContentEngine+QueueEnqueue.swift:69` | `live_encode_content_ids(self: &Arc<Self>)` `live_encode_content_ids.rs:15` |
| `drainContentQueueOnce() -> Int` `CorpusContentEngine+QueueDrainPass.swift:52` | `drain_content_queue_once() -> CorpusKitResult<usize>` `drain_content_queue_once.rs:4` |

`drainContentQueueOnce()` / `drain_content_queue_once()` runs one explicit drain
pass and returns the jobs it finished: the claimed count less the jobs a busy
store left pending. A busy claim or a busy batch returns 0 and never throws (the
busy-failure watermark is still recorded, SPEC B-31). Jobs in that batch that
were already replied before the busy failure are not counted in the 0; their
replies stay durable. Every other error throws
(CORPUSKIT_SPEC B-32).

The background content, Corpus encode and import workers check `QueueClaimGate`
before each pass. The content drain worker also checks it before each young-basis
settle that a claimed batch reaches. Supply `claimGate` at Swift construction or call Rust
`with_claim_gate(self, gate: Arc<dyn QueueClaimGate>) -> Self` on the engine or
`Corpus` before mounting. A refusal before a pass releases a held lease and postpones
the next claim. A refusal before a settle skips only that settle: the batch is still
indexed, committed and replied, and the settle is owed. The worker runs the owed
settle on its next idle pass, before the resident-index publish (CORPUSKIT_SPEC B-32).
It asks the gate again first, and keeps the settle owed while the gate says no, the
store is busy, or another reindex pass holds the pass gate.
Without a gate the workers proceed. The await barriers never claim work. Explicit
drains are never gated: their settle runs whatever the gate says. There is no
drain-until-empty call (CORPUSKIT_SPEC B-32, ADR 0225).

The enqueue instant is the write's instant: `writeInstant` in Swift, and in Rust the
`i64` of each `(ContentIndexJob, i64)` item, named `write_instant_millis` on
`enqueue_change`. It feeds only the queue's submission stamp. The job payload carries no
date, and the drain files each vector at its record's `filedAt` (SPEC B-9, S-202). The
legacy `Corpus` ingest queue is unchanged.

The `onEncoded` callback's second argument is the queue session id that tagged
the drained batch's claim. The third is the drain unit's encode-end instant
(SPEC § 11, S-521): a `Date` in Swift, epoch milliseconds (`i64`) in Rust, where
an instant before the epoch gives negative milliseconds. The drain reads it from
the drain clock once, after the unit's batch commits (`commitQueueBatch`, Rust
`commit_queue_batch`) and before the young-basis settle, the terminal replies
and the resident-index publish, and only when the callback fires. GeniusLocusKit
stamps `encode_completed_at` from it. The batch instant still stamps every other
drain write.

The drain clock (`setDrainClock`, Rust `with_drain_clock`) is the drain's
injectable clock, in the NeuronKit governor's form. Its default is the real
clock; it is the sanctioned outermost real-clock seam for the encode-end instant
and is read for nothing else (R-139, R-149, S-521). `setOnEncoded` takes no
clock.

The encode drain barrier (SPEC B-31): `awaitIngestDrain(timeout:)` (`timeout`
defaults to 30 seconds) and `await_ingest_drain_within(window)` restart their
no-progress window when the queue's outstanding count reaches a new low and when
the engine's drain progress advances (a job completes its per-job work, or a
batch phase completes). Every busy-failed pass records the current counter as
its busy-failure watermark, including when preparation succeeded but the late
postings flush or checkpoint/counts commit failed busy. At a wait attempt's
timeout, a fresh full window starts only if the counter differs from that
attempt's starting mark AND is beyond the most recent busy-failure watermark.
Only ticks after that failure count; a later busy-failed pass invalidates all
preceding ticks. Non-busy failures are unchanged. One job's work or one batch
phase that by itself runs longer than the window can still time out if a
complete wait attempt observes neither a new queue-depth low nor qualifying
counter movement. A busy-store deferral or a same-content
hold is not progress. A window with no progress throws
`CorpusKitError.drainTimeout(pending:inFlight:)` in Swift and
`CorpusKitError::DrainTimeout { pending, in_flight }` in Rust. Any other queue
error ends the wait and follows the lower-kit error rule in SPEC § 6 (R-220). The progress counter is per process. `await_ingest_drain()`
is the Rust 30-second form.

Keyword documents and the keyword-only reindex (SPEC B-27):

```swift
extension CorpusContentRecord {
    /// Verbatim `text` plus `SSCFacts.lexicalSupplement(sscFacts)`: the text
    /// every BM25 writer tokenises (per-record, drain, bulk, keyword reindex).
    public var lexicalIndexText: String { get }
}

extension CorpusContentEngine {
    public struct KeywordReindexReport: Sendable, Equatable {
        public let reindexed: Int   // records whose BM25 document was rebuilt
        public let missing: Int     // checkpointed ids the source no longer answers
        public init(reindexed: Int, missing: Int)
    }
    /// Rebuild every indexed record's BM25 document and nothing else.
    /// Whole-content unit only (else `invalidConfiguration`); idempotent.
    public func reindexKeywords() async throws -> KeywordReindexReport
}
```

Rust: `corpus_kit::lexical_index_text(&CorpusContentRecord) -> String`,
`corpus_kit::KeywordReindexReport { reindexed: usize, missing: usize }`
(`Debug, Clone, Copy, PartialEq, Eq, Default`) and
`CorpusContentEngine::reindex_keywords(&self) -> CorpusKitResult<KeywordReindexReport>`
(neither port's inverted index takes a write timestamp).

Writable construction checks the selected declarations before applying any of
them. A recorded version below current or a checked former ID with no current
row raises `storeUnavailable` / `StoreUnavailable` naming `mootx01 upgrade`.
Only a zero ledger version calls `migrate`. Current schemas register through
`openExisting` / `open_existing` without DDL or a ledger write. Ledger renames
belong to explicit migration, not construction.

A clean reopen writes nothing. The bundle root pass upserts only missing or
changed Merkle roots. Erasure reconciliation and the retained-tombstone sweep
probe affected IDs and delete only outstanding derived rows.

Construction then resolves the VectorStore through SynapseKit's shared-per-storage
lookup, in both ports: Swift `VectorStore.shared(for:sidecarURL:)`, Rust
`VectorStore::shared_for(storage, sidecar)`. The key is the storage instance, so
every `Corpus` and `CorpusContentEngine` opened over one storage instance holds the
same store (SPEC I-24). Each opener passes the default sidecar (Swift
`VectorStore.defaultSidecarURL(for:)`, Rust `VectorStore::default_sidecar_path`),
the Rust read-only open included; the one exception is the Swift frozen engine,
which passes nil. A sidecar conflict (the storage already holds a
store opened with a different sidecar) is refused at open with
`CorpusKitError.invalidConfiguration` (Rust `CorpusKitError::InvalidConfiguration`)
before the opener is returned, and SynapseKit's message is carried through. In
Swift, a storage that is not a class instance is refused with the same case.

Standalone convenience methods delegate content mutation to the configured
`CorpusContentStore` and then apply the resulting source change. Attached mode
has no content mutation surface. GLK capture, mutation, withdrawal, and expunge
remain LocusKit/GLK operations.

### Queued indexing: busy stores and blocked records

The engine's encode drain indexes `ContentIndexJob` references from the shared
`queue.sqlite` ("encode" stream). Two outcomes are distinct:

- **A busy store is not a job failure.** When SQLite reports the file held by
  another connection (BUSY, or LOCKED from a checkpointer), the job is returned
  to the pending frontier through QueueKit `releaseJobs` (Rust `release_jobs`),
  spends none of its attempt budget, and the drain worker backs off before
  claiming again: 50 ms, doubling to a 2 s ceiling, reset by the first pass that
  meets no busy store (`contentDrainBusyBackoffInitial` / `contentDrainBusyBackoffMax`;
  Rust `CONTENT_DRAIN_BUSY_BACKOFF_INITIAL` / `CONTENT_DRAIN_BUSY_BACKOFF_MAX`).
  A later job for the same content in the same batch waits behind a deferred
  one. Rust detects the condition with `CorpusKitError::is_store_busy()`; Swift
  with the internal `CorpusContentEngine.isStoreBusy(_:)`.
- **Any other failure** retries in place up to `contentIngestMaxAttempts`
  (Rust `CONTENT_INGEST_MAX_ATTEMPTS`), 3, then the job is replied `.blocked`
  (Rust `Blocked`). That reply is terminal: the job leaves both queue frontiers,
  so `ingestQueueDepth()` reads zero while the record has no index state.
- **A permanent refusal is not retried.** A job whose ingest throws
  `CorpusKitError.counterExhausted` (Rust `CounterExhausted`, SPEC I-26) is
  replied `.blocked` on its first failure, with no retry. The blocked entry
  carries the structured error, and the record is held in memory as refused
  content for `ingestRefusedContent()`. QueueKit is not changed.

```swift
/// Content records the drain gave up on (replied `.blocked`) that still lack
/// the index work the job owed. Reads the durable index state, so a record
/// leaves the count once an upsert is indexed at the source's current
/// (revision, digest) or the content no longer exists; a blocked remove is
/// owed until the row reads removed. Held in memory for the engine's life: a
/// restart starts at 0, and GLK's reindex sweep (`reindexMissing` / `sweep_reindex_missing`)
/// queues every record with no index state and no pending or claimed job. Rust: `ingest_blocked_owed(&self) -> CorpusKitResult<usize>`.
public func ingestBlockedOwed() async throws -> Int

/// Content records whose ingest the drain replied `.blocked` on a permanent
/// refusal (`counterExhausted`, SPEC I-26), keyed by canonical content ID, with the
/// structured error. Held in memory for the engine's life, like the blocked count;
/// an entry leaves when its blocked entry heals. Actor-isolated: callers await it.
/// Throws the store error when the index state cannot be read, as `ingestBlockedOwed()` does.
/// Rust: `ingest_refused_content(&self) -> CorpusKitResult<BTreeMap<CorpusContentId, CorpusKitError>>`.
public func ingestRefusedContent() async throws -> [CorpusContentID: CorpusKitError]
```

GeniusLocusKit reports this count as the `corpus_encode_blocked` drain lane.
The Rust failure-injection seam `ContentIngestFailureHook` returns
`Result<(), CorpusKitError>` (it was `Result<(), ()>`), so a test can inject a
busy store or any other error.

Rust only, with the `test-seams` feature: `CorpusContentEngine` and `Corpus`
each have
`pub fn weak_ingest_queue(&self) -> Option<std::sync::Weak<dyn std::any::Any + Send + Sync>>`.
It returns a weak handle to the mounted ingest
queue, or `None` when no queue is mounted (or its lock is poisoned). It holds no
strong reference, so an integration test can observe when the queue is released.
The reindex pass gate has test seams too. Rust, with the `test-seams` feature only
(`canonical-test-seams` does not enable them): `reindex_pass_waiters()` (reindex, train and first-ingest
calls waiting at the one-pass gate) and `reindex_pass_tries()` (young-basis settle attempts
to take it, counted just before the attempt); Swift `_reindexPassWaiterCount` (internal,
`@testable`). The young-basis settle has one more: Rust `set_before_settle_gate(hook)` (`test-seams`
feature; `before_settle_gate.rs`) sets a hook that runs in a settle that decided to retrain, just before
its attempt at the gate (`None` clears it); Swift `_setBeforeSettleGate(_:)` (internal, `@testable`)
sets an async hook the settle awaits at the same point (`nil` clears it).

Rust only, with the `test-seams` feature:
`InvertedIndexStore::seam_set_aside_build_hold(&self, hold: Option<Arc<dyn Fn() + Send + Sync>>)`
sets a hold that runs once per aside build, after the aside log opens and before the
build's first `may_continue` ask (`None` clears it).
`CorpusContentEngine::set_drain_lease_observer(&self, observer: Option<Arc<dyn Fn(ContentDrainLeaseObservation) + Send + Sync>>)`
sets an observer that receives `content_engine_queue::ContentDrainLeaseObservation`
(`standby_polls`, `holding_entries`, `reclaim_runs`, `reclaimed_jobs`, each `u64`) at
each holding entry and standby poll; setting it resets the observation (`None` clears
it). Swift twins: `InvertedIndexStore.setAsideBuildHold(_:)` and
`CorpusContentEngine.setDrainLeaseObserver(_:)`, both DEBUG and internal.

Rust only, with the `test-seams` or `canonical-test-seams` feature: the crate root
has `pub fn with_content_drain_claim_limit_on_this_thread<R>(limit: usize, body: impl FnOnce() -> R) -> R`.
It runs `body` with the content drain claim limit
(`content_engine_queue::CONTENT_DRAIN_CLAIM_LIMIT`, 2,048) set to `limit` on the
calling thread, restoring the previous value on exit and on panic. A
`CorpusContentEngine` whose ingest queue is mounted inside the scope carries the
value onto its drain worker thread for the worker's life. Swift twin:
`CorpusContentEngine.contentDrainClaimLimitForTests`.

### Storage profiles

- **Standalone:** canonical `corpus_documents`; optional
  `corpus_index_configuration` plus range-only `corpus_passages` when the
  standalone passage build option is selected; derived BM25, vector,
  provider-basis/counts, and `corpus_index_state` tables.
- **GLK attached:** canonical `drawers` supplied by LocusKit; derived BM25,
  vector, provider-basis/counts, and `corpus_index_state` tables only. No
  `corpus_documents`, `corpus_passages`, `chunks`, or `corpus_metadata` table is
  part of the GLK composite schema.
- `corpus_index_state` is keyed by canonical content ID and records only source
  revision/digest, applied cursor, and index version. It contains no verbatim
  content.
- The `corpus_index_state` table carries one partial index,
  `idx_corpus_index_state_shared_rows_retained` on `corpus_index_state(content_id)`
  `WHERE (operational_bitmap & 65537) = 65537`, which the retained-tombstone read
  (`sharedRowsRetainedContentIDs`) reads through. `CorpusKitIndexState` v5 adds
  the index in the 4 → 5 migration, after `operational_bitmap` exists. The
  `CorpusKitIndexState` component declaration carries that step; it is in both
  `CorpusSchemaProfile.standaloneComponentDeclarations` and
  `attachedComponentDeclarations` (Rust `standalone_component_declarations()` and
  `attached_component_declarations()`). The profiles themselves,
  `standaloneDeclaration()` (no argument) and `attachedDeclaration`, list no
  tables. Reopening a current store does not recreate the index. On PostgreSQL the
  mask is a bound parameter (`$1`, `$2`), so the planner can match the partial index
  only when it plans with the bound values. This has not been measured on PostgreSQL.
  Results do not depend on whether the index is used.

### Declared reads: who opens each table on a storage instance (S-197, S-205, S-220)

A storage instance reads and writes only the tables declared on that instance.
A table is declared on an instance by `open` / `migrate` / `openExisting` (Swift)
or `open` / `migrate` / `open_existing` (Rust) on that instance; a declaration made
on another instance over the same file does not count. Both ports follow the same
opening contract:

- **A store's plain constructor registers nothing; the composing open declares it.**
  The plain constructors of the CorpusKit stores (BundleStore, RemovedSourceStore,
  BasisStore, CorpusProviderCountsStore, CorpusIndexStateStore,
  CorpusProviderCoverageStore, CorpusProviderConfigurationStore,
  CorpusDocumentStore, CorpusIndexConfigurationStore; Swift `init(storage:...)`,
  Rust `new`) open no schema. They rely on the composing open: `Corpus`, the
  engine (`init(storage:configuration:source:models:frozen:claimGate:)` / `open`) and
  `init(standaloneOn:)` / `standalone_on` register the selected tables on the
  supplied instance. A caller using a plain constructor over a new
  instance first declares that store's schema on it.
- **Opening factories register their declarations.**
  `CorpusSyncEngineStateStore.openForStorage(storage:)` / `open_for_storage` checks
  the sync state schema. Rust `BundleStore::open` checks the bundle, erasure and
  sync state declarations, then recomputes the per-corpus Merkle roots.
  `InvertedIndexStore::open_for_storage` migrates the `iix_*` tables on the
  instance it is given (the Rust `Corpus` opens its keyword index through it).
  `InvertedIndexStore::open_readonly_for_storage`, used by the read-only engine,
  runs no DDL and registers nothing; it relies on the engine's `open_existing`
  registration of the profile. Swift
  `InvertedIndexStore.openForStorage(storage:)` (`Engine/InvertedIndexStore.swift:58`)
  creates the `iix_*` tables on an instance that has none, opens current ones,
  refuses an older schema with "run `mootx01 upgrade`", and returns the store that
  instance shares. Swift `InvertedIndexStore.open()` loads or checks the persisted
  postings and declares nothing, and the Swift `Corpus` opens
  `InvertedIndexStore.schemaDeclaration` itself with its other declarations
  (`Corpus.swift:260`).
- **The frozen / read-only engine registers through `openExisting`.** Swift
  `frozen: true` and Rust `open_readonly` register the profile declaration,
  `VectorStore`'s declaration and `VectorRepresentationClaims`' declaration on the
  caller's instance through `openExisting` / `open_existing`, with no DDL and no
  ledger write. A ledger version that does not match or an incomplete schema is
  refused with `CorpusKitError.storeUnavailable` / `CorpusKitError::StoreUnavailable`.
  The providers that share that instance
  (scoped LSA, room topics, wing-lexicon counts) read through those declarations.
- **WingLexiconStore opens its own payload declaration.** The
  `corpus_wing_lexicon_payload` table belongs to `CorpusKitProviders`, and
  GeniusLocusKit still creates it. Each `WingLexiconStore` calls
  `openExisting(schema: payloadSchemaDeclaration)` /
  `open_existing(&payload_schema_declaration())` on its own instance before its
  first payload read or write. A successful registration is remembered for the
  store instance and later payload reads and writes skip the open; concurrent first
  callers may each run it, and the open is idempotent. An absent or incomplete
  payload table surfaces as `WingLexiconError.unavailable` /
  `WingLexiconError::Unavailable`, not as a raw storage error. `init(storage:)` /
  `new` stay non-throwing.
- **The import queue opens QueueKit's schema on both of its connections.** The
  legacy `Corpus` ingest queue holds two connections to the estate's
  `queue.sqlite` sibling (the encode drain and the import drain), and opens
  QueueKit's schema on each before use.
- **The accounting declaration is the caller's to register (6.1.0).** The
  `CorpusKitIngestWork` v1 tables ("Accounting bootstrap: foundation and pending entries") are not part
  of the attached profile. The caller registers them on the same storage handle,
  through the existing-schema path, before the internal readers run. That
  registration is a caller precondition. The readers never register, create or
  migrate them, and they run no table-existence probe.
- **Another kit's table is the caller's to declare.** The reindex latch's
  `manifest` (LocusKit) and the caller's queue (QueueKit) are covered by the
  latch precondition under the internal estate clock contract (§ 3).

## § 2: Public types

### `Chunk`

A standalone 1.0 compatibility type for an optional passage index unit. It is
never a GLK content object or public GLK result identity. The id is a
deterministic RFC 4122 v5 UUID over `(sourceID, startOffset, text)`.

**Swift:**

```swift
public struct Chunk: Sendable, Equatable, Codable {
    public let id: UUID
    public let sourceID: String
    public let startOffset: Int
    public let length: Int
    public let text: String
    public let hlc: HLC                       // SubstrateLib
    public let metadata: [String: String]

    /// Content-addressed initializer: id derived from
    /// (sourceID, startOffset, text). The normal ingestion path.
    public init(sourceID: String, startOffset: Int, length: Int,
                text: String, hlc: HLC, metadata: [String: String] = [:])

    /// Explicit-id initializer: used when reconstructing a stored row.
    public init(id: UUID, sourceID: String, startOffset: Int, length: Int,
                text: String, hlc: HLC, metadata: [String: String] = [:])

    /// Derive the content-addressed v5 UUID directly (SPEC C-1). Under a held erasure frontier
    /// the name gains a fourth field (SPEC § 13.7); `erasureFrontier` nil is the three-field
    /// name.
    public static func deriveID(sourceID: String, startOffset: Int,
                                text: String, erasureFrontier: HLC? = nil) -> UUID
}
```

**Rust:**

```rust
pub struct Chunk {
    pub id: Uuid,
    pub source_id: String,
    pub start_offset: usize,
    pub length: usize,
    pub text: String,
    pub hlc: HLC,
    pub metadata: BTreeMap<String, String>,   // stable encoded bytes
}
impl Chunk {
    pub fn new(id: Uuid, source_id: impl Into<String>, start_offset: usize,
               length: usize, text: impl Into<String>, hlc: HLC,
               metadata: BTreeMap<String, String>) -> Self;
    pub fn content_addressed(source_id: impl Into<String>, start_offset: usize,
               length: usize, text: impl Into<String>, hlc: HLC,
               metadata: BTreeMap<String, String>) -> Self;
    pub fn derive_id(source_id: &str, start_offset: usize, text: &str) -> Uuid;
    /// Under a held erasure frontier (SPEC § 13.7). The Rust content-addressed constructor and
    /// chunker take no frontier argument (parity gap, SPEC § 13.10).
    pub fn derive_id_with_erasure_frontier(source_id: &str, start_offset: usize, text: &str,
                                           erasure_frontier: Option<HLC>) -> Uuid;
}
```

R-315: Swift's direct content-addressed initializer, `deriveID` and `Chunker.chunk` qualify
ids when given a frontier; without one they derive the legacy three-field id. Rust's direct
`content_addressed`, `derive_id`, `chunk` and `chunk_with_default_hlc` take no frontier and
produce the three-field id without refusing unqualified use; `derive_id_with_erasure_frontier`
is the qualified derivation. Writing a source back after a held erasure with an unqualified
helper is a caller error; estate writes use the frontier-aware `Corpus` ingest path. This
current-caller-bounded parity difference is not enforced by the type system (SPEC § 13.10).

### `ScoredChunk`

A standalone 1.0 compatibility result: a chunk plus its retrieval score,
returned only by the legacy passage-hydration hybrid recall (SPEC § 5, B-4).
Absent sub-scores are `nil` / `None`.

**Swift:**

```swift
public struct ScoredChunk: Sendable, Equatable {
    public let chunk: Chunk
    public let score: Float
    public let vectorScore: Float?
    public let keywordScore: Float?
    public init(chunk: Chunk, score: Float,
                vectorScore: Float? = nil, keywordScore: Float? = nil)
}
```

**Rust:**

```rust
pub struct ScoredChunk {
    pub chunk: Chunk,
    pub score: f32,
    pub vector_score: Option<f32>,
    pub keyword_score: Option<f32>,
}
impl ScoredChunk {
    pub fn new(chunk: Chunk, score: f32) -> Self;
    pub fn with_subscores(chunk: Chunk, score: f32,
                          vector_score: Option<f32>,
                          keyword_score: Option<f32>) -> Self;
}
```

### `ChunkerConfiguration`

Standalone-only passage parameters. New 1.1 callers use
`CorpusIndexUnitPolicy.tokenWindows(windowTokens:overlapTokens:)`, whose limits
are expressed in tokens under the versioned CorpusKit passage tokenizer. These
character-based defaults remain
only for 1.0 compatibility (target 800 chars, overlap 100). Overlap is clamped to
`[0, targetChars-1]` (SPEC § 5, B-1).

**Swift:**

```swift
public struct ChunkerConfiguration: Sendable {
    public let targetChars: Int
    public let overlapChars: Int
    public let respectSentences: Bool
    public init(targetChars: Int = 800, overlapChars: Int = 100,
                respectSentences: Bool = true)
}
```

**Rust:**

```rust
pub struct ChunkerConfiguration {
    pub target_chars: usize,
    pub overlap_chars: usize,
    pub respect_sentences: bool,
}
impl ChunkerConfiguration {
    pub fn new(target_chars: usize, overlap_chars: usize,
               respect_sentences: bool) -> Self;
}
impl Default for ChunkerConfiguration { /* 800 / 100 / true */ }
```

### `BM25Parameters`

Robertson–Spärck-Jones BM25 tuning (SPEC § 5, B-2). Defaults k1 = 1.5,
b = 0.75.

**Swift:**

```swift
// Engine/BM25Parameters.swift:8
public struct BM25Parameters: Sendable, Equatable {
    public var k1: Double
    public var b: Double
    public init(k1: Double = 1.5, b: Double = 0.75)
}
```

**Rust:**

```rust
// engine/bm25_weighting/bm25_parameters.rs:5, re-exported by `engine`
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BM25Parameters { pub k1: f64, pub b: f64 }
impl BM25Parameters { pub fn new(k1: f64, b: f64) -> Self; }
impl Default for BM25Parameters { /* 1.5 / 0.75 */ }
```

### `BM25Index`

In-memory BM25 inverted index over chunk text (SPEC § 5, B-2, B-3). An
`actor` in Swift; in Rust, owned state with `&mut self` on the mutating
verbs (`index_documents`, `remove`) and `&self` on reads (`top_k`,
`document_count`). `topK` / `top_k` takes pre-tokenised keyword strings and
returns positive-score hits only (a score of 0 is dropped), so it may return
fewer than `k`.

**Swift:**

```swift
public actor BM25Index {
    public init(tokenizer: any Tokenizer,
                parameters: BM25Parameters = BM25Parameters())
    public func index(_ chunks: [Chunk])
    public func remove(_ chunkID: UUID)
    public func topK(_ k: Int, for tokens: [String]) -> [(id: UUID, score: Float)]
    public func documentCount() -> Int
}
```

**Rust:**

```rust
pub struct BM25Index { /* owned postings + stats */ }
impl BM25Index {
    pub fn new(tokenizer: Arc<dyn Tokenizer>) -> Self;
    pub fn with_parameters(tokenizer: Arc<dyn Tokenizer>,
                           parameters: BM25Parameters) -> Self;
    pub fn index_documents<'a, I>(&mut self, documents: I)
        where I: IntoIterator<Item = (Uuid, &'a str)>;
    pub fn remove(&mut self, doc_id: Uuid);
    pub fn top_k(&self, k: usize, tokens: &[String]) -> Vec<(Uuid, f32)>;
    pub fn document_count(&self) -> usize;
}
```

### `BundleStore`

Standalone 1.0 compatibility storage for copied chunk content. It is excluded
from the GeniusLocusKit composite schema under the 1.1 shared-content contract.
The chunks table joins to SynapseKit by
`chunk.id.uuidString == storedVector.drawerID` (I-5). An `actor` in
Swift over a PersistenceKit `Storage`.

**Swift:**

```swift
public actor BundleStore {
    public static let schemaDeclaration: SchemaDeclaration   // chunks + corpus_metadata tables (kit-ID "CorpusKit", v5, base hop 0 -> 5; a stored 1-4 is refused at open, § 3), neither declared `appendOnly` (`appendOnly: false`): `scrubText` clears verbatim text and content_hash in covered chunks on expunge (SPEC I-2, § 13.2), the store exposes no row delete, and a removed source is suppressed from recall through `RemovedSourceStore`; chunks carries content_hash BLOB nullable (hash-on-write, the node-integrity contract §19) and ext JSON nullable (the forward-compatible ext-slot contract, inert in 1.0); chunks carries physical_time, logical_count and node_id (NOT NULL integers, full-width HLC, I-26) and index idx_chunks_hlc on (physical_time, logical_count, node_id, id)
    public static func deriveChunkHLC(packed: UInt64, createdAt: Date, now: Date) -> HLC   // pure backfill derivation for mootx01 upgrade (R-322 items 2-3; § 3). createdAt -> Int64 ms by (timeIntervalSince1970 * 1000).rounded(); now -> n = that nearest value when Date(timeIntervalSince1970: Double(n) / 1000) == now, else (timeIntervalSince1970 * 1000).rounded(.down), so no stamp is later than now; +infinity or above range -> Int64.max, -infinity, NaN or below range -> Int64.min
    public init(storage: any Storage)
    // Idempotent (B-5); hash-on-write + Merkle rollup (I-11, I-13). Returns the
    // newly inserted chunks. `now`: the write's instant, stamped into each row's
    // created_at; no clock is read (B-5). `rowStore`: a transaction block's `txn.rowStore`
    // when the insert is part of a caller's block (every row, and the rollup,
    // go through it; PERSISTENCEKIT_SPEC B-2a); nil = the storage's own.
    @discardableResult
    public func insert(_ chunks: [Chunk], now: Date, into rowStore: (any RowStore)? = nil) async throws -> [Chunk]
    public func get(id: UUID, asOf: AsOfCoordinate? = nil) async throws -> Chunk?
    public func getMany(ids: [UUID], asOf: AsOfCoordinate? = nil) async throws -> [Chunk]
    public func chunksForSource(_ sourceID: String, asOf: AsOfCoordinate? = nil) async throws -> [Chunk]
    public func count(asOf: AsOfCoordinate? = nil) async throws -> Int   // asOf accepted but not forwarded (I-12)
    public func allChunks(asOf: AsOfCoordinate? = nil) async throws -> [Chunk]           // ordered by (physical_time, logical_count, node_id, id) (I-26)
    public func corpusMerkleRoot(for sourceID: String) async throws -> MerkleRoot   // I-13; .empty if no chunks or no unscrubbed chunk (root NULL)
    public func globalCorpusMerkleRoot() async throws -> MerkleRoot   // I-13; interior hash over all per-corpus roots
    // The stamp-bounded scrub (SPEC § 13.2): only the source's chunks stamped at or before
    // `stamp` (V2; equal is covered), or whose stamp cannot be read (covered), on the
    // storage's own row store, then the root recompute. Returns the rows the update
    // matched. No row-store parameter: the transaction form Corpus.expunge and
    // CorpusInboundSyncStorage use is internal.
    @discardableResult
    public func scrubText(sourceID: String, coveredBy stamp: HLC) async throws -> Int
}
```

**Rust:**

```rust
pub struct BundleStore { /* Arc<dyn Storage>, HashingRowStore, ParentChainCache */ }
impl BundleStore {
    pub fn schema_declaration() -> SchemaDeclaration;   // chunks + corpus_metadata (kit-ID "CorpusKit", v5; a stored 1-4 is refused, surfaced by BundleStore::open as StoreUnavailable)
    pub fn derive_chunk_hlc(packed: u64, created_at_millis: i64, now_millis: i64) -> HLC;   // pure; same rule as Swift deriveChunkHLC (R-322 items 2-3)
    pub fn new(storage: Arc<dyn Storage>) -> Self;
    pub fn open(storage: Arc<dyn Storage>) -> CorpusKitResult<Self>;  // applies schema, wires HashingRowStore
    /// `now_millis`: the write's instant, stamped into each row's created_at; no clock is read (B-5).
    pub fn insert(&self, chunks: &[Chunk], now_millis: i64) -> CorpusKitResult<Vec<Chunk>>;   // hash-on-write + Merkle rollup (I-11, I-13); returns the newly inserted chunks
    /// `insert` through a transaction block's row store (PERSISTENCEKIT_SPEC B-2a).
    pub fn insert_into(&self, chunks: &[Chunk], now_millis: i64, rows: &Arc<dyn RowStore>) -> CorpusKitResult<Vec<Chunk>>;
    pub fn get(&self, id: Uuid, as_of: Option<AsOfCoordinate>) -> CorpusKitResult<Option<Chunk>>;
    pub fn get_many(&self, ids: &[Uuid], as_of: Option<AsOfCoordinate>) -> CorpusKitResult<Vec<Chunk>>;
    pub fn chunks_for_source(&self, source_id: &str, as_of: Option<AsOfCoordinate>) -> CorpusKitResult<Vec<Chunk>>;
    pub fn count(&self, as_of: Option<AsOfCoordinate>) -> CorpusKitResult<usize>;   // as_of accepted but not forwarded (I-12)
    pub fn all_chunks(&self, as_of: Option<AsOfCoordinate>) -> CorpusKitResult<Vec<Chunk>>;
    pub fn corpus_merkle_root(&self, source_id: &str) -> CorpusKitResult<MerkleRoot>;   // I-13; EMPTY if no chunks or no unscrubbed chunk (root NULL)
    pub fn global_corpus_merkle_root(&self) -> CorpusKitResult<MerkleRoot>;   // I-13; interior hash over all per-corpus roots
    /// The stamp-bounded scrub (SPEC § 13.2): only the source's chunks stamped at or before
    /// `erasure` (V2; equal is covered), or whose stamp cannot be read (covered), then the root
    /// recompute. Returns the rows the update matched. Swift: `scrubText(sourceID:coveredBy:)`.
    pub fn scrub_covered(&self, source_id: &str, erasure: HLC) -> CorpusKitResult<usize>;
}
```

### `HybridRecallConfiguration`

Weights, the RRF constant, and optional MMR diversification
(SPEC § 5, B-4). Defaults: vector 0.6, keyword 0.4, rrfK 60, MMR off.

**Swift:**

```swift
public struct HybridRecallConfiguration: Sendable {
    public var vectorWeight: Double
    public var keywordWeight: Double
    public var rrfK: Double           // Cormack et al. recommend 60
    public var mmrLambda: Double?     // nil disables MMR
    public init(vectorWeight: Double = 0.6, keywordWeight: Double = 0.4,
                rrfK: Double = 60, mmrLambda: Double? = nil)
}
```

**Rust:**

```rust
pub struct HybridRecallConfiguration {
    pub vector_weight: f64,
    pub keyword_weight: f64,
    pub rrf_k: f64,
    pub mmr_lambda: Option<f64>,
}
impl Default for HybridRecallConfiguration { /* 0.6 / 0.4 / 60 / None */ }
```

### `Tokenizer` (protocol)

Tokenization protocol shared by every embedding provider; the BM25
index calls `keywordTokens` (SPEC § 4, I-6). Concrete tokenizers live
in `CorpusKitProviders`.

**Swift:**

```swift
public protocol Tokenizer: Sendable {
    var vocabID: String { get }
    var maxTokens: Int { get }
    var padTokenID: Int32 { get }
    var unknownTokenID: Int32 { get }
    func tokenize(_ text: String) -> [Int32]
    func keywordTokens(_ text: String) -> [String]
}
public extension Tokenizer {
    // default: lowercase, fold final sigma U+03C2 to U+03C3,
    // then split on Unicode-alphabetic / ASCII-digit boundaries
    func keywordTokens(_ text: String) -> [String]
}
```

The final-sigma fold is part of the cross-port canonical-token contract.
Because it changes training input for RI, PPMI, LSA, and NMF, their production
defaults use model version `1.1.0`; persisted `1.0.0` bases are not reused.
FDC is stateless and remains `1.0.0`.

**Rust:**

```rust
pub trait Tokenizer: Send + Sync {
    fn vocab_id(&self) -> &str;
    fn max_tokens(&self) -> usize;
    fn pad_token_id(&self) -> i32;
    fn unknown_token_id(&self) -> i32;
    fn tokenize(&self, text: &str) -> Vec<i32>;
    fn keyword_tokens(&self, text: &str) -> Vec<String> {
        default_keyword_tokens(text)
    }
}
pub fn default_keyword_tokens(text: &str) -> Vec<String>;
```

### Providers (`CorpusKitProviders` / `corpus-kit-providers`)

**Described, not present in code (in part).** Of the three text providers
this section specifies, `MiniLMTextProvider` is present in both ports.
`MPNetTextProvider` and `EmbeddingGemmaProvider`, their Swift and Rust blocks
below, and the "All three conform" sentence describe types neither port
declares. The contract is kept as written; the two providers are
**Not present in code**.

Three text providers sharing one shape: `modelID`, `modelVersion`,
`tokenizer` (held as an implementation detail: not part of
SynapseKit's contract, preserving SynapseKit's pure-compute isolation),
a stable `projectionSeed`, and an injected inference closure (Core AI
loading is the host app's job, SPEC § 5 B-6). Seeds are distinct per
provider so engrams never collide across models (I-4). All three
conform to **SynapseKit's `EmbeddingProvider`** directly; each `embed`
enforces the empty-input contract
(`text.isEmpty → Engram.zero`) before tokenize/inference, so the
inference closure is never reached for empty input.

**Swift:**

```swift
public struct MiniLMTextProvider: EmbeddingProvider {
    public let modelID: String          // default "minilm-v6"
    public let modelVersion: String     // default "1.0.0"
    public let tokenizer: any Tokenizer  // default DeterministicTokenizer("minilm-l6-v2")
    public let projectionSeed: UInt64    // default 0x4D49_4E4C_4D_5F76_31 ("MINLM_v1")
    public let inference: @Sendable ([Int32]) async throws -> [Float]   // pooled 384-dim
    public init(modelID: String = "minilm-v6", modelVersion: String = "1.0.0",
                tokenizer: any Tokenizer = DeterministicTokenizer(vocabID: "minilm-l6-v2"),
                projectionSeed: UInt64 = 0x4D49_4E4C_4D_5F76_31,
                inference: @escaping @Sendable ([Int32]) async throws -> [Float])
    public func embed(_ text: String) async throws -> Engram
}

public struct MPNetTextProvider: EmbeddingProvider {
    // default modelID "mpnet-base-v2", seed 0x4D50_4E45_54_5F76_31 ("MPNET_v1"),
    // pooled 768-dim, tokenizer DeterministicTokenizer("mpnet-base")
    public init(modelID: String = "mpnet-base-v2", modelVersion: String = "1.0.0",
                tokenizer: any Tokenizer = DeterministicTokenizer(vocabID: "mpnet-base"),
                projectionSeed: UInt64 = 0x4D50_4E45_54_5F76_31,
                inference: @escaping @Sendable ([Int32]) async throws -> [Float])
    public func embed(_ text: String) async throws -> Engram
}

public struct EmbeddingGemmaProvider: EmbeddingProvider {
    // default modelID "embedding-gemma-300m", seed 0x454D_4247_4D_5F76_31 ("EMBGM_v1"),
    // pooled 768-dim, SentencePiece-shaped DeterministicTokenizer (vocab 256000, max 2048)
    public init(modelID: String = "embedding-gemma-300m", modelVersion: String = "1.0.0",
                tokenizer: any Tokenizer = DeterministicTokenizer(
                    vocabID: "embedding-gemma-300m", vocabSize: 256_000, maxTokens: 2048),
                projectionSeed: UInt64 = 0x454D_4247_4D_5F76_31,
                inference: @escaping @Sendable ([Int32]) async throws -> [Float])
    public func embed(_ text: String) async throws -> Engram
}

public struct DeterministicTokenizer: Tokenizer {
    public let vocabID: String
    public let vocabSize: Int32
    public let maxTokens: Int
    public let padTokenID: Int32        // 0
    public let unknownTokenID: Int32    // 1
    public init(vocabID: String = "deterministic-v1",
                vocabSize: Int32 = 30522, maxTokens: Int = 128)
    public func tokenize(_ text: String) -> [Int32]   // FNV-1a fold into [2, vocabSize)
}
```

**Rust:** the `corpus-kit-providers` crate is specified to carry all four
providers, `DeterministicTokenizer` plus the three named text providers;
in code it carries `DeterministicTokenizer` and `MiniLMTextProvider` only
(`MPNetTextProvider` and `EmbeddingGemmaProvider` are **Not present in code**). The named
providers carry a host-supplied inference seam (`InferenceFn`) mirroring
the Swift inference closure. `DeterministicTokenizer` is the internal
fallback tokenizer held by each named provider until the host injects a
real vocabulary; it is also the conformance fixture tokenizer.

```rust
/// Sync inference seam: token IDs in, pooled float vector out. The host
/// injects it, exactly as Swift providers take `([Int32]) async throws -> [Float]`.
pub type InferenceFn = Box<dyn Fn(&[i32]) -> Result<Vec<f32>, String> + Send + Sync + 'static>;

pub struct DeterministicTokenizer { /* vocab_id, vocab_size, max_tokens */ }
impl DeterministicTokenizer {
    pub fn new() -> Self;
    pub fn with_parameters(vocab_id: impl Into<String>,
                           vocab_size: i32, max_tokens: usize) -> Self;
}
impl Default for DeterministicTokenizer { /* "deterministic-v1" / 30522 / 128 */ }
impl Tokenizer for DeterministicTokenizer { /* FNV-1a fold, matches Swift */ }

pub struct MiniLMTextProvider { /* model_id, model_version, tokenizer, projection_seed, inference */ }
impl MiniLMTextProvider {
    /// Swift defaults: model_id "minilm-v6", DeterministicTokenizer("minilm-l6-v2"),
    /// seed 0x4D49_4E4C_4D5F_7631 ("MINLM_v1"), vocab 30522, max 128 tokens.
    pub fn new(inference: impl Fn(&[i32]) -> Result<Vec<f32>, String> + Send + Sync + 'static) -> Self;
    pub fn with_parameters(model_id: impl Into<String>, model_version: impl Into<String>,
                           tokenizer: Box<dyn Tokenizer>, projection_seed: u64,
                           inference: impl Fn(&[i32]) -> Result<Vec<f32>, String> + Send + Sync + 'static) -> Self;
}
impl EmbeddingProvider for MiniLMTextProvider { /* embed, embed_float */ }

/// Feature "onnx", Rust only: all-MiniLM-L6-v2 on ONNX Runtime (dim 384), the instance of
/// EmbeddingModelConfig::Pretrained. load reads the model directory's vocab.txt first: a missing
/// file or directory is ModelUnavailable naming the path, and a hash other than the floor spec's
/// tokenizer_hash is TokenizerMismatch { expected, actual }; OnnxSpanInference::load's errors then
/// pass through. Empty text gives Engram::ZERO and empty floats without reaching the seam. A seam
/// error, a wrong row count, or a vector that is not 384 floats is SynapseKitError::EmbeddingFailed
/// naming "onnx-minilm-l6-v2".
pub struct OnnxMiniLMProvider { /* inference */ }
impl OnnxMiniLMProvider {
    pub const MODEL_ID: &'static str = "onnx-minilm-l6-v2";
    pub const MODEL_VERSION: &'static str = "MiniLM-L6-v2-r1_l256";
    pub const DIMENSION: usize = 384;
    pub const PROJECTION_SEED: u64 = 0x4F4E_4E58_4D4C_4D31;
    pub fn load(model_dir: &Path, unit: PlacementUnit) -> Result<Self, EncoderError>;
}
impl EmbeddingProvider for OnnxMiniLMProvider { /* embed, embed_float, embed_pair, embed_batch */ }

pub struct MPNetTextProvider { /* model_id, model_version, tokenizer, projection_seed, inference */ }
impl MPNetTextProvider {
    /// Swift defaults: model_id "mpnet-base-v2", DeterministicTokenizer("mpnet-base"),
    /// seed 0x4D50_4E45_545F_7631 ("MPNET_v1"), vocab 30522, max 128 tokens.
    pub fn new(inference: impl Fn(&[i32]) -> Result<Vec<f32>, String> + Send + Sync + 'static) -> Self;
    pub fn with_parameters(model_id: impl Into<String>, model_version: impl Into<String>,
                           tokenizer: Box<dyn Tokenizer>, projection_seed: u64,
                           inference: impl Fn(&[i32]) -> Result<Vec<f32>, String> + Send + Sync + 'static) -> Self;
}
impl EmbeddingProvider for MPNetTextProvider { /* embed, embed_float */ }

pub struct EmbeddingGemmaProvider { /* model_id, model_version, tokenizer, projection_seed, inference */ }
impl EmbeddingGemmaProvider {
    /// Swift defaults: model_id "embedding-gemma-300m",
    /// DeterministicTokenizer("embedding-gemma-300m", vocab 256000, max 2048),
    /// seed 0x454D_4247_4D5F_7631 ("EMBGM_v1").
    pub fn new(inference: impl Fn(&[i32]) -> Result<Vec<f32>, String> + Send + Sync + 'static) -> Self;
    pub fn with_parameters(model_id: impl Into<String>, model_version: impl Into<String>,
                           tokenizer: Box<dyn Tokenizer>, projection_seed: u64,
                           inference: impl Fn(&[i32]) -> Result<Vec<f32>, String> + Send + Sync + 'static) -> Self;
}
impl EmbeddingProvider for EmbeddingGemmaProvider { /* embed, embed_float */ }
```

#### `FDCProvider`: Frequency-Discriminating Code (both ports)

This optional provider is outside the default ensemble. It encodes each
chunk as a 256-dimensional float vector by hashing its vocabulary
terms through a fixed codebook (`fdcNodeVector`). No inference closure; no
training. Projection seed `fdcProjectionSeed` ("FDCV1P", `0x4644_435F_5631_5F50`).
Cross-port classification also requires the Lattice tokenizer contract: Rust
splits ASCII `:` to match Foundation word enumeration, and macOS Rust resolves
the writable `WordClassTable.json` from the same
`~/Library/Application Support/com.mootx01.lattice` root as Swift. An explicit
environment override still takes precedence.

**Swift:**

```swift
public let fdcDimension: Int                // 256
public let fdcProjectionSeed: UInt64        // 0x4644_435F_5631_5F50 ("FDCV1P")
public func fdcNodeVector(code: String) -> [Float]  // deterministic 256-dim code vector

public final class FDCProvider: EmbeddingProvider, @unchecked Sendable {
    public let modelID: String              // default "fdc-v1"
    public let modelVersion: String         // default "1.0.0"
    public init(modelID: String = "fdc-v1", modelVersion: String = "1.0.0")
    public func embed(_ text: String) async throws -> Engram
    public func embedFloat(_ text: String) async throws -> [Float]
    public func embedPair(_ text: String) async throws -> (engram: Engram, floats: [Float])
}
```

**Rust:** the described Rust twin is an equivalent `FdcProvider` in
`corpus-kit-providers` with the same modelID default, projectionSeed, and
256-dim codebook. Parity status: **Not present in code**: neither port
declares an `FDCProvider` / `FdcProvider` type (the Swift block above is
likewise described, not implemented), and no Rust conformance test covers
it.

#### Distributional providers: `CorpusKitProviders` / `corpus-kit-providers`

`RandomIndexingProvider` remains in the default build. The additional
record-vector providers below are retained API history for optional builds.
They are excluded from current production recall, and their constants remain
available for provider conformance checks. See
[the retirement ledger](../decisions/DECISION_RETIRED_TECHNIQUES_LEDGER.md).
`AppleNLProvider.swift`, `NeuralEmbedProvider.swift` and
`NLEmbeddingProvider.swift` are retained behind `#if APPLE_ENCODERS` and
compile only under that flag; see the retirement ledger's Deferred
implementations section.

**`RandomIndexingProvider`** (slot 0, default signal):

```swift
public let riDimension: Int                 // 2048
public let riNonzeros: Int                  // 10
public let riWindow: Int                    // 4
public let riProjectionSeed: UInt64         // 0x5249_5F56_315F_4D58 ("RI_V1_MX")
public func riIndexVector(term: String) -> [Float]

public final class RandomIndexingProvider: EmbeddingProvider, @unchecked Sendable {
    public let modelID: String              // default "random-indexing-v1"
    public let modelVersion: String         // default "1.1.0"
    public init(modelID: String = "random-indexing-v1", modelVersion: String = "1.1.0",
                projectionSeed: UInt64 = riProjectionSeed)
    public func train(terms: [String], window: Int = riWindow)  // one call = one document (df + N counted)
    public func finalize()  // fit the IDF table + corpus-mean direction; required before embed
    public var vocabularySize: Int
    public var documentCount: Int           // documents folded by train (the IDF corpus size N)
    public func contextVector(forTerm term: String) -> [Float]?
    public func inverseDocumentFrequency(forTerm term: String) -> Float?  // fitted idf, nil when OOV/unfinalized
    public var corpusMeanDirection: [Float] // fitted unit mean direction (D long), empty when none
    public func releaseBasis()  // drop the vocab table and the pooling fit; retains the projection seed
    // TrainableEmbeddingBasis: trainOnCorpus, serializeBasis, init(deserializing:),
    //   reconstructBasis(from:), addToCounts, serializeCounts, restoreCounts(from:),
    //   countsVocabularySize
    public func embed(_ text: String) async throws -> Engram
    public func embedFloat(_ text: String) async throws -> [Float]
    public func embedPair(_ text: String) async throws -> (engram: Engram, floats: [Float])
}
```

**`PpmiProvider`** (slot 1, deferred provider):

```swift
public let ppmiDimension: Int               // 2048
public let ppmiNonzeros: Int                // 10
public let ppmiWindow: Int                  // 4
public let ppmiProjectionSeed: UInt64       // 0x5050_4D49_5F56_314D ("PPMI_V1M")

public final class PpmiProvider: EmbeddingProvider, @unchecked Sendable {
    public let modelID: String              // default "ppmi-v1"
    public let modelVersion: String
    public init(modelID: String = "ppmi-v1", modelVersion: String = "1.1.0",
                dimension: Int = ppmiDimension, nonzeros: Int = ppmiNonzeros,
                window: Int = ppmiWindow, projectionSeed: UInt64 = ppmiProjectionSeed)
    public func train(terms: [String], window: Int = ppmiWindow)  // one call = one document (df + N counted)
    public func finalize()  // apply PMI transform, then fit the IDF table + corpus-mean direction; must be called before embed
    public var vocabularySize: Int
    public var trainingVocabSize: Int
    public var documentCount: Int
    public func ppmiVector(forTerm term: String) -> [Float]?
    public func inverseDocumentFrequency(forTerm term: String) -> Float?
    public var corpusMeanDirection: [Float]
    public func releaseBasis()
    // TrainableEmbeddingBasis surface (same as RI)
}
```

**`LsaProvider`** (slot 2, deferred provider):

```swift
public let lsaProjectionSeed: UInt64        // 0x4C53415F56315F4D ("LSA_V1_M")
public let lsaDefaultRank: Int              // 64

public final class LsaProvider: EmbeddingProvider, @unchecked Sendable {
    public let modelID: String              // default "lsa-v1"
    public let modelVersion: String
    public let rank: Int                    // SVD rank (default lsaDefaultRank)
    public let reducedVocabCap: Int         // vocabulary cap before SVD
    public let svdSweeps: Int               // Jacobi sweep count
    public init(modelID: String = "lsa-v1", modelVersion: String = "1.1.0",
                rank: Int = lsaDefaultRank, reducedVocabCap: Int = 8192,
                svdSweeps: Int = 30, projectionSeed: UInt64 = lsaProjectionSeed)
    public func train(document: String)     // accumulate one document's TF
    public func finalize()                  // run SVD; must be called before embed
    public var documentCount: Int
    public var vocabularySize: Int
    public var isFinalized: Bool
    public var effectiveRank: Int
    public func documentEmbedding(at docIdx: Int) -> [Float]?
    public func releaseBasis()
    // TrainableEmbeddingBasis surface (same as RI)
}
```

**`NmfProvider`** (slot 3, deferred provider):

```swift
public let nmfProjectionSeed: UInt64        // 0x4E4D465F56315F4D ("NMF_V1_M")
public let nmfDefaultRank: Int              // 32
public let nmfDefaultIterations: Int        // 100
public let nmfFactorizationSeed: UInt64     // 0xDEAD_BEEF_CAFE_BABE

public final class NmfProvider: EmbeddingProvider, @unchecked Sendable {
    public let modelID: String              // default "nmf-v1"
    public let modelVersion: String
    public let rank: Int                    // NMF rank (default nmfDefaultRank)
    public let reducedVocabCap: Int
    public let maxIterations: Int           // default nmfDefaultIterations
    public let seed: UInt64                 // NMF random init seed (default nmfFactorizationSeed)
    public init(modelID: String = "nmf-v1", modelVersion: String = "1.1.0",
                rank: Int = nmfDefaultRank, reducedVocabCap: Int = 8192,
                maxIterations: Int = nmfDefaultIterations,
                seed: UInt64 = nmfFactorizationSeed,
                projectionSeed: UInt64 = nmfProjectionSeed)
    public func train(document: String)
    public func finalize()                  // TF-IDF matrix, NMF factorization, corpus-mean fit
    public var documentCount: Int
    public var vocabularySize: Int
    public var isFinalized: Bool
    public var effectiveRank: Int
    public var corpusMeanDirection: [Float] // fitted unit mean direction in the k-dim fold-in space
    public func documentEmbedding(at docIdx: Int) -> [Float]?  // raw H-column loading (conformance read)
    public func releaseBasis()
    // TrainableEmbeddingBasis surface (same as RI)
}
```

**Pooling (the embed contract of RI, PPMI, and NMF).** `embed`, `embedFloat`,
and `embedPair` are ONE function for documents and queries. RI and PPMI pool
through `DistributionalPooling.pool`: the DISTINCT terms of the text (UTF-8
order), each weighted by its fitted smoothed IDF, summed, L2-normalised, the
component along the fitted unit corpus-mean direction removed
(`u − (u·m̂) m̂`), L2-normalised again. NMF builds the text's TF-IDF vector
(`ln(1+tf)·idf` over the reduced vocabulary), folds it in through the
pseudo-inverse of W, L2-normalises, removes the fitted mean direction, and
L2-normalises. The IDF table and mean direction are fitted at `finalize()` and
travel in the basis blob (format v2). A text whose matched terms all carry
IDF 0 (a one-document corpus, or the corpus mean itself) pools to no signal:
`embedFloat` returns `[]`, `embed` returns `.zero`, an opt-out, distinct from
the all-OOV vocabulary miss. An unfinalized RI or PPMI provider (trained, no
`finalize()`) reports no basis the same way. Measured on the conformance
corpus (`dense_pooling_vectors.json`): mean pairwise cosine RI −0.088,
PPMI −0.089, NMF −0.091; every document's opening sentence ranks that document
first; document and query paths agree bit-for-bit.

All four distributional providers ship in `corpus-kit-providers` with identical
constants, default parameters, and `TrainableEmbeddingBasis` surface. Both ports
are at parity (Confirmed; the basis round-trip produces byte-identical blobs: see
§ 2 distributional-provider basis serialization and the concordance table).

> **Provider surface (both ports):** Swift and Rust providers conform to
> SynapseKit's `EmbeddingProvider`. Tokenizer stays in CorpusKit as a
> per-provider implementation detail (not part of SynapseKit's contract)
> preserving SynapseKit's pure-compute isolation.
>
> The Rust `corpus-kit-providers` crate ships `DeterministicTokenizer`,
> `MiniLMTextProvider`, `RandomIndexingProvider` and `LsaProvider`, the
> providers both ports share (Swift adds the Apple NL providers under
> `AppleEncoders`). This interface also describes
> `FDCProvider`, `MPNetTextProvider`, `EmbeddingGemmaProvider`, `PpmiProvider`
> and `NmfProvider`; neither port declares those types. `MiniLMTextProvider`
> uses the same host-inference seam model as Swift: `InferenceFn`
> (synchronous, token IDs in / pooled float vector out); the kit owns only the
> tokenizer and projection, and model weights remain the host's concern. The
> crate's optional `onnx` feature adds the in-process runtime for the encoder
> stack and `OnnxMiniLMProvider`, the all-MiniLM-L6-v2 `EmbeddingProvider`; it
> is not on by default.

#### Distributional-provider support types (both ports)

`TermDocumentCounts` and `ReducedVocabulary` live in
`Sources/CorpusKitProviders/` (Swift) and `rust/providers/src/`
(Rust). They are shared utilities consumed internally by `LsaProvider`
and `NmfProvider`; they are public API so callers who drive training
directly (e.g. conformance tests) can read the accumulated counts.

**`TermDocumentCounts`**: encounter-order vocabulary builder plus raw
TF and DF counts, used by all four distributional providers (LSA/NMF fold
text; RI/PPMI fold already-tokenized documents for document frequency). Both
legs agree on vocabulary encounter order and raw counts; downstream
conformance vectors pin the bit-identical contract.

```swift
// Sources/CorpusKitProviders/TermDocumentCounts.swift

/// The one IDF weighting every distributional provider shares:
/// max(0, ln((N + 1) / (df + 1))). Float throughout; bit-identical to Rust.
public func smoothedInverseDocumentFrequency(documentFrequency df: Int, documentCount N: Int) -> Float

public struct TermDocumentCounts {
    /// term → encounter-order index (deterministic for a fixed training sequence)
    public internal(set) var vocab: [String: Int]
    /// tfCounts[docIdx][termIdx] = raw count
    public internal(set) var tfCounts: [[Int: Int]]
    /// dfCounts[termIdx] = number of documents containing that term
    public internal(set) var dfCounts: [Int: Int]

    public init()
    /// Reconstruct from a persisted vocab + document count without re-tokenizing
    /// (deserialization path — raw TF rows are training scratch, not serialized).
    public init(restoredVocab vocab: [String: Int], documentCount: Int)
    /// Reconstruct the document-frequency table of a term-consuming provider
    /// (RI/PPMI counts blob): indices assigned in UTF-8 order of the term.
    public init(restoredDocumentFrequencies: [String: Int], documentCount: Int)

    /// Tokenize text, assign encounter-order vocab indices, accumulate TF and DF.
    /// No-op for text that tokenizes to nothing. Does NOT call Date().
    public mutating func addDocument(_ text: String)

    /// Lightweight anchor variant: grow vocab and document count without
    /// retaining per-document TF rows or DF counts (incremental counts path).
    /// Does NOT call Date().
    public mutating func addDocumentForCountsAnchor(_ text: String)

    /// Fold one already-tokenized document: vocab + DF + document count, no TF row.
    /// Each distinct term counts once. Empty input is not a document.
    public mutating func addDocumentTerms(_ terms: [String])

    public var documentCount: Int    { tfCounts.count }
    public var vocabularySize: Int   { vocab.count }
    public func documentFrequency(of term: String) -> Int
    public func inverseDocumentFrequency(of term: String) -> Float
    public var documentFrequencies: [String: Int]   // term → df (the counts-codec shape)
}
```

**`DistributionalPooling`**: the one pooling function for the term-vector
families (RI, PPMI); documents and queries share it.

```swift
// Sources/CorpusKitProviders/DistributionalPooling.swift
public enum DistributionalPooling {
    /// Distinct terms (UTF-8 order) → Σ idf(t)·vector(t) → l2Normalize →
    /// remove the component along meanDirection → l2Normalize.
    /// vector nil = no signal (nothing contributed, or collapsed to zero);
    /// hits = distinct terms that had a vector (0 = vocabulary miss).
    public static func pool(terms: [String], vectors: [String: [Float]], idf: [String: Float],
                            meanDirection: [Float], dimension: Int) -> (vector: [Float]?, hits: Int)
    /// unit − (unit·m̂) m̂; unchanged when meanDirection is empty or mismatched.
    public static func removeMeanDirection(from unit: [Float], meanDirection: [Float]) -> [Float]
    /// l2Normalize(Σ_t df(t)·idf(t)·vector(t)), keys in UTF-8 order; empty when nothing contributed.
    public static func meanDirection(vectors: [String: [Float]], idf: [String: Float],
                                     documentFrequency: (String) -> Int, dimension: Int) -> [Float]
}
```

**Rust** (`corpus-kit-providers`; re-exported at crate root as
`corpus_kit_providers::TermDocumentCounts`):

```rust
pub struct TermDocumentCounts {
    pub vocab: HashMap<String, usize>,          // term → encounter-order index
    pub tf_counts: Vec<HashMap<usize, usize>>,  // per-document TF counts
    pub df_counts: HashMap<usize, usize>,       // term → document frequency
}
impl TermDocumentCounts {
    pub fn new() -> Self;
    /// Mirror of Swift's `init(restoredVocab:documentCount:)`.
    pub fn from_restored(vocab: HashMap<String, usize>, document_count: usize) -> Self;
    /// Mirror of Swift's `init(restoredDocumentFrequencies:documentCount:)`.
    pub fn from_restored_document_frequencies(document_frequencies: HashMap<String, usize>, document_count: usize) -> Self;
    pub fn add_document(&mut self, text: &str);
    pub fn add_document_for_counts_anchor(&mut self, text: &str);
    pub fn add_document_terms(&mut self, terms: &[&str]);
    pub fn document_count(&self) -> usize;
    pub fn vocabulary_size(&self) -> usize;
    pub fn document_frequency(&self, term: &str) -> usize;
    pub fn inverse_document_frequency(&self, term: &str) -> f32;
    pub fn document_frequencies(&self) -> HashMap<String, usize>;
}
impl Default for TermDocumentCounts { /* new() */ }

/// max(0, ln((n + 1) / (df + 1))) — twin of `smoothedInverseDocumentFrequency`.
pub fn smoothed_inverse_document_frequency(df: usize, n: usize) -> f32;

// rust/providers/src/distributional_pooling.rs (re-exported at the crate root)
pub fn pool(terms: &[String], vectors: &HashMap<String, Vec<f32>>, idf: &HashMap<String, f32>,
            mean_direction: &[f32], dimension: usize) -> (Option<Vec<f32>>, usize);
pub fn remove_mean_direction(unit: &[f32], mean_direction: &[f32]) -> Vec<f32>;
pub fn mean_direction(vectors: &HashMap<String, Vec<f32>>, idf: &HashMap<String, f32>,
                      document_frequency: impl Fn(&str) -> usize, dimension: usize) -> Vec<f32>;
```

The Rust providers expose the same fitted-state reads: `finalize()` on
`RandomIndexingProvider`, `document_count()`,
`inverse_document_frequency_for_term(&str) -> Option<f32>` and
`corpus_mean_direction() -> &[f32]` on RI and PPMI, and
`corpus_mean_direction()` on `NmfProvider`.

**`ReducedVocabulary`**: frozen IDF-reduced vocabulary selection for
the dense LSA/NMF factorizations. The selection algorithm is
bit-identical across ports: drop hapax (df < 2), rank remaining terms
by document frequency descending then UTF-8 byte order ascending, keep
the top K. Below the cap the full vocabulary is returned unchanged.

```swift
// Sources/CorpusKitProviders/defaultReducedVocabCap.swift, ReducedVocabulary.swift,
// selectReducedVocabulary.swift

/// Default cap K for the reduced vocabulary (both ports).
public let defaultReducedVocabCap: Int = 512  // K²·numDocs cost keeps large-corpus reindex in seconds range

/// Frozen reduced vocabulary: ordered kept terms plus maps needed
/// to remap full-vocab TF rows at train time and query terms at projection time.
public struct ReducedVocabulary: Sendable {
    public let keptTerms: [String]           // column i == keptTerms[i]
    public let termToColumn: [String: Int]   // term → reduced column
    public let fullIndexToColumn: [Int: Int] // full-vocab index → reduced column
    public var size: Int { keptTerms.count }
}

/// Select the shared reduced vocabulary from maintained term-document counts.
/// No-op when fullVocab.count ≤ cap (small estates, conformance fixtures).
public func selectReducedVocabulary(
    vocab: [String: Int],
    dfCounts: [Int: Int],
    documentCount N: Int,
    cap: Int = defaultReducedVocabCap
) -> ReducedVocabulary
```

**Rust** (`corpus-kit-providers`; reachable as
`corpus_kit_providers::reduced_vocab::{ReducedVocabulary, DEFAULT_REDUCED_VOCAB_CAP, select_reduced_vocabulary}`):

```rust
// rust/providers/src/reduced_vocab.rs; pub mod re-exported from lib.rs

pub const DEFAULT_REDUCED_VOCAB_CAP: usize = 512;  // mirrors Swift defaultReducedVocabCap

pub struct ReducedVocabulary {
    pub kept_terms: Vec<String>,
    pub term_to_column: HashMap<String, usize>,
    pub full_index_to_column: HashMap<usize, usize>,
}
impl ReducedVocabulary {
    pub fn size(&self) -> usize;
}

pub fn select_reduced_vocabulary(
    vocab: &HashMap<String, usize>,
    df_counts: &HashMap<usize, usize>,
    _document_count: usize,
    cap: usize,
) -> ReducedVocabulary;
```

> **Parity note.** Both ports are at parity. The selection is
> deterministic and produces identical column assignments on both legs
> (df descending, then term UTF-8 byte order ascending: Rust `&str` Ord
> matches Swift's `Array(term.utf8)` compare). Covered by
> `reduced_vocab.rs` tests.

#### Deferred platform providers

The earlier platform embedding adapters are outside the current provider
surface. Their disposition is recorded in
[the retirement ledger](../decisions/DECISION_RETIRED_TECHNIQUES_LEDGER.md).

### Distributional-provider basis serialization (both ports)

The four stateful distributional providers (`RandomIndexingProvider`,
`PpmiProvider`, `LsaProvider`, `NmfProvider`) expose a versioned,
little-endian **basis serialization** API. A trained provider serializes
its basis to bytes and a deserializing initializer/constructor
reconstructs a provider whose embeddings are bit-identical to the
original. The same trained state produces a **byte-identical blob on both
ports**; this is the cross-port conformance contract (FDC is stateless and
has no basis: it carries no serialization API).

**Byte format (the contract).** Each blob is framed as
`MAGIC (4 ASCII bytes) | FORMAT_VERSION (1 byte) | payload`. Magic is
per-provider (`RIB1`, `PPB1`, `LSB1`, `NMB1`; counts blobs `RICT`, `PPMC`,
`LSAC`, `NMFC`). All integers and floats are **little-endian**; floats are
IEEE-754 bit patterns (`Float.bitPattern` / `f32::to_le_bytes`); strings are
UInt32-length-prefixed UTF-8; arrays/maps are UInt32-count-prefixed; map keys
(values `[Float]`, `UInt32`, or `Float32`) are emitted in ascending UTF-8 byte
order so both ports produce identical bytes. The shared codec lives in
`BasisWriter.swift`, `BasisReader.swift` (+ `BasisReader+Collections.swift`) and
`basisFormatVersion.swift` / `basis_codec.rs` and `basis_codec/` (one definition per port). An unknown
format version, a magic mismatch, or a truncated blob is rejected with a
structured error, `CorpusKitError.decodingFailure` (Swift) /
`BasisCodecError` (Rust), never a crash or panic.

**Format version 2 (current).** The pooling fit travels in the blob. Payloads
after `MAGIC | 2`:

| Blob | Payload |
| :--- | :--- |
| `RIB1` | `modelID \| modelVersion \| projectionSeed(u64) \| vocab (String→[Float]) \| idf (String→Float32) \| meanDirection ([Float])` |
| `PPB1` | `modelID \| modelVersion \| projectionSeed \| ppmiVectors (String→[Float]) \| idf (String→Float32) \| meanDirection ([Float])` |
| `NMB1` | `… \| vocab (String→u32) \| W \| H \| idfWeights ([Float], per reduced column) \| meanDirection ([Float], k long)` |
| `LSB1` | unchanged from v1 (shares the version byte; one constant per codec) |
| `RICT` | `modelID \| modelVersion \| projectionSeed \| vocab (String→[Float]) \| documentCount(u32) \| documentFrequencies (String→u32)`; the decomposed header carries an EMPTY vocab map ahead of the two new fields |
| `PPMC` | `… \| coCount \| documentCount(u32) \| documentFrequencies (String→u32)` |
| `LSAC`, `NMFC` | unchanged from v1 |

A version-1 blob is refused by every reader (`unsupported format version 1
(expected 2)`); it is never decoded as if it were current.

**`BasisBlobFrame` / `basis_blob_frame` (CorpusKit core).** Core never
interprets the payload on any runtime path. The owner upgrade operations (in the
`CorpusProviderCountsStore` section) are the one exception: they parse a complete retired
stock counts frame with a private frozen validator. Otherwise core reads only the
five-byte frame, to recognise a blob
written by another codec generation:

```swift
// Sources/CorpusKit/BasisBlobFrame.swift
public enum BasisBlobFrame {
    public static let length: Int                              // 5
    public static func formatVersion(of blob: Data) -> UInt8?   // nil when too short
    public static func magic(of blob: Data) -> Data?
    /// Same magic, different version byte. A short blob or another magic is not "stale".
    public static func isStaleVersion(persisted: Data, current: Data) -> Bool
}
```
```rust
// rust/src/basis_blob_frame.rs
pub const LENGTH: usize;                                   // 5
pub fn format_version(blob: &[u8]) -> Option<u8>;
pub fn magic(blob: &[u8]) -> Option<&[u8]>;
pub fn is_stale_version(persisted: &[u8], current: &[u8]) -> bool;
```

Open-path behaviour (both ports): when the persisted basis for a trainable
slot is stale against the frame the fresh provider writes, the slot opens
UNTRAINED (basis digest = the untrained sentinel; an error-level log names
both versions) and the ordinary provider reconcile / `mootx01 upgrade` retrain
publishes a current basis. `CorpusProviderCountsStore.restoreCounts(into:)` /
`restore_counts_into` return `false` for a stale-frame counts row, the same
contract as the invalidation sentinel. On an established basis the counts-path
guard decides the same miss first (SPEC B-22 guard 2, S-158), records
`corpus(.noCountsRow)` and retrains from the corpus, forced or not.

**Swift:**

```swift
// On each of RandomIndexingProvider, PpmiProvider, LsaProvider, NmfProvider:
public func serializeBasis() -> Data
public convenience init(deserializing data: Data) throws  // throws CorpusKitError.decodingFailure

// Shared codec (CorpusKitProviders):
public let basisFormatVersion: UInt8  // current format version (2)
public struct BasisWriter { /* writeU32/writeU64/writeF32/writeString/writeStringF32Map/… */ }
public struct BasisReader { /* readU32/…/readStringF32Map; throws on truncation/bad header */ }
```

**Rust:** the `corpus-kit-providers` crate exposes the mirror API.

```rust
// On each of RandomIndexingProvider, PpmiProvider, LsaProvider, NmfProvider:
pub fn serialize_basis(&self) -> Vec<u8>;
pub fn from_serialized_basis(bytes: &[u8]) -> Result<Self, BasisCodecError>;

// Shared codec:
pub const BASIS_FORMAT_VERSION: u8;        // 2
pub struct BasisWriter { /* write_u32/write_u64/write_f32/write_string/write_string_f32_map/… */ }
pub struct BasisReader<'a> { /* read_u32/…/read_string_f32_map; Err(Truncated) on short blob */ }
pub enum BasisCodecError { Truncated(String), MagicMismatch(String),
                           UnsupportedVersion(String), InvalidUtf8(String) }
```

> **Round-trip law.** For every provider and every text:
> `train → serialize → deserialize → embed(text)` is bit-identical to
> `train → embed(text)`. For LSA and NMF the serialized basis carries the
> raw factors (LSA: U / σ / Vᵀ; NMF: W / H) plus the term-document support
> (vocabulary + document count), so both query embeddings (fold-in) and
> training-document embeddings reproduce exactly on each port. The
> embed-irrelevant training scratch (PPMI co-occurrence counts; raw
> per-document TF rows) is intentionally not serialized.

### `TrainableEmbeddingBasis` seam (both ports)

The `TrainableEmbeddingBasis` protocol/trait is the **type-erasure seam** that
lets a host drive training and basis serialization through a type-erased
provider without a layering inversion. It is **declared in CorpusKit core**
(not SynapseKit: training-on-corpus is a Corpus concern, and a future
pre-trained encoder must be able to NOT conform); the four
distributional providers (`RandomIndexingProvider`, `PpmiProvider`,
`LsaProvider`, `NmfProvider`) **conform in `CorpusKitProviders` /
`corpus-kit-providers`** (layering: providers → core). FDC, the deterministic
provider, and the named model cases do NOT conform.

It surfaces three operations:
- `trainOnCorpus(texts:)`: the conformer tokenizes each raw text with the
  canonical `defaultKeywordTokens` where its training API consumes term
  sequences (RI, PPMI), or passes raw text where its API consumes documents
  (LSA, NMF), and runs its own heterogeneous train+finalize sequence. It is
  deterministic (no `Date()`/`now`). Driving training through `trainOnCorpus`
  produces the **same trained state** (and therefore the same
  `serializeBasis()` blob byte-for-byte) as the direct train/finalize
  API (the seam-equivalence conformance gate). Provider construction config (LSA/NMF
  rank, SVD sweeps, iteration count, seeds) is the caller's choice; the seam
  governs only the training sequence.
- `serializeBasis()` / `serialize_basis()`: surfaces the basis codec.
- reconstruction: dispatched by `EmbeddingModel.reconstruct(from:)` (Swift) /
  `EmbeddingModelConfig::reconstruct(&self, basis:)` (Rust), which routes the
  blob through the carried provider's conformance to the correct concrete
  type's deserializing initializer. Non-trainable models return
  `CorpusKitError.notTrainable` (Swift) / `CorpusKitError::NotTrainable` (Rust):
  never a crash/panic. `EmbeddingModel.isTrainable` / `is_trainable()` is the
  capability-detection helper.

The seam also carries the **maintained-counts** operations (the incremental
counts table: see the `CorpusProviderCountsStore` section below). These let the
host maintain each trainable provider's raw additive statistics through the
type-erased provider instead of rebuilding them merely to measure growth:
- `addToCounts(text:)` / `add_to_counts(&mut self, text:)`: fold one canonical
  index unit into the accumulated counts (RI/PPMI fold a term sequence; LSA/NMF
  fold a document into a lightweight vocab+doc-count anchor, O(vocab) not
  O(corpus)). In attached GLK mode that unit is a whole GLK Drawer; standalone
  behavior follows the standalone database's explicit index-unit policy.
- `serializeCounts()` / `serialize_counts()`: snapshot the raw additive state
  (distinct from `serializeBasis`; the counts codec, persisted in
  `corpus_provider_counts`). Byte-identical across ports.
- `restoreCounts(from:)` / `restore_counts(&mut self, bytes:)`: resume the
  snapshot in place; does NOT rebuild the derived basis. Throws/returns
  `decodingFailure` / `DecodingFailure` on a bad blob: never crashes.
- `countsVocabularySize` / `counts_vocabulary_size()`: the cheap vocabulary
  anchor the autonomic governor's vocab-growth retrain trigger reads.

The seam also exposes two **counts-path retrain** members used by
`CorpusContentEngine.trainTrainableSlots` to determine whether a forced retrain
of an established slot whose counts can be restored can skip full corpus
re-tokenization (SPEC B-22; a restore miss never reaches them, S-158):
- `finalizeFromCounts()` / `finalize_from_counts(&mut self)`: derives the
  serving basis from restored maintained counts, reading no corpus text. Returns
  `true` for RI (restoration of the term-to-context-vector vocabulary IS the
  basis; finalization is a no-op) and PPMI (the full raw co-occurrence state is
  in the counts blob; one finalize pass yields a byte-identical basis to a
  from-scratch `trainOnCorpus` over the same accumulated corpus). Returns `false`
  for LSA and NMF (per-document TF rows are not persisted; corpus re-tokenization
  is required). Returning `false` leaves the provider state unchanged. Default:
  `false`, counts-only finalization is an explicit per-provider opt-in.
- `countsDeltaFoldSafe` / `counts_delta_fold_safe()`: `true` only for providers
  whose incremental fold is commutative: PPMI uses integer count maps (coCount,
  termCount, totalPairs, totalTerms) whose fold order is irrelevant to the derived
  basis. `false` for float in-place accumulators (RI: float addition is not
  associative, folding after restore can differ by a rounding step from a
  from-scratch fold in canonical order) and for providers
  whose counts blob does not fully determine the basis (LSA, NMF). The retrain
  wiring reads `countsDeltaFoldSafe` only after `finalizeFromCounts()` returns
  `true`. Default: `false`.

**Swift:**

```swift
public protocol TrainableEmbeddingBasis: AnyObject, Sendable {
    func trainOnCorpus(texts: [String])
    func serializeBasis() -> Data
    func reconstructBasis(from basis: Data) throws -> any EmbeddingProvider & Sendable
    // Maintained counts (incremental counts table):
    func addToCounts(text: String)
    func serializeCounts() -> Data
    func restoreCounts(from data: Data) throws
    var countsVocabularySize: Int { get }
    // Counts-path retrain (SPEC B-22); both default to false:
    func finalizeFromCounts() -> Bool
    var countsDeltaFoldSafe: Bool { get }
}

// On EmbeddingModel:
public var isTrainable: Bool
public func reconstruct(from basis: Data) throws -> any EmbeddingProvider & Sendable
```

**Rust:** `EmbeddingProvider` is a supertrait (the Rust mirror of Swift's
`as? TrainableEmbeddingBasis` runtime probe), so the trainable
`EmbeddingModelConfig` cases carry `Box<dyn TrainableEmbeddingBasis>` and upcast
to `Box<dyn EmbeddingProvider>` for the embed surface.

```rust
pub trait TrainableEmbeddingBasis: EmbeddingProvider {
    fn train_on_corpus(&mut self, texts: &[&str]);
    fn serialize_basis(&self) -> Vec<u8>;
    fn reconstruct_basis(&self, basis: &[u8])
        -> Result<Box<dyn EmbeddingProvider>, CorpusKitError>;
    // reconstruct_trainable_basis — Rust-only sibling that retains trainability
    // (the Swift `as?` cross-cast has no Rust equivalent); used by reindex /
    // first-ingest to rebuild a fresh trainable provider from the empty blob.
    fn reconstruct_trainable_basis(&self, basis: &[u8])
        -> Result<Box<dyn TrainableEmbeddingBasis>, CorpusKitError>;
    // Maintained counts (incremental counts table):
    fn add_to_counts(&mut self, text: &str);
    fn serialize_counts(&self) -> Vec<u8>;
    fn restore_counts(&mut self, bytes: &[u8]) -> Result<(), CorpusKitError>;
    fn counts_vocabulary_size(&self) -> usize;
    // Counts-path retrain (SPEC B-22); both default to false:
    fn finalize_from_counts(&mut self) -> bool;
    fn counts_delta_fold_safe(&self) -> bool;
}

// On EmbeddingModelConfig:
pub fn is_trainable(&self) -> bool;
pub fn reconstruct(&self, basis: &[u8]) -> Result<Box<dyn EmbeddingProvider>, CorpusKitError>;
```

### `CorpusEnsemble.defaultEnsemble()` / `default_ensemble()`: default fingerprint provider

The default factory returns one random-indexing provider in both ports.
Each call constructs fresh provider state for its estate. The Corpus
lifecycle trains and persists that state on ingest or reindex.

The optional record-vector families are outside the default factory result.
Their earlier contracts are retained in this document for source interpretation.
[The retirement ledger](../decisions/DECISION_RETIRED_TECHNIQUES_LEDGER.md)
records their disposition.

**Swift:**

```swift
public enum CorpusEnsemble {
    public static func defaultEnsemble() -> [EmbeddingModel]
}
```

**Rust:**

```rust
pub fn default_ensemble() -> Vec<EmbeddingModelConfig>;
```

### `CorpusProviderCountsStore`: base counts plus attached reference deltas (both ports)

The persisted **counts table**: each trainable provider's published additive
statistics base (RI context vectors; PPMI co-occurrence; LSA/NMF vocabulary +
document-count anchor). Sibling of
`BasisStore`; CorpusKit-core, depends only on PersistenceKit + SubstrateTypes,
never interprets the bytes on any runtime path (the owner upgrade operations below
are the one exception, parsing a retired stock frame; the provider owns the codec via the
`TrainableEmbeddingBasis` counts seam). One row per `(model_id, model_version)`,
keyed identically to the basis and vector rows. The two cheap integer columns
`doc_count` / `vocab_size` are independently maintained, durable growth-trigger
anchors. Between provider publications they intentionally describe the live
maintained state while `counts` remains the frozen published base blob.

Standalone `Corpus` retains the established lifecycle: restore the accumulator,
fold each newly written standalone index unit, and publish the blob at bounded
ingest/reindex boundaries. Attached `CorpusContentEngine` does not rewrite an
estate-scale counts blob for each queue burst. It atomically publishes small rows in
`corpus_provider_count_references`, keyed by provider generation and canonical
content identity, alongside the content checkpoint and the updated anchor
columns. A new identity advances the document anchor once. A changed digest
refreshes the same reference and may advance the nondecreasing vocabulary anchor
without incrementing documents; an identical digest is a no-op. Those rows
contain no text or token payload. Open restores the published base blob, resolves
each pending identity through the canonical content source, rebuilds the working
accumulator, and then restores the transactional anchor columns as the governor's
authority. A provider publication/retrain atomically replaces its base counts
and removes the reference rows that generation subsumed.

`CorpusContentEngine.maintainedVocabAnchor()` /
`CorpusContentEngine::maintained_vocab_anchor()` exposes the maximum durable,
nondecreasing vocabulary anchor across trainable slots: the in-process read the
autonomic governor's vocab-growth retrain trigger consumes (NeuronKit
`CorpusGrowthProbe`). Store-level `growthAnchor` reads the same transactional
anchor columns; it does not infer them from the frozen blob.

**Swift:**

```swift
public struct PersistedCounts: Sendable, Equatable {
    public let modelID: String
    public let modelVersion: String
    public let counts: Data          // opaque provider-serialized counts
    public let documentCount: Int    // growth anchor
    public let vocabSize: Int        // growth anchor
    public let updatedAt: Date
}
public struct CountsGrowthAnchor: Sendable, Equatable {
    public let documentCount: Int
    public let vocabSize: Int
}
public struct PersistedCountsReference: Sendable, Equatable {
    public let modelID: String
    public let modelVersion: String
    public let contentID: String
    public let revision: Int64
    public let digest: String
    public let updatedAt: Date
    public let flags: Int64                  // boolean bitmap, in memory only; the subsumed bit is carried by the ext marker {"kind":"subsumed"}, so the stored form is unchanged (init default 0)
    public let growthTermDigests: [String]   // sorted SHA-256 digests of terms absent from the published generation (init default []; init sorts)
    public static let flagSubsumed: Int64 = 1 << 0  // bit 0; bits 1-62 reserved, bit 63 never
    public var isSubsumed: Bool { get }      // flags & flagSubsumed != 0: content a training snapshot already included; delayed admission must not fold it again
}
// Source: Sources/CorpusKit/CorpusCountsUpgrade{Report,Observation,Classification,Reason,Action}.swift
// (types, one per file); store extension, CorpusProviderCountsStore+RetiredLegacyCounts.swift.
/// Owner upgrade report for retired-key counts rows (4.1.0). Observations are in key order.
public struct CorpusCountsUpgradeReport: Sendable, Equatable {
    public let observations: [CorpusCountsUpgradeObservation]
}
public struct CorpusCountsUpgradeObservation: Sendable, Equatable {
    public let modelID: String
    public let modelVersion: String
    public let magicHex: String              // lowercase hex of the first up to four counts bytes
    public let formatVersion: UInt8?         // the fifth counts byte; nil when the blob is shorter
    public let classification: CorpusCountsUpgradeClassification
    public let reason: CorpusCountsUpgradeReason
    public let action: CorpusCountsUpgradeAction
    public let referenceCount: Int           // raw count of exact-generation reference rows
    public let retiredBasisRowCount: Int     // retired-generation basis rows; reported only
}
public enum CorpusCountsUpgradeClassification: Sendable, Equatable {
    case ownedRetiredRI, ownedRetiredLSA, preserved, mixed
}
public enum CorpusCountsUpgradeAction: Sendable, Equatable {
    case wouldDelete, deleted, unchanged
}
public enum CorpusCountsUpgradeReason: Sendable, Equatable {
    case stockRetiredRI, stockRetiredLSA, currentGeneration, unsupportedIdentity,
         unsupportedFormat, sentinel, seedMismatch, identityMismatch, malformedFrame,
         referencesPresent
}
public actor CorpusProviderCountsStore {
    public static let schemaDeclaration: SchemaDeclaration
    // Counts-invalidation sentinel and predicate (both ports).
    // An upgrade step that writes invalidatedCountsSentinel invalidates stale
    // provider counts while preserving the doc_count / vocab_size growth anchors.
    // The retired-key owner entry writes no sentinel (S-150).
    // restoreCounts(into:) checks isInvalidatedCounts before any provider decode.
    public static let invalidatedCountsSentinel: Data
    public static func isInvalidatedCounts(_ bytes: Data) -> Bool
    public init(storage: any Storage)
    public func upsert(_ row: PersistedCounts) async throws
    public func upsert(_ row: PersistedCounts, into rowStore: any RowStore) async throws
    public func load(modelID: String, modelVersion: String) async throws -> PersistedCounts?
    public func growthAnchor(modelID: String, modelVersion: String) async throws -> CountsGrowthAnchor?
    public func upsertReference(_ row: PersistedCountsReference, into rowStore: any RowStore) async throws
    public func updateAnchors(modelID: String, modelVersion: String, documentCount: Int, vocabSize: Int, into rowStore: any RowStore) async throws -> Bool
    public func references(modelID: String, modelVersion: String) async throws -> [PersistedCountsReference]
    public func deleteReferences(modelID: String, modelVersion: String, into rowStore: any RowStore) async throws
    public func deleteAll() async throws
    // Owner upgrade operations (4.1.0). Inspection writes nothing. Deletion runs in one
    // serializable transaction and removes only owned, zero-reference retired rows.
    public func inspectRetiredLegacyCounts() async throws -> CorpusCountsUpgradeReport
    public func deleteRetiredLegacyCounts() async throws -> CorpusCountsUpgradeReport
    // Provider-aware persist and restore. These are the write and read paths
    // that route through the sentinel-preserving flush guard and the sentinel
    // intercept respectively.
    public func persistCounts(
        provider: any TrainableEmbeddingBasis,
        modelID: String,
        modelVersion: String,
        documentCount: Int,
        vocabSize: Int,
        updatedAt: Date,
        into rowStore: any RowStore,
        clearsInvalidation: Bool = false
    ) async throws
    @discardableResult
    public func restoreCounts(
        into provider: any TrainableEmbeddingBasis,
        modelID: String,
        modelVersion: String
    ) async throws -> Bool
}

// On Corpus:
public func maintainedVocabAnchor() -> Int
```

**Rust:**

```rust
pub struct PersistedCounts {
    pub model_id: String,
    pub model_version: String,
    pub counts: Vec<u8>,
    pub document_count: usize,
    pub vocab_size: usize,
    pub updated_at_millis: i64,
}
pub struct CountsGrowthAnchor { pub document_count: usize, pub vocab_size: usize }
pub struct PersistedCountsReference {
    pub model_id: String,
    pub model_version: String,
    pub content_id: String,
    pub revision: i64,
    pub digest: String,
    pub updated_at_millis: i64,
    pub flags: i64,                         // boolean bitmap, in memory only; the subsumed bit is carried by the ext marker {"kind":"subsumed"}, so the stored form is unchanged
    pub growth_term_digests: Vec<String>,   // sorted SHA-256 digests of novel terms accumulated since the published generation
}
impl PersistedCountsReference {
    pub const FLAG_SUBSUMED: i64 = 1 << 0;  // bit 0; bits 1-62 reserved, bit 63 never
    pub fn is_subsumed(&self) -> bool;      // flags & FLAG_SUBSUMED != 0: content a training snapshot already included; delayed admission must not fold it again
}
// Source: rust/src/counts_upgrade/ (report and observation types, corpus_counts_upgrade_{report,observation}.rs;
// enums, corpus_counts_upgrade_{classification,reason,action}.rs; upgrade run and scan, run.rs, scan.rs);
// store methods, rust/src/corpus_provider_counts_store/retired_legacy_counts.rs, lines 7-15.
/// Owner upgrade report for retired-key counts rows (4.1.0). Observations are in key order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorpusCountsUpgradeReport { pub observations: Vec<CorpusCountsUpgradeObservation> }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorpusCountsUpgradeObservation {
    pub model_id: String,
    pub model_version: String,
    pub magic_hex: String,                  // lowercase hex of the first up to four counts bytes
    pub format_version: Option<u8>,         // the fifth counts byte; None when the blob is shorter
    pub classification: CorpusCountsUpgradeClassification,
    pub reason: CorpusCountsUpgradeReason,
    pub action: CorpusCountsUpgradeAction,
    pub reference_count: usize,             // raw count of exact-generation reference rows
    pub retired_basis_row_count: usize,     // retired-generation basis rows; reported only
}
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CorpusCountsUpgradeClassification { OwnedRetiredRI, OwnedRetiredLSA, Preserved, Mixed }
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CorpusCountsUpgradeAction { WouldDelete, Deleted, Unchanged }
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CorpusCountsUpgradeReason {
    StockRetiredRI, StockRetiredLSA, CurrentGeneration, UnsupportedIdentity,
    UnsupportedFormat, Sentinel, SeedMismatch, IdentityMismatch, MalformedFrame,
    ReferencesPresent,
}
impl CorpusProviderCountsStore {
    pub fn schema_declaration() -> SchemaDeclaration;
    pub fn new(storage: Arc<dyn Storage>) -> Self;
    pub fn upsert(&self, row: &PersistedCounts) -> CorpusKitResult<()>;
    pub fn upsert_into(&self, row: &PersistedCounts, row_store: &Arc<dyn RowStore>) -> CorpusKitResult<()>;
    pub fn load(&self, model_id: &str, model_version: &str) -> CorpusKitResult<Option<PersistedCounts>>;
    pub fn growth_anchor(&self, model_id: &str, model_version: &str) -> CorpusKitResult<Option<CountsGrowthAnchor>>;
    pub fn upsert_reference_into(&self, row: &PersistedCountsReference, row_store: &Arc<dyn RowStore>) -> CorpusKitResult<()>;
    pub fn update_anchors_into(&self, model_id: &str, model_version: &str, document_count: usize, vocab_size: usize, row_store: &Arc<dyn RowStore>) -> CorpusKitResult<bool>;
    pub fn references(&self, model_id: &str, model_version: &str) -> CorpusKitResult<Vec<PersistedCountsReference>>;
    pub fn delete_references_into(&self, model_id: &str, model_version: &str, row_store: &Arc<dyn RowStore>) -> CorpusKitResult<()>;
    pub fn delete_all(&self) -> CorpusKitResult<()>;
    // Owner upgrade operations (4.1.0). Inspection writes nothing. Deletion runs in one
    // serializable transaction and removes only owned, zero-reference retired rows.
    pub fn inspect_retired_legacy_counts(&self) -> CorpusKitResult<CorpusCountsUpgradeReport>;
    pub fn delete_retired_legacy_counts(&self) -> CorpusKitResult<CorpusCountsUpgradeReport>;
}

// Module-level: counts-invalidation sentinel and predicate (both ports).
// An upgrade step that writes INVALIDATED_COUNTS_SENTINEL invalidates stale
// provider counts while preserving the doc_count / vocab_size growth anchors.
// The retired-key owner entry writes no sentinel (S-150).
// restore_counts_into checks is_invalidated_counts before any provider decode.
pub const INVALIDATED_COUNTS_SENTINEL: &[u8] = &[];
pub fn is_invalidated_counts(bytes: &[u8]) -> bool;

// Provider-aware persist and restore. persist_counts_into includes the
// sentinel-preserving flush guard; restore_counts_into includes the sentinel
// intercept before the v4 term-row branch.
pub fn persist_counts_into(
    &self,
    provider: &dyn TrainableEmbeddingBasis,
    model_id: &str,
    model_version: &str,
    document_count: usize,
    vocab_size: usize,
    updated_at_millis: i64,
    row_store: &Arc<dyn RowStore>,
    clears_invalidation: bool,
) -> CorpusKitResult<()>;
pub fn restore_counts_into(
    &self,
    provider: &mut dyn TrainableEmbeddingBasis,
    model_id: &str,
    model_version: &str,
) -> CorpusKitResult<bool>;

// On Corpus:
pub fn maintained_vocab_anchor(&self) -> CorpusKitResult<usize>;
```

The Rust counts row's `updated_at` (`updated_at_millis`, the caller's `now_millis` unconverted) is epoch milliseconds, and a row an earlier build wrote in seconds is rebuildable derived state, not converted, with no migration.

**Counts-invalidation sentinel.** `INVALIDATED_COUNTS_SENTINEL` / `invalidatedCountsSentinel` and `is_invalidated_counts` / `isInvalidatedCounts(_:)` are defined at module level in `corpus_provider_counts_store` (Rust) and as public statics on `CorpusProviderCountsStore` (Swift). The sentinel is an empty byte slice / empty `Data`. `restore_counts_into` / `restoreCounts(into:)` checks the predicate before the v4 term-row branch and before any provider decode, returning `Ok(false)` / `false` for a sentinel blob. A non-empty but undecodable blob propagates `DecodingFailure` / throws. `persist_counts_into` / `persistCounts(provider:into:)` includes a sentinel-preserving flush guard keyed on the write path: when the stored row carries the sentinel and the caller passes `clearsInvalidation` / `clears_invalidation` as `false`, the flush is skipped whatever the accumulator holds, so the sentinel stays on disk and the caller's reindex-path guard can fire. Only a full-corpus retrain passes `true` and may replace the sentinel. The Swift parameter defaults to `false`; the Rust parameter is mandatory, so a call site cannot acquire the right to clear the sentinel by omission.

**Restore miss (S-158, internal helpers, no public surface).** `restoreCounts(into:)` / `restore_counts_into` return `false` in exactly three cases: no counts row under the key, the sentinel, or a counts frame with the same magic and another codec version than the provider writes. One internal predicate decides them before any decode, and the content engine's counts-path guard asks the same predicate without decoding: Swift `func restoreMisses(modelID:modelVersion:currentFrame:) async throws -> Bool` (internal) and Rust `pub(crate) fn restore_misses(&self, model_id, model_version, current_frame: &[u8]) -> CorpusKitResult<bool>`, where `currentFrame` is the `serializeCounts()` header of an instance reconstructed from the slot's factory basis blob. The owed check reads presence only, through Swift internal `hasCountsRow(modelID:modelVersion:)` / Rust `pub(crate) has_counts_row`: a query projected to the `model_id` column with limit 1 that never loads the `counts` payload, so it does not see the sentinel or a stale frame. Neither helper writes; no marker records a miss (SPEC B-14, B-22, B-25).

### Owner upgrade operations: retired-key counts (4.1.0, both ports)

`CorpusProviderCountsStore` carries two owner operations for the upgrade's counts
step. Restore loads only by the exact current key, so the retired
`random-indexing-v1@1.0.0` and `lsa-v1@1.0.0` rows are the only rows the operations can
delete (SPEC B-14; S-150, S-155).
No production caller invokes them in this version. The `mootx01 upgrade` adoption is a
later change, and this version does not claim that the migration has run.

Behaviour (the SPEC is the contract):

- **Inspection** writes nothing. It returns one observation per raw counts row, whatever
  its key, in UTF-8 key order of `(modelID, modelVersion)`. The raw exact-generation
  reference count and the retired basis row count are reported for every row, preserved
  rows included. An inspection result is not authority to delete. The isolation differs by
  port: Swift `inspectRetiredLegacyCounts` reads the three tables directly from the storage
  row store without a transaction, so its result is a diagnostic and not an atomic snapshot;
  Rust `inspect_retired_legacy_counts` runs in one Serializable transaction (on SQLite, the
  writer lock). Neither writes data.
- **Deletion** runs in one serializable transaction. It re-reads every counts row and
  reclassifies each retired-key candidate inside that transaction, counts the candidate's
  exact-generation reference rows there (every reference row, including rows whose fields
  do not decode), and deletes only a candidate with no references, by the exact two-column
  key `(model_id, model_version)`. The affected count must be one and absence is verified.
  A failure of the read, delete, verify or commit rolls back the whole transaction.
- A candidate with one or more reference rows stays, classified `mixed` with reason
  `referencesPresent`, and reports its reference count. Reference rows are never deleted.
- A repeated delete on an absent row changes nothing and reports no observation for that
  removed key; every other row is still reported.
- A missing required table (`corpus_provider_counts`, `corpus_provider_count_references`,
  `corpus_provider_basis`), a failure of the operation's own read, delete, verify or commit,
  a counts row whose `model_id` or `model_version` is not TEXT, or a counts value that is not
  a BLOB, is fatal: `CorpusKitError.storeUnavailable(String)` in Swift and
  `CorpusKitError::StoreUnavailable(String)` in Rust, with the message naming the phase and
  the key. A projected read that cannot return every counts row is fatal as well. A BLOB that
  is not a valid frame is not an error: it is preserved and reported with its reason.
  Unowned and mixed outcomes are report values, never errors. Known wrapping difference, not
  corrected by this version: Swift's delete wraps any error from its transaction, including a
  body error, in the phase `transaction begin/commit`; Rust labels body errors with their own
  phase.

Ownership is decided by the private frozen validator only. It is not a runtime compatibility
decoder, a fallback, or a provider path. The stock frame is the four magic bytes `RICT` or
`LSAC`, then one codec-version byte `0x01`, with no trailing bytes. A key, a magic prefix or
an embedded string alone never establishes ownership, and byte-identical custom data cannot
be told apart from a stock row. The operations therefore never claim that every row under a
stock key is owned. Positive fixtures are synthetic: they were generated from the source
grammar of the stable v1.0.40 writers at `06574f2c377ef384cf814bb99286abd70dc860cd`, which is
the validation authority, and they are not a record of customer execution or stock training.
The historical binary was not run.

Reason and classification. The shared vectors (`Tests/SharedVectors/retired_counts_upgrade_vectors.json`)
pin the reason for each input; where more than one reason could apply, the vectors fix the order.

| Reason (Swift / Rust) | Classification | Meaning |
|---|---|---|
| `stockRetiredRI` / `StockRetiredRI` | `ownedRetiredRI` | complete stock frame under `random-indexing-v1@1.0.0`, identity and seed exact |
| `stockRetiredLSA` / `StockRetiredLSA` | `ownedRetiredLSA` | complete stock frame under `lsa-v1@1.0.0`, identity and seed exact |
| `referencesPresent` / `ReferencesPresent` | `mixed` | owned shape with one or more exact-generation reference rows; kept |
| `currentGeneration` / `CurrentGeneration` | `preserved` | a current-generation key (for example `@1.1.0`) |
| `unsupportedIdentity` / `UnsupportedIdentity` | `preserved` | neither a retired stock key nor current, including PPMI and NMF rows |
| `unsupportedFormat` / `UnsupportedFormat` | `preserved` | a retired key whose magic or codec-version byte is not a stock pair |
| `sentinel` / `Sentinel` | `preserved` | the empty-bytes sentinel |
| `seedMismatch` / `SeedMismatch` | `preserved` | stock shape with a non-stock seed |
| `identityMismatch` / `IdentityMismatch` | `preserved` | embedded identity differs from the key |
| `malformedFrame` / `MalformedFrame` | `preserved` | truncated, out-of-bounds, non-UTF-8, unordered, non-finite, non-dense or trailing-byte frame |

The action is `wouldDelete` (inspection) or `deleted` (delete) for an owned row with no
references, and `unchanged` for every other row. A valid zero-term stock frame is eligible.

Outcomes at the CLI boundary:

| Row | Inspect | Delete |
|---|---|---|
| owned random-indexing row, no references | `ownedRetiredRI`, `stockRetiredRI`, `wouldDelete` | `ownedRetiredRI`, `stockRetiredRI`, `deleted`; row absent afterwards |
| owned LSA row, two references | `mixed`, `referencesPresent`, `unchanged`, `referenceCount` 2 | the same; row and both references kept |
| PPMI or NMF row | `preserved`, `unsupportedIdentity`, `unchanged` | the same |
| current `@1.1.0` row | `preserved`, `currentGeneration`, `unchanged` | the same |
| key already absent | no observation for that key; other rows still reported | no observation for that key (no-op); other rows still reported |

Mutation boundary. The operations never touch reference rows, the v4 term payload, dictionary
or vocabulary data, vector rows, coverage, the queue, the manifest, the schema, canonical
content, or the metadata, extension and anchor columns of surviving rows. Basis rows are
counted, never parsed or deleted. They write no sentinel, schedule no retrain and touch no
reindex latch. The existing `references()` read is not the deletion gate; the gate is the
count taken inside the deletion transaction.

### `TrainingPathDecision` / `CorpusPathReason`: retrain counts-path decision seam (both ports)

Declared at module level in `CorpusKit` core alongside `CorpusContentEngine`.
Records the outcome of each trainable-slot training attempt during the most
recent `trainTrainableSlots` pass. Surfaced through the
`_trainingPathDecision(for:)` accessor on `CorpusContentEngine` and `Corpus` (Rust `training_path_decisions()`): a **test
seam**, not for production use. Non-forced calls that skip a slot return `nil`
for it; the attached engine skips only an established slot (digest set, basis
row present) whose counts restore does not miss, and records `noCountsRow` and
retrains an established slot whose restore misses (SPEC B-22, S-158). Both types conform to `Equatable` so conformance
suites can assert on the decision value directly without inspecting derived
outputs (SPEC C-15).

**Swift:**

```swift
public enum TrainingPathDecision: Equatable, Sendable {
    /// Counts path: full restore with an empty pending delta — zero bodies paged.
    case countsRestore
    /// Counts path: `folded` non-subsumed pending references were delta-folded
    /// into the restored counts; `folded` bodies were paged from the source.
    case countsDeltaFold(folded: Int)
    /// Corpus path taken; `reason` names the guard-chain step that failed.
    case corpus(CorpusPathReason)
}

public enum CorpusPathReason: Equatable, Sendable {
    /// No persisted basis row exists for this provider key, or the slot is
    /// untrained — a from-scratch training on the corpus path, forced or not.
    case firstTrain
    /// Restore miss on an established basis: the counts row for this provider
    /// key is absent, holds the empty invalidation sentinel, or carries a
    /// counts frame of another codec version. The counts cannot be restored,
    /// so the slot retrains from the corpus, forced or not.
    case noCountsRow
    /// `finalizeFromCounts()` returned false (LSA, NMF).
    case notCountsCapable
    /// Non-empty pending delta and `countsDeltaFoldSafe == false` (attached RI:
    /// a real pending delta exists and is the operative reason).
    case deltaNotFoldSafe
    /// The provider's accumulation is order-sensitive and the maintained counts'
    /// fold-order provenance cannot be proven equal to the canonical training order
    /// (standalone RI: live counts fold in ingest-arrival order; from-scratch trains
    /// in active-chunk order).
    case foldOrderProvenanceUnknown
    /// `PersistedBasis.trainedChunkCount` + pending-ref count ≠ active-ID count.
    case populationMismatch
    /// A non-subsumed pending reference's `contentID` resolved to nil from source.
    case pendingUnresolvable
}

// On CorpusContentEngine and on the 1.0 `Corpus` actor — test seam, not for
// production use:
public func _trainingPathDecision(for modelID: String) -> TrainingPathDecision?
```

**Rust:** equivalent `TrainingPathDecision` and `CorpusPathReason` enums in
`corpus_kit` core, including `FoldOrderProvenanceUnknown`. The seam is a
whole-map snapshot rather than a per-model lookup:
`pub fn training_path_decisions(&self) -> BTreeMap<String, TrainingPathDecision>`
on both `CorpusContentEngine` and `Corpus` (a clone of the decisions the most
recent training pass recorded, keyed by modelID; a caller looks up one modelID
in the returned map). The attached engine records the same reasons in the same
guard order as Swift: `FirstTrain` for an untrained slot or an absent basis row
(also the default label of a corpus-path job whose counts-path attempt failed
with an error), then `NoCountsRow` for a restore miss, before
`NotCountsCapable` and `DeltaNotFoldSafe`. Both ports record
`deltaNotFoldSafe` / `DeltaNotFoldSafe` only with a non-empty pending delta.

> **Standalone vs attached RI:** `deltaNotFoldSafe` is recorded when attached RI
> has a non-empty pending delta (`countsDeltaFoldSafe == false` and the pending set
> is non-empty: a real pending delta IS the operative reason). `foldOrderProvenanceUnknown`
> is recorded for standalone RI: no pending-reference tracking exists there; the
> maintained accumulator folds in ingest-arrival order while a from-scratch train
> uses active-chunk order, and the two cannot be proven equal for a
> float-order-sensitive provider (SPEC B-22 guard 4).

### `Chunker`, `HybridRecall`, `CorpusKitSync`

Stateless namespaces (Swift `enum` / Rust free functions or unit
struct). Their members are documented in § 3.

> **Consumed surface (note):** measured against the other packages in
> `packages/{kits,libs}` and `apps/` (excluding `.build/` and
> CorpusKit's own tree), no CorpusKit public type is referenced at the
> source level outside its own test target today. The two apparent
> matches (`Tokenizer` in EideticLib, `HybridRecall` in NeuronKit)
> are both false positives: EideticLib defines its own unrelated
> `Tokenizer` enum, and NeuronKit defines its own `HybridRecallEngine`.
> Runtime consumers
> (GeniusLocusKit composition) reach CorpusKit through the estate
> handle, not by importing these types directly. The full surface is
> therefore documented at one tier.

## § 3: Public functions

### `Chunker.chunk`

Standalone compatibility surface only. Sentence-aware chunking with overlap
(SPEC § 5, B-1). It is not constructed or called by GLK. Sentence
segmentation is delegated to `EideticLib.sentences` (Swift) /
`eidetic_lib::segmenter::sentences` (Rust), which centralizes the FDC
encoder mandate's segmentation stage. Time enters through explicit caller
`now: Date` (Swift, no default) / `now_millis` (Rust) and the supplied generator.
Swift converts `now` to epoch milliseconds; Rust accepts epoch milliseconds in
`now_millis`. Both chunk paths clamp negative caller instants to 0 and neither
reads the clock. Every chunk stamp uses the logical carry rule in SPEC I-26. Both functions throw
`CorpusKitError.counterExhausted` (Swift `throws`; Rust returns
`Err(CounterExhausted)`) at the true top, leaving the caller's generator
unchanged. Neither traps. `hlcGenerator` / `hlc_generator` is caller-owned, not
coordinated with the estate chunk sequence, and must not fill the `chunks` table of
an estate that Corpus also writes. Estate Corpus paths use the internal shared
chunk clock instead.

**Swift:**

```swift
public enum Chunker {
    public static func chunk(text: String, sourceID: String,
        configuration: ChunkerConfiguration = ChunkerConfiguration(),
        now: Date, hlcGenerator: inout HLCGenerator) throws -> [Chunk]
}
```

**Rust:**

```rust
pub fn chunk(text: &str, source_id: &str, config: ChunkerConfiguration,
             hlc_generator: &mut HLCGenerator, now_millis: i64)
    -> CorpusKitResult<Vec<Chunk>>;
pub fn chunk_with_default_hlc(text: &str, source_id: &str,
             config: ChunkerConfiguration, now_millis: i64)
    -> CorpusKitResult<Vec<Chunk>>;
```

Rust `chunk_with_default_hlc` returns `CorpusKitResult`, as `chunk` does, and
creates a fresh generator per call. It is for a caller that owns a whole sequence (a chunk
preview or test), never for a path persisting `chunks.hlc` into an estate;
Corpus does not call it. Swift `Corpus.ingest(_:sourceID:now:)` now uses its
caller `now` to stamp the chunks.

### Internal estate clock contract (S-167; SPEC I-26)

No public clock type is added. SPEC I-26 applies SUBSTRATETYPES_SPEC I-28, as
interpreted by S-167, to chunks and encode/import queue submissions, not to the
estate audit log. The registry and both clocks are internal implementation types.

Both ports hold one internal node-1 chunk generator per estate Storage instance,
following I-24's instance-not-path identity rule (Swift class-instance Storage;
Rust `Arc<dyn Storage>`). Every legacy `Corpus` over that instance shares it across
ingest, `ingestBatch` / `ingest_batch`, serial import, sharded import and queue
drains, including concurrent callers. The clock lives as long as the Storage
instance, so reopening a `Corpus` over that instance does not reset it.
`CorpusContentEngine` writes no chunk rows and does not use the chunk clock;
legacy `Corpus` paths write chunks through `BundleStore`.

Scope (S-187, S-188). The chunk clock applies to the standalone passage
compatibility surface (§ 2: `Chunk`, `Chunker`, `BundleStore`), the only place
the `chunks` table lives. GeniusLocusKit estates have no `chunks` table: their
shared-content retirement drops it. The retired layout is kit `"CorpusKit"` version 4;
BundleStore never upgrades it or recreates `chunks` there. Its public declaration
has only the base step `0 → 5`. Opening a stored version 1 through 4 refuses it
with `storeUnavailable` / `StoreUnavailable` and directs the caller to `mootx01 upgrade`.
Plain migration of v3 is also refused. For a standalone v3 bundle with `chunks`,
`Corpus.migrate` uses BundleStore’s private `3 → 5` step. It adds the three
columns with zero defaults, rebuilds the table without those defaults, replaces
`idx_chunks_hlc` and fills the stamps using the derivation below. The schema
change and fill commit together, even when there are no rows to fill.
Every chunk write is stamped at the write's instant: `Corpus.ingest`,
`ingestBatch` and the imports pass the caller's `now`, a queued write passes the
instant it was given, and `BundleStore.insert` stamps `created_at` with it. A document's own date never
enters `chunks.hlc`. Archival imports pass the import instant as `now`.

**Backfill derivation (R-322 items 2 and 3).** For a version-3 row whose packed `hlc` is `h` (the u64 bit pattern; SQLite stores it as the signed INTEGER of the same bits) and whose `created_at` is `c` (epoch milliseconds, decoded through the typed timestamp read, never parsed in SQL), at the upgrade's instant `now` (epoch milliseconds, passed in): `logical_count = (h >> 40) & 0xFFFF`; `node_id` is the top byte of `h` sign-extended from 8 bits; with `p = h & (2^40 - 1)`, `physical_time` is the candidate `p + k*2^40` (k any integer) nearest `c`, the lower one on an exact tie, and then the smaller of that and `now`. Logical count and node are exact for every row the chunk clock stamped. No derived stamp is later than the upgrade's instant, so the chunk seed is never pushed into the future. A capped row's columns no longer match its packed `hlc`; that is allowed, because no paging or seed read uses the packed value. The pure derivation is `BundleStore.deriveChunkHLC(packed:createdAt:now:)` in Swift and `BundleStore::derive_chunk_hlc(packed, created_at_millis, now_millis)` in Rust. The cross-port vectors are `packages/kits/CorpusKit/Tests/SharedVectors/chunk_hlc_backfill_vectors_v1.json`, read by the twin tests `chunkHLCBackfillMatchesSharedVectors` / `chunk_hlc_backfill_matches_shared_vectors`.

At Corpus open, without holding a clock or registry lock, read a projection of
the `physical_time` and `logical_count` columns only (never the packed `hlc`)
and choose the seed with `selectChunkSeed` (Rust `select_chunk_seed`), a pure
function over the persisted rows' `(physical, logical)` pairs. The node is
ignored. The selection runs once per Storage instance, at first open; the first
seed installation wins. The standalone `Corpus` open feeds the same columns of its
`corpus_erasures` rows into the same selection, so the seed is never below a held
erasure stamp (SPEC § 13.1, clock floor). A clock raise that lands while the chunk
clock is still unseeded is remembered as a floor (the greater of any earlier floor
and the new one), and the seed installed is the greater of the selected seed and that
floor, so a raise is never lost to a later seed (SPEC § 13.1). The rule has two steps:

1. **Sanitise.** The projection reads a row only when both columns hold integers
   and the logical count fits a signed 32-bit integer (`Int32`); a row with a
   non-integer value (NULL or text) in either column, or a logical count outside
   `Int32`, contributes nothing to the seed, in both ports' `latestHLC` /
   `latest_hlc`. Of the rows read, drop a row whose physical value is negative and
   clamp a negative logical count to 0; there is no upper clamp inside `Int32`. No
   remaining row means no seed (an empty estate); installing that result still
   completes initialisation.
2. **Greatest stamp.** The seed is the greatest remaining `(physical, logical)`
   pair, compared lexicographically at full width. The columns hold the whole
   instant, so the chronologically latest row is the seed whatever the spread of
   the stored instants.

An unseeded chunk clock refuses to stamp with
`CorpusKitError.invalidConfiguration` (Swift) /
`CorpusKitError::InvalidConfiguration` (Rust).

An empty estate uses the default fresh generator (physical 0, logical 0). Its
first send at a clamped zero instant yields `(0, 1, 1)`, and the next at zero
yields `(0, 2, 1)`; a first positive instant yields logical 0.

Seeding never fails, and the first stamp is taken as given. The seed installs
the node-1 generator exactly as selected: `HLCGenerator(nodeID: 1, lastPhysical:
physical, lastLogical: logical)`. A chunk stamp is `send(now)` at the caller
instant, clamped to 0 when negative in both ports' chunk paths. The packed
`chunks.hlc` column is filled from the same stamp (`HLC.packed`: 8 node bits, 16
logical bits and the low 40 physical bits) for de-duplication only. No ordering,
paging or seed read uses it.

Uniqueness contract. Chunk stamps are unique across sequential Storage-instance
lifetimes, at a constant or repeated caller instant, because the seed is the
largest full-width stamp persisted and the next stamp is strictly greater than it.
When the caller instant is not after the seed's physical time, the stamp keeps the
seed's physical time and takes the seed's logical count plus one; when it is after,
the stamp takes the caller instant with logical count 0. A carry past logical
65535 moves to `(physical + 1, 0)`, which is also strictly greater. Without a
logical carry a stamp's physical time is never greater than the larger of the
caller instant and the largest stored physical time, so a first stamp at an instant
far before the stored rows keeps the stored physical time and is not moved into the
future. Each logical carry moves the physical time forward by one millisecond: a
seed at logical count 65535, or any stored count above it, carries on the first
send when the caller instant is at or before the seed's physical time (a seed at
`(1000, 65535)` and a caller instant of 1000 stamp `(1001, 0)`), and a call that
stamps many chunks at one instant carries once per 65536 stamps, so the physical
time of a stamp can exceed that larger instant by the number of carries the call
needed. No bound on the persisted span, or on the distance between a first stamp
and the stored rows, is imposed.

Archival imports should pass the import instant, not the document date, as `now`,
so that `created_at` and the chunk's HLC record when the chunk was written.
`Tests/SharedVectors/chunk_clock_vectors.json` (schema `chunk_clock_vectors_v2`)
defines the chunk seed-selection and carry vectors, and the refusal case that
`expected_refusal` names; it contains no queue-clock vectors.

Recorded limits:
- Two Storage instances live at the same time over one file are not coordinated;
  a decorator wrapping the same database is a separate instance. A later instance
  opened after the earlier instance is gone reseeds from persisted rows by the
  seed rule above, within the uniqueness contract above. Two processes live at
  once over one estate hold separate Storage instances, so separate chunk and
  queue clocks; their stamps are outside this sequence's uniqueness guarantee.
- Direct public `BundleStore.insert` callers own the `Chunk.hlc` values they pass;
  the full-width columns are written from those same values.
- Rows arriving through `CorpusKitSync` from other replicas are outside this
  local sequence's uniqueness guarantee. They are written once, through
  `CorpusInboundSyncStorage` (SPEC § 13.4), and keep the stamps they carry.

Both ports also hold one separate internal node-1 queue generator per estate
Storage instance. `Corpus` and `CorpusContentEngine` share it on `encode`; Corpus
also uses it on `import`. Queue stamps are plain `send(now)` results: no 65535
carry and no explicit clamp at 0. The queue clock sends the caller instant as
given; a regressing instant keeps the generator's physical time, because an HLC
send never runs backwards. QueueKit stores `submittedAt` / `submitted_at` at full
width in `physical_time`, `logical_count` and `node_id` columns. The queue clock
survives `dropIngestQueue` / `drop_ingest_queue` and remount in both ports.
The engine derives its work instant from the job's submission stamp,
`submittedAt.physicalTime` / `submitted_at.physical_time`. For a non-negative
write instant it equals the write instant while no earlier submission on
the estate's queue clock carried a later instant; otherwise it is the later
instant. A fresh clock starts at physical 0, so a negative write instant
yields physical 0; one opener's enqueues at write instants 1000 then 999 both stamp physical 1000,
and interleaved openers on the same Storage instance can do the same. The queue
clock sends the caller instant as given, with no explicit clamp. This is
deterministic for a given call order. Two instants, both derived from submission stamps,
date the drain's writes, and neither files a vector (a vector is filed at its record's
`filedAt`, SPEC B-9). The per-job work instant (that job's submission physical time) dates the job's
index-state and feed-cursor checkpoints and the clearing of a removed or replaced record's
derived state, in both ports. The batch instant (the greatest submission physical time of the
claimed batch; 0 for an empty batch) dates training, claim registration, every coverage write,
the counts commit and the young-basis settle, in both ports. Claims are registered once before
per-job preparation; registration refreshes `claimed_at` even for existing desired claims. A Rust
mid-batch remove flushes earlier upserts' coverage at the batch instant, just like the final
flush; the remove's own derived-state clearing still takes its per-job instant. Direct-index
and reindex claim registration retain their caller's write instant. Basis rows are dated by
the training that produces them, including a reindex's basis row, which is written later, at publish.

The young-basis settle runs the reindex pass with its staged publication (SPEC B-30), in both
ports, for the slots that are young and grown only (a trained chunk count below
`perDocAutoRetrainStableChunkThreshold` and an indexed corpus larger than the basis was trained on;
a stable, untrained or not-grown slot keeps its basis and serving generation). It selects them before
the gate and again once it holds it. Before its pass it ends the building shadows of the other
trainable models; it then finds and resumes the selected models' building shadows, retrains forced,
re-embeds every indexed content ID, publishes, and ends the shadows it did not publish. The re-embed
writes every slot for a record behind its source; for a current record it skips an unselected trained
slot only if the record's coverage row for that slot holds the slot's current basis digest, else it
writes that slot with its serving basis; a model whose shadow the settle just ended is written for
every record. The new basis rows commit in the publish transaction that makes the shadow the serving
generation, and the superseded generation is left pending reclaim; the counts and references commit
at training. A settle killed before the publish leaves the old basis and the old vectors serving and
the growth still owed, so the next settle redoes it. A settle that finds another reindex pass running on the engine does not
retrain and leaves the growth owed. On a passage engine (a standalone index unit other than whole content)
the re-embed prepares every indexed content ID again, forced, at the
settle's instant (the batch instant in a drain, the caller's write instant on the direct-index and
apply-change paths), and advances each record's index checkpoint at that instant; an indexed ID
its source no longer answers has its derived state cleared. Claims follow the desired-claim rule
every writer follows (SPEC I-21; S-505), so a released lane-1 claim stays released and no lane-1 float row is
written. Both ports.

The chunk and queue clock locks are leaf locks: neither acquires anything while
held. A caller may hold its own queue-state lock while taking a clock lock. The
chunk and queue clock locks are never held together. Chunking/splitting never
runs under a clock lock; the chunk lock covers one allocation of N stamps.

Recorded queue limit: the queue clock is unseeded across Storage-instance
lifetimes, whether a process restart or a reopen through a new Storage instance.
QueueKit has no per-stream maximum-submittedAt read. Equal stamps at an equal
caller instant across those lifetimes affect claim order only, not job identity.
The remedy belongs to QueueKit, outside this kit; there is no queue-stamp
uniqueness guarantee across Storage-instance lifetimes.

Every chunk-clock stamp and every stamp taken by public `Chunker.chunk` / Rust
`chunk` calls `send(now)`; if logical is negative or exceeds 65535, re-base the
generator to `(physical + 1, 0)` and return that stamp. `send` never wraps (at
logical `Int32.max` it carries to `(physical + 1, 0)` itself), so a negative logical
count comes only from a caller-owned generator built with one. This logical carry is
deterministic and does not sleep or wait for the wall clock. The carry needs
physical time past `Int64.max` only when the stamp's physical value is already
`Int64.max` and its logical count lies outside `[0, 65535]`. That send refuses, and
so does a `send` at the generator's own top `(Int64.max, Int32.max)`; no other
send does:

- Every chunk-clock caller refuses alike: estate writes (Corpus ingest,
  `ingestBatch` / `ingest_batch`, serial and sharded imports and queue drains) and
  the public caller-owned-generator `Chunker.chunk` / Rust `chunk`. The error is
  `CorpusKitError.counterExhausted` (Swift) / `CorpusKitError::CounterExhausted`
  (Rust). Copy-and-commit is per chunk-clock allocation: refusal leaves the
  generator unchanged from immediately before that allocation and commits none of
  that allocation's stamps. This is not whole-batch rollback. Earlier successful
  allocations may have advanced the generator; direct batch ingest and serial
  import retain bundles and keyword postings from earlier committed windows.
  Sharded import allocates all items' stamps before any estate bundle/postings
  write, so refusal during that stamping phase imports no bundles or postings;
  earlier successful in-memory allocations need not be rolled back.
  Swift `Chunker.chunk` throws it; Rust `chunk` returns it as `Err`. Neither traps.
- The refusal is permanent for the stored data. The seed is the largest stored
  stamp, so a retry, or a new Storage instance over the same rows, refuses again.
  No queue retries it (§ 11).
- It is the only refusal of a seeded chunk clock (the queue clock refuses with it
  too, below). No seed or caller-instant bound
  refuses: a far-future caller instant stamps at its own physical time.

The chunk clock's typed errors are therefore: unseeded stamping,
`invalidConfiguration` / `InvalidConfiguration`; and the true top,
`counterExhausted` / `CounterExhausted`, which is permanent and is never reported
as `storeUnavailable`. An unreachable store stays `storeUnavailable` /
`StoreUnavailable`. In Rust only, a poisoned clock or clock-registry lock is also
`StoreUnavailable`. The queue clock does not use the chunk carry rule; it refuses
with `counterExhausted` / `CounterExhausted` only at the generator's top, unchanged,
and the encode/import enqueue verbs pass that up.

Both ports stamp the chunk clock through one seam: Swift `sendPackedHLC(_:now:)`
(`SendPackedHLC.swift`) and Rust `send_packed_hlc(generator, now)`
(`estate_clock/send_packed_hlc.rs`). The seam is the only place a chunk stamp can be refused. It
and the queue clock stamp through Swift `sendHLC(_:now:)` (`SendHLC.swift`) / Rust
`send_hlc` (`send_hlc.rs`), which passes `HLCError.counterExhausted` up as
`counterExhausted` / `CounterExhausted` (R-295 item 5).

Sharded import assigns stamps in its single-writer phase in item order using
each item's caller instant. Workers only split text outside the clock lock;
persisted stamps do not depend on task/thread scheduling. Serial and sharded
import of the same items over the same seed assign identical stamps.

The reindex latch remains a separate sequence: stream `reindex`, node 0, and a
call-local generator (`reindexRequired` / `reindex_required` in
`reindexRequired.swift` / `reindex_latch/reindex_required.rs`). The production encode/import
drains in `Corpus+Ingest*.swift`, `CorpusContentEngine+Queue*.swift`,
`corpus_ingest_queue.rs` and `content_engine_queue.rs` are stream-scoped and do not
claim `reindex` markers. Node 0 also distinguishes its stamps from node-1 stamps.
The latch passes a stamp refusal up as `counterExhausted` / `CounterExhausted`
(unreachable for its fresh generator's first send).

The latch has a caller precondition in both ports (S-220). The latch reads and
writes the estate's `manifest` table, which LocusKit owns, so the caller has
LocusKit's schema (its `manifest` table) open on the storage it passes. The latch
also reads the pending `reindex` count from the caller's queue, so the caller's
queue storage has QueueKit's schema open. CorpusKit never declares another kit's
table: it does not register `manifest` itself, and an undeclared table surfaces as
the storage's error. A failed pending-count read is propagated in both ports
(Swift throws it; Rust returns it as `Err`). It is never read as "nothing pending".

### `HybridRecall.recall`

Standalone 1.0 compatibility surface. RRF fusion of vector kNN and BM25
keyword hits is hydrated from the bundle store (SPEC § 5, B-4; I-4). The kNN
pass is filtered to `modelID`. GLK uses `CorpusContentEngine.recall` from § 1.1 and receives
canonical Drawer-keyed `CorpusContentHit` values; it does not hydrate `ScoredChunk`.

**Swift:**

```swift
public enum HybridRecall {
    public static func recall(
        probe: Engram, query: String, modelID: String, limit: Int,
        vectorStore: VectorStore, invertedIndex: InvertedIndexStore, bundleStore: BundleStore,
        configuration: HybridRecallConfiguration = HybridRecallConfiguration()
    ) async throws -> [ScoredChunk]
}
```

**Rust:**

```rust
pub fn recall(probe: &Engram, query: &str, model_id: &str, limit: usize,
              vector_store: &VectorStore, inverted_index: &InvertedIndexStore,
              bundle_store: &BundleStore,
              config: HybridRecallConfiguration) -> CorpusKitResult<Vec<ScoredChunk>>;
```

### `CorpusKitSync.manifest`

In standalone mode this builds the per-corpus `SyncManifest` with two
`SyncedTable`s, both bidirectional with the `.appendOnly` conflict policy and
primary key `id`: `chunks` (SPEC § 4, I-2; C-7) and `corpus_erasures` (tombstones
not allowed; SPEC § 13.3). `schemaVersion` is 2, the synced shape's own version,
independent of the `"CorpusKit"` v5 and `"CorpusKitErasures"` v1 store
declarations. The scrub is local; the erasure fact replicates as its own row, and
no remote chunk update is admitted. A sync engine is handed the inbound seam
(`CorpusKitSync.inboundStorage(wrapping:)`, below), not the bare storage. In GLK mode the composition manifest includes only CorpusKit's derived,
rebuildable index state; no `chunks`, `corpus_documents`, or `corpus_passages`
content table is declared. The `SyncManifest` type is ConvergenceKit's, not
CorpusKit's.

**Swift:**

```swift
public enum CorpusKitSync {
    public static func manifest(zoneIdentifier: String) -> SyncManifest   // chunks + corpus_erasures, schemaVersion 2
    /// The standalone sync composition entry (SPEC § 13.4): wraps the standalone
    /// storage in the inbound seam a sync engine is handed.
    public static func inboundStorage(wrapping storage: any Storage) -> CorpusInboundSyncStorage
}
```

**Rust:**

```rust
pub struct CorpusKitSync;
impl CorpusKitSync {
    pub fn manifest(zone_identifier: impl Into<String>) -> SyncManifest;   // chunks + corpus_erasures, schema_version 2
}
// The Rust composition entry is `CorpusInboundSyncStorage::new(storage)` (§ 7).
```

## § 4: Errors

The error categories' behavioral meaning lives in SPEC § 6; this is the
shape. Duplicate-key insert rejections are caught internally as the
idempotent no-op and are not surfaced as errors.

Under R-220 (SPEC § 6), an error from a lower kit that CorpusKit does not classify reaches the caller in each port's idiom: Swift rethrows it unchanged, `CancellationError` included, while Rust returns it as `StoreUnavailable` carrying the operation's context and the error's `Debug` text; every category named in the SPEC § 6 table is governed by that table, so `drainTimeout` and the other classified errors never take this path.

**Swift:**

```swift
public enum CorpusKitError: Error, Sendable, Equatable {
    case encodingFailure(String)
    case decodingFailure(String)
    case tokenizerUnavailable(String)
    case modelUnavailable(String)
    case embeddingFailed(String)
    case storeUnavailable(String)  // Storage/VectorStore unreachable
    case counterExhausted  // the chunk clock or queue clock has no representable successor: HLCGenerator.send is at (Int64.max, Int32.max), or the chunk clock's logical carry needs physical time past Int64.max (SPEC I-26); permanent for the chunk clock (for the stored data, a queued write replied blocked once, never retried) and the queue clock within its Storage instance (thrown to the caller, nothing queued); the reindex latch passes a refusal up, but its fresh generator's first send cannot raise one; R-295's HLCError.counterExhausted maps here (S-187)
    case drainTimeout(pending: Int, inFlight: Int)  // encode drain made no progress in its window (SPEC B-31); the store is busy, not unavailable
    case ingestAccountingMaintenanceRequired  // typed guard of the accounting foundation (SPEC B-14, 6.1.0): absent/unbootstrapped authority, an unbootstrapped model, differing snapshots, or a checked successor at its maximum; pure helpers write nothing; not busy, not classified as permanent, distinct from counterExhausted
    case notTrainable(String)  // EmbeddingModel.reconstruct on a non-trainable model
    case attachedModeViolation(String)   // content mutation or passages in attached mode
    case invalidConfiguration(String)    // structurally invalid mode/index-unit/store setup, an empty model list on an opener, a sidecar conflict on the storage's shared VectorStore or a non-class-instance Storage (SPEC I-24), or an unseeded estate chunk clock asked to stamp (SPEC I-26)
    case staleRevision(String)           // job (revision, digest) no longer current
    case retrainingSkipped(RetrainingSkipReason)  // bounded retrain declined; see reindex(now:budget:...)
}
extension CorpusKitError: CustomStringConvertible { public var description: String }  // same text as Rust Display, every case
```

**Rust:**

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CorpusKitError {
    EncodingFailure(String),
    DecodingFailure(String),
    TokenizerUnavailable(String),
    ModelUnavailable(String),
    EmbeddingFailed(String),
    StoreUnavailable(String),  // Storage/VectorStore unreachable; Rust only: a poisoned estate clock or clock-registry lock
    CounterExhausted,  // Display: "HLC counter exhausted" (SPEC I-26, S-187); as the Swift case
    DrainTimeout { pending: usize, in_flight: usize },  // encode drain made no progress in its window (SPEC B-31); the store is busy, not unavailable
    IngestAccountingMaintenanceRequired,  // Display: "ingest accounting maintenance required"; as the Swift case (SPEC B-14, 6.1.0); is_store_busy() is false
    NotTrainable(String),  // EmbeddingModelConfig::reconstruct on a non-trainable model
    AttachedModeViolation(String),
    InvalidConfiguration(String),  // as the Swift case; includes an unseeded estate chunk clock asked to stamp (SPEC I-26)
    StaleRevision(String),
    RetrainingSkipped(RetrainingSkipReason),
}
pub type CorpusKitResult<T> = Result<T, CorpusKitError>;
// implements std::fmt::Display + std::error::Error;
// `is_store_busy()` classifies a busy/locked SQLite store (see § 1.1 queued indexing)
```

Both ports carry the same fourteen cases (`CorpusKitError.swift:6`, `error/corpus_kit_error.rs:4`).
`counterExhausted` / `CounterExhausted` is the only chunk-clock refusal (SPEC I-26),
also the queue clock's refusal at the generator's top, and it
is never mapped to `storeUnavailable` / `StoreUnavailable`.
`ingestAccountingMaintenanceRequired` / `IngestAccountingMaintenanceRequired` (6.1.0)
is the accounting foundation's typed guard (SPEC B-14). It carries no associated
value in either port. It is not a busy error, not a permanent refusal, and not a
malformed-data error, and it is distinct from `counterExhausted`. Adding it is a
source-visible change for an exhaustive switch over `CorpusKitError`.
The mode-violation case is named `attachedModeViolation` /
`AttachedModeViolation`.
Both ports give the same text for every case (Swift `description`, Rust `Display`):
a label, then `: ` and the payload for a case that carries one
(`encoding failure: <s>`, `encode drain made no progress: <pending> pending, <inFlight> in flight`,
`HLC counter exhausted`); `Tests/SharedVectors/corpus_kit_error_text_vectors.json` is the table of all fourteen cases.
`retrainingSkipped` writes `retraining skipped: ` and the reason in Rust's `Debug` form:
`DocumentLimit { actual: 5, limit: 4 }`, `Cancelled`, `DeadlineExceeded`.
Twin tests: Swift `descriptionMatchesSharedVectors` / `sharedVectorCoverage` (`CorpusKitErrorTests.swift`)
↔ Rust `description_matches_shared_vectors` / `shared_vector_coverage` (`corpus_kit_error_text_tests.rs`).

Two cases this interface described for the 1.1 target are not present in
either port: `contentUnavailable(String)` / `ContentUnavailable(String)` and
`migrationIncomplete(String)` / `MigrationIncomplete(String)`. A source id that
no longer resolves is not an error today (`indexContent` returns `false` and
clears the derived state); no migration-incomplete error is raised.

## § 5: Self-report telemetry

CorpusKit emits substrate self-report telemetry via IntellectusLib when
monitoring is enabled. Off by default; off-path cost is one
`AtomicBool` load + branch. See SPEC § 7 for the full contract.

### IntellectusLib dependency

Both ports add IntellectusLib as a dependency (non-breaking addition to
`Package.swift` and `Cargo.toml`, authorized by
`the package-dependency rule`).

**Swift:** `Package.swift` in `packages/kits/CorpusKit/` adds
`.product(name: "IntellectusLib", package: "IntellectusLib")` to both
the `CorpusKit` target and the `CorpusKitTests` target.

**Rust:** `Cargo.toml` in `packages/kits/CorpusKit/rust/` adds
`intellectus-lib = { path = "../../../libs/IntellectusLib/rust" }`.

### Emit sites

**Swift** (`HybridRecall+Recall.swift`, `BundleStore+Insert.swift`):
```swift
import IntellectusLib
// Inside BundleStore.insert (after batch completes):
Intellectus.report(.metric(name: "corpuskit.ingest.latency_ms",
    value: (endTime - startTime) * 1000.0,
    tags: ["kit": "CorpusKit"], ts: endTime))
Intellectus.report(.metric(name: "corpuskit.ingest.chunk_count",
    value: Double(chunkCount), tags: ["kit": "CorpusKit"], ts: endTime))

// Inside HybridRecall.recall (after result assembled):
Intellectus.report(.metric(name: "corpuskit.recall.latency_ms", ...))
Intellectus.report(.metric(name: "corpuskit.recall.vector_result_count", ...))
Intellectus.report(.metric(name: "corpuskit.recall.keyword_result_count", ...))
Intellectus.report(.metric(name: "corpuskit.recall.result_count", ...))
```

**Rust** (`bundle_store/insert.rs`, `hybrid_recall/recall.rs`):
```rust
use intellectus_lib::{report, StatSample};
// Inside BundleStore::insert (after loop completes):
report!(StatSample::metric("corpuskit.ingest.latency_ms".to_string(),
    (end_ts - start_ts) * 1000.0,
    [("kit".to_string(), "CorpusKit".to_string())].into_iter().collect(),
    end_ts));
// ... and chunk_count, recall.latency_ms, recall.vector_result_count,
//     recall.keyword_result_count, recall.result_count
```

## § 6: Conformance test entry points

Build and test run through the repository `Makefile`, never a bare `swift` or
`cargo` command.

**Swift:**

```
make test-one DIR=packages/kits/CorpusKit
```

(Runs `CorpusKitTests`, which covers core and providers, and
`CorpusKitWholeRecordDenseTests`, default traits only. The test target depends
on `PersistenceKitInMemory` for the bundle-store path. The shared fixture
`Tests/SharedVectors/embedding_provider_vectors.json` is copied into the test
bundle. No Swift test file for it exists, so no Swift test reads that fixture
today; only `rust/providers/tests/minilm_conformance_tests.rs` reads it, for the
minilm rows.)

**Rust:**

```
make test-one DIR=packages/kits/CorpusKit/rust
make test-one DIR=packages/kits/CorpusKit/rust/providers
```

(The providers crate runs with its `[package.metadata.moot-test]` features
`onnx`, `test-seams`. The core crate's metadata selects `test-seams`; its
single `main` integration program includes `corpus_tests` and `float_lane_tests` as modules,
so the normal make run includes them. The
`corpus-kit` integration tests pull `corpus-kit-providers` as a dev-dependency
for the `DeterministicTokenizer` fixture.
`rust/providers/tests/minilm_conformance_tests.rs` loads the shared fixture and
asserts bit-for-bit parity of the Rust `MiniLMTextProvider` with the fixture's
`minilm` rows, covering SPEC C-8b for MiniLM; it skips the fixture's `mpnet` and
`embedding-gemma` rows.)

**Standalone erasure sync (SPEC § 13.6, C-7), both ports:** Swift suite
`CorpusErasureSyncTests` (`Tests/CorpusKitTests/CorpusErasureSyncTests.swift`) and
Rust module `corpus_erasure_tests` (`rust/tests/corpus_erasure_tests/`, registered
in `rust/tests/main.rs`, part of the `main` test program). Focused suite commands.

```
make test-one DIR=packages/kits/CorpusKit SWIFT_TEST_ARGS="--filter CorpusErasureSyncTests"
make test-one DIR=packages/kits/CorpusKit/rust CARGO_TEST_ARGS="--test main corpus_erasure_tests"
```

They assert V1 (`691659ef-2f6e-59c5-8109-aeecb39d7d2f` for `source-S` at stamp (100, 0, 1)), V2
and V3 (immutable rows folded to the maximum),
the two-table manifest at `schemaVersion` 2, the attached exclusion, the
two-device gates through the inbound seam, the expunge covering held peer chunks
stamped ahead of the clock (G14), an unreadable held chunk stamp covered (R2), the
canonical key form (R4), an accepted id stored as the typed UUID whatever the case
of its canonical text, so a covering erasure or a local expunge scrubs it (K1, Swift
`k1TextSpelledChunkKeysAreStoredTypedAndScrubbed`, Rust
`k1_text_spelled_chunk_keys_are_stored_typed_and_scrubbed`), and a second spelling of a held chunk id
is one unchanged row and an erasure sent under every spelling one row (K1, Swift `k1RedeliveryUnderAnotherSpellingIsWriteOnce`, Rust
`k1_redelivery_under_another_spelling_is_write_once`), an unreadable held erasure
stamp as an error (R5), the text `source_id` refusal (R6), a new-key chunk or
erasure upserted with conflict columns `["source_id"]` or `[]` stored beside the held
rows, which are unchanged, on InMemory and SQLite (M2, Swift
`m2UpsertConflictsOnIDWhateverTheCallerNames`, Rust
`m2_upsert_conflicts_on_id_whatever_the_caller_names_for_chunks` and
`m2_upsert_conflicts_on_id_whatever_the_caller_names_for_erasures`) and the expunge's single
transaction (`k2ExpungeIsOneTransactionWithTheScrub` / `k2_expunge_is_one_transaction_with_the_scrub`, K2). The unseeded clock floor (R7) is gated in `EstateHLCClockTests` /
`estate_clock_tests` (SPEC § 13.6). Outbound fence, durable initialization, re-add identity and
pre-limit visibility gates also run in `CorpusSyncEngineStateTests.swift`, `CorpusErasurePhaseBTests.swift`,
`CorpusErasureTransportTests.swift` and `CorpusErasureVisibilityTests.swift` (Swift), and
`sync_engine_state_tests` and `corpus_erasure_phase_b_tests` (Rust), including `lifecycleRefusalIsBackendUnavailable` / `lifecycle_refusal_is_backend_unavailable`. Real CloudKit proof and final
acceptance remain pending (SPEC § 13.10).

## § 7: Corpus actor (public entry point)

> **1.1 authority:** the shared-content constructors and operations in § 1.1
> are the normative target surface. Signatures below that accept verbatim text,
> return `ScoredChunk`, or expose `BundleStore` are retained only as the
> standalone CorpusKit 1.0 compatibility surface. They are not available from a
> GLK-composed `Corpus`.

### `EmbeddingModel` (Swift) / `EmbeddingModelConfig` (Rust)

A CorpusKit-owned type for selecting the embedding model. No SynapseKit
type is required at the call site.

**Two-vector architecture:** `.deterministic` is the permanent,
federation-grade vector lane present in every version (v1.0+). It uses
FNV-1a tokenization + FloatSimHash projection, requires no Core AI or model
bundle, and produces byte-identical vectors cross-device and cross-port:
the reproducibility federation requires. It captures surface/lexical
signal, not learned semantic meaning. This is NOT a placeholder; it is
the vector representation that federation synchronizes.

The named model cases (`.miniLM`, `.mpNet`, `.embeddingGemma`) are the
ADDITIVE v1.1 on-device learned semantic lane. They provide richer,
model-dependent similarity for enhanced on-device search but cannot serve
as the federation vector (model-dependent → not reproducible cross-device).
Both lanes coexist; the learned lane does not replace the deterministic lane.

**Swift** (`EmbeddingModel.swift:42`):

```swift
public enum EmbeddingModel: Sendable {
    case deterministic
    /// Random Indexing (slot 0 of the default ensemble); trainable.
    case randomIndexing(provider: any EmbeddingProvider & Sendable)
    /// LSA; trainable.
    case lsa(provider: any EmbeddingProvider & Sendable)
#if canImport(NaturalLanguage)
    /// Apple NL providers; not trainable. The provider types themselves compile
    /// only under the `AppleEncoders` trait.
    case nlEmbedding(provider: any EmbeddingProvider & Sendable)
    case nlContextualEmbedding(provider: any EmbeddingProvider & Sendable)
#endif
    public static let `default`: EmbeddingModel = .deterministic
}
```

**Rust** (`corpus/embedding_model_config.rs:14`):

```rust
#[derive(Default)]
pub enum EmbeddingModelConfig {
    #[default]
    Deterministic,
    RandomIndexing { provider: Box<dyn TrainableEmbeddingBasis> },
    Lsa { provider: Box<dyn TrainableEmbeddingBasis> },
    /// A fixed-weight provider the caller loaded (Rust only, R-241); not trainable.
    /// `OnnxMiniLMProvider` (`corpus-kit-providers`, feature `onnx`) is its ONNX
    /// instance. The Rust-port analogue of the Swift Apple NL cases, with
    /// different float values by design.
    Pretrained { provider: Box<dyn EmbeddingProvider> },
}
```

The ports differ by platform (R-241): Swift-only `nlEmbedding` /
`nlContextualEmbedding`, Rust-only `Pretrained`, with float values that differ by design.
`deterministic`, `randomIndexing` and `lsa` are paired and agree bit for bit.

**Described, not present in code.** The named host-inference cases this
interface defined for the learned lane are absent from both ports:

```swift
    case miniLM(inference: @Sendable ([Int32]) async throws -> [Float])
    case mpNet(inference: @Sendable ([Int32]) async throws -> [Float])
    case embeddingGemma(inference: @Sendable ([Int32]) async throws -> [Float])
```

```rust
/// Named cases each carry a host-supplied inference closure (`NamedInferenceFn`).
/// The kit owns FNV-1a tokenization and FloatSimHash projection; the host
/// owns the model pass on every platform (Core AI on Apple, host-chosen
/// runtime on Windows/Linux). No model weights are bundled.
pub type NamedInferenceFn = Box<dyn Fn(&[i32]) -> Result<Vec<f32>, String> + Send + Sync + 'static>;
    /// MiniLM v6 (384-dim). FNV-1a tokenization, vocab 30522, max 128 tokens,
    /// projection seed 0x4D49_4E4C_4D5F_7631 ("MINLM_v1").
    MiniLM { inference: NamedInferenceFn },
    /// MPNet base v2 (768-dim). FNV-1a tokenization, vocab 30522, max 128 tokens,
    /// projection seed 0x4D50_4E45_545F_7631 ("MPNET_v1").
    MPNet { inference: NamedInferenceFn },
    /// Embedding-Gemma 300M (768-dim). FNV-1a tokenization, vocab 256000, max 2048 tokens,
    /// projection seed 0x454D_4247_4D5F_7631 ("EMBGM_v1").
    EmbeddingGemma { inference: NamedInferenceFn },
```

`MiniLMTextProvider` itself exists in both ports (see § 9); it is reached as a
SynapseKit `EmbeddingProvider`, not through an `EmbeddingModel` case.

### `Corpus`

The public RAG entry point. No SynapseKit type appears in any public signature
(SPEC § 8, B-8). In standalone mode CorpusKit owns its content store. In GLK
mode it reads canonical Drawers through the injected `CorpusContentSource` and
persists only Drawer-keyed derived index state.

**Swift:**

```swift
public actor Corpus {
    /// Check all selected declarations before creating missing schemas. Register
    /// current schemas without migrating them. The caller owns the Storage
    /// lifecycle. LOAD-ON-OPEN: when the model is a trainable distributional
    /// provider (RI/PPMI/LSA/NMF) AND a basis was previously persisted for its
    /// (modelID, modelVersion), the trained provider is reconstructed from that
    /// basis blob so the dense lane is trained-ready immediately after restart.
    public init(storage: any Storage, model: EmbeddingModel = .default, claimGate: (any QueueClaimGate)? = nil) async throws

    /// N-PROVIDER construction. Builds one ordered provider
    /// slot per model, each keyed by its modelID; models[0] is the DEFAULT signal
    /// the single-signal entry points delegate to. Every fan-out operation
    /// (ingest embed, reindex train, remove, destroy) runs across all slots, each
    /// under its own modelID — the VectorStore/BasisStore (keyed by (modelID,
    /// modelVersion)) hold the N providers' rows side by side with NO schema
    /// change. `init(storage:model:claimGate:)` is the N=1 special case: it delegates here
    /// with a one-element set, so a single-provider corpus is byte-identical to
    /// the single-provider behaviour. The production default remains a single provider;
    /// passing all five models is a CAPABILITY the RRF consumer activates.
    /// Precondition: `models` is non-empty, else `invalidConfiguration` (Rust `CorpusKitError::InvalidConfiguration` from `Corpus::open_many`).
    public init(storage: any Storage, models: [EmbeddingModel], claimGate: (any QueueClaimGate)? = nil) async throws

    /// Upgrade recorded corpus schemas, including index state and profiles. Skip
    /// the bundle when an attached profile is recorded. Empty models raise
    /// `invalidConfiguration`. On PostgreSQL a below-current schema or a former
    /// vector or claims ID without its current row fails before any write with
    /// `storeUnavailable` ending in “Corpus migrate does not upgrade a PostgreSQL estate”.
    public static func migrate(storage: any Storage, models: [EmbeddingModel], now: Date) async throws

    /// Chunk, store, index, embed, and vector-store a document.
    /// Idempotent on content-addressed chunk ids (SPEC B-9, I-3).
    /// FIRST-INGEST AUTO-TRAIN: when the model is trainable and no basis has been
    /// persisted yet, the first ingest trains a fresh basis on the current corpus
    /// snapshot and persists it; subsequent ingests fold new chunks onto the
    /// frozen basis (no retrain — LSA/NMF cannot incrementally refactor).
    public func ingest(_ text: String, sourceID: String, now: Date) async throws

    /// Batch ingest with the embedding COMPUTE parallelized across documents
    /// (the CPU-bound cost) and the chunk/BM25/bundle/vector WRITES serial.
    /// Output is byte-identical to calling `ingest` once per item — same chunks,
    /// vectors, content-addressed idempotency — deterministic regardless of task
    /// completion order. Falls back to serial `ingest` per item while any
    /// trainable slot still lacks a persisted basis (first-ingest training cannot
    /// parallelize). The cross-document parallelism the ingest drain drives.
    /// Each item is `(text, sourceID, now)`. Rust: `ingest_batch(&[(String,String,i64)])`.
    public func ingestBatch(_ items: [(text: String, sourceID: String, now: Date)]) async throws

    // MARK: Ingest pipeline (queue + drain + worker pool — § 11 of the SPEC)
    //
    // A Corpus owns its encode pipeline and drains itself with no orchestrator
    // (CorpusKit is a standalone substrate). Relocated from GeniusLocusKit's
    // EncodeIntake. Rust mirrors take `&Arc<Self>` for the mount/enqueue paths
    // (the drain worker holds a `Weak<Corpus>` it upgrades for one pass at a
    // time, so the corpus is never its own owner); the job payload is the
    // CorpusKit-internal `IngestJob`, not a public type.

    /// Mount the per-corpus QueueKit-backed ingest queue (transient in-memory
    /// PersistenceKit backend) and start its foreground poll drain worker.
    /// Idempotent. The worker resolves the corpus for one pass at a time and
    /// holds no reference between passes. Releasing the last host reference
    /// of a mounted corpus (`deinit`, Rust: `Drop`) stops the worker but does
    /// not guarantee that it has exited: a release that lands mid-pass, on
    /// the worker itself, cannot wait for it, so that pass finishes first and
    /// the worker releases the queue when the pass ends. Only
    /// `dropIngestQueue()` (Rust: `drop_ingest_queue()`) guarantees the
    /// worker's exit: it awaits it before returning. A host that needs the
    /// estate file closed calls it (S-478). Rust:
    /// `mount_ingest_queue(self: &Arc<Self>)`.
    public func mountIngestQueue() async throws

    /// Tear down the ingest queue: cancel the drain workers, await their
    /// exit (a cancelled pass can be mid-SQLite-transaction; a successor
    /// mounting the same estate file must not race it), then release the
    /// leases. The only teardown that guarantees the workers have exited when
    /// it returns. Idempotent. Rust: `drop_ingest_queue(&self)`.
    public func dropIngestQueue() async

    /// STANDALONE ONLY: enqueue text for asynchronous ingest (lazily mounts the
    /// queue). Empty text is skipped. `sourceID` is the canonical standalone
    /// document id; `now` is the capture instant. Rust:
    /// `enqueue_ingest(self: &Arc<Self>, text, source_id, now_millis)`.
    public func enqueueIngest(_ text: String, sourceID: String, now: Date) async throws

    /// GLK/attached mode: enqueue a source change without copying Drawer text
    /// into QueueKit. The job contains canonical id, revision/digest, and source
    /// cursor; the worker resolves current content through CorpusContentSource.
    /// Rust: `enqueue_source_change(self: &Arc<Self>, change)`.
    public func enqueueSourceChange(_ change: CorpusContentChange) async throws

    /// Observe the encode stream without claiming work. Return promptly when
    /// empty; no-op when no queue is
    /// mounted. `timeout` is a no-progress window, not a total deadline. This legacy
    /// waiter re-arms only on the queue's outstanding count reaching a new low; it
    /// does not read the engine's per-job progress, so one batch that runs longer
    /// than the window still times out here (SPEC B-31). Throws
    /// `CorpusKitError.drainTimeout(pending:inFlight:)` when the window passes with
    /// no new low; any other queue error is rethrown unchanged. A successful wait
    /// follows callbacks fired by this process for the batches it drained.
    /// Rust `await_ingest_drain(&self)` also only observes the encode stream.
    /// Its no-progress window is 30 seconds; the crate-private
    /// `await_ingest_drain_within(timeout)` supplies the window for tests.
    /// Rust maps other queue errors to `StoreUnavailable`.
    /// Other queue errors follow the lower-kit error rule in SPEC § 6 (R-220).
    public func awaitIngestDrain(timeout: Duration = .seconds(30)) async throws

    /// Drain one claimed batch (drivable by tests), using parallel `ingestBatch`
    /// with per-job fallback or the serial path. Fire `onEncoded` before any
    /// terminal reply, with the encode-end instant read once from the drain
    /// clock after the batch ingests (only when the callback fires), then reply
    /// per job and, on the fast path, complete the session with a batch
    /// fallback. Returns the number of claimed jobs.
    /// Rust: `drain_ingest_queue_once(&self)`.
    @discardableResult
    public func drainIngestQueueOnce() async throws -> Int

    /// Read-only depth probe of the ingest drain's outstanding work:
    /// `(pending, inFlight)`. Their sum is the encode work left; both zero means
    /// idle. OBSERVES the queue frontiers — never claims or drains — so it is
    /// safe to poll from any task while the drain runs. Returns `(0, 0)` when no
    /// queue is mounted. Rust: `ingest_queue_depth(&self) -> (usize, usize)`.
    public func ingestQueueDepth() async throws -> (pending: Int, inFlight: Int)

    /// Sources whose queued ingest the drain replied `.blocked` on a permanent
    /// refusal (`counterExhausted`, SPEC I-26; never retried), keyed by canonical
    /// source ID, with the structured error. Held in memory; an entry is cleared when
    /// a later ingest of that source succeeds. Rust: `ingest_refused_content(&self) ->
    /// CorpusKitResult<BTreeMap<String, CorpusKitError>>`.
    public func ingestRefusedContent() -> [String: CorpusKitError]

    /// The content IDs that already have a pending or claimed UPSERT job on the
    /// encode stream (`CorpusContentEngine`; removes are excluded). A producer
    /// subtracts this set from what it is about to enqueue so an item is not
    /// queued twice while its first job is owed. Non-claiming; mounts the queue
    /// on demand, as an enqueue does. The item identity is in the job payload,
    /// so this decodes the live frontier once: read it once per sweep, not once
    /// per enqueue. Empty on a backend without the shared frontier. Rust:
    /// `live_encode_content_ids(self: &Arc<Self>) -> CorpusKitResult<HashSet<String>>`.
    public func liveEncodeContentIDs() async throws -> Set<String>

    /// Set the encode drain's SPEED (the import `mode`). `.foreground` (default)
    /// embeds across all logical cores; `.background` caps embed concurrency to
    /// ~`cores / 4` (x=4) so a large import leaves the machine headroom. SPEED
    /// axis only — write strategy is size-gated, not set here. Rust:
    /// `set_encode_speed(&self, speed: EncodeSpeed)`.
    public func setEncodeSpeed(_ speed: EncodeSpeed)

    /// The encode-speed knob. Swift `enum EncodeSpeed { case foreground, background }`;
    /// Rust `enum EncodeSpeed { Foreground, Background }`. Selects the embed
    /// fan-out concurrency (all cores vs ~a quarter) via `available cores`
    /// (`ProcessInfo.activeProcessorCount` / `std::thread::available_parallelism`),
    /// uniform across platforms and identical Swift↔Rust.

    /// Coordination callback fired before terminal replies with every decodable
    /// job’s sourceID, including empty or refused jobs, and the pass's
    /// encode-end instant (SPEC § 11, S-521), read once from the drain clock
    /// after the batch ingests; skipped, with no clock read, if none decode.
    /// `nil` when standalone; the orchestrator (GeniusLocusKit) sets it to roll
    /// up the touched LocusKit rooms and stamp `encode_completed_at`. CorpusKit
    /// never reaches into LocusKit itself. Swift installs it through
    /// `setOnEncoded(_:)`. Rust mirror: `set_on_encoded<F>(&self, callback: F)`
    /// where `F: Fn(&[String], i64) + Send + Sync + 'static`, the `i64` in epoch
    /// milliseconds (a method, not a var, because Rust has no
    /// stored-closure-as-property idiom; the stored type `OnEncoded` is
    /// crate-private).
    public var onEncoded: (@Sendable ([String], Date) async -> Void)?

    /// Install (or clear) `onEncoded`. Takes no clock.
    public func setOnEncoded(_ callback: (@Sendable ([String], Date) async -> Void)?)

    /// Install the drain clock the ingest drain reads `onEncoded`'s encode-end
    /// instant from. The default, set at construction, is the real clock
    /// (`Date()`): the sanctioned outermost real-clock seam (R-139, R-149,
    /// S-521). Rust: `Corpus::with_drain_clock(self, clock: DrainClock) -> Self`,
    /// default `SystemTime::now`.
    public func setDrainClock(_ clock: @escaping @Sendable () -> Date)

    /// STANDALONE 1.0 COMPATIBILITY: embed the query and return fused kNN + BM25
    /// ScoredChunk results. The § 1.1 `CorpusContentEngine.recall` returns
    /// [CorpusContentHit] in both modes and is the recall GLK calls. Runs on models[0].
    public func recall(_ query: String, limit: Int = 10, now: Date) async throws -> [ScoredChunk]

    // The float query methods below live in the CorpusKitWholeRecordDense
    // product (a separate library target, not a trait): a consumer gets them by
    // depending on that product. Rust compiles its twin (`corpus/float_lane.rs`)
    // unconditionally.

    /// Dense float nearest-neighbour recall (Lane D) on the DEFAULT signal.
    /// Returns an always-observable FloatLaneOutcome (dark lanes carry a typed
    /// reason; store errors are logged + counted, never swallowed; never throws).
    public func floatNearest(query: String, limit: Int) async -> FloatLaneOutcome

    /// PER-SIGNAL dense float nearest (the 6b RRF seam).
    /// Runs the dense float lane independently for EVERY held provider slot, each
    /// queried against its own modelID float index, and returns one ranked
    /// FloatLaneOutcome per signal tagged by its modelID, in slot order ([0] is
    /// the default signal). Preserves the per-signal dark-lane observability. NO
    /// fusion happens here — the 6b consumer decides how to combine the lists.
    /// For N=1 returns a single-element array equal to floatNearest's outcome.
    /// Empty query / zero limit returns one .emptyQuery per signal (no store
    /// access). Rust mirror: `Corpus::float_nearest_per_signal`.
    public func floatNearestPerSignal(query: String, limit: Int) async
        -> [(modelID: String, outcome: FloatLaneOutcome)]

    /// PER-SIGNAL dense float FARTHEST — the anti-similarity sibling of
    /// floatNearestPerSignal. Runs the dense lane
    /// in the FARTHEST direction for EVERY held provider slot: each signal
    /// surfaces the most DISSIMILAR sources ("find things UNLIKE this"), ranked
    /// least-similar first. Same outcome shape, dark-lane observability,
    /// telemetry, and slot ordering as floatNearestPerSignal; only the objective
    /// differs (the store returns farthest index units via VectorStore.findFarthestFloat,
    /// and a source's score is its WORST unit cosine — the min-cosine inversion
    /// of nearest's best-chunk rule). This is the seam GLK's RecallShape
    /// antiSimilarLanes consumes. Empty query / zero limit → one .emptyQuery per
    /// signal. Rust mirror: `Corpus::float_farthest_per_signal`.
    public func floatFarthestPerSignal(query: String, limit: Int) async
        -> [(modelID: String, outcome: FloatLaneOutcome)]

    /// Per-signal similarity of the stored whole-record vectors of `contentIDs`
    /// to `query`, read by id instead of by rank: the value the nearest-neighbour
    /// search would have reported for each (the recall rows' dense back-fill,
    /// GENIUSLOCUSKIT_SPEC 4.28.0). Per held slot the query is embedded once;
    /// each content id's stored row (vector index 1, the slot's model id) is
    /// decoded through its `RIRepresentation` profile and scored with
    /// `FloatMetric.distance(probe:candidate:)`, then mapped to the lane's
    /// `1 − round(distance × 10 000) / 10 000`. A content id with no row under
    /// the signal is absent from that signal's map. Never throws. 2.24.0.
    /// Rust mirror: `CorpusContentEngine::float_similarity_per_signal`.
    public func floatSimilarityPerSignal(query: String, contentIDs: [String], metric: FloatMetric = .cosine) async
        -> [(modelID: String, similarities: [String: Float])]

    /// The query embedded once per held signal: model id → the slot's
    /// `embedFloat(query)` vector; a slot whose embedding throws or is empty
    /// is absent. Empty query → empty map. 2.25.0.
    /// Rust mirror: `CorpusContentEngine::embed_query_per_signal`.
    public func embedQueryPerSignal(_ query: String) async -> [String: [Float]]

    /// `floatSimilarityPerSignal(query:contentIDs:metric:)` over embeddings
    /// the caller already holds: per held slot named
    /// in `queryVectors`, the stored rows of every content id are read in ONE
    /// `VectorStore.vectors(forItemIDs:modelID:vectorIndex: 1)` call and scored
    /// on the lane's similarity convention; a slot the map does not name
    /// scores nothing; a store error empties that signal's map. The string
    /// form is `embedQueryPerSignal` then this. Never throws. 2.25.0.
    /// Rust mirror: `CorpusContentEngine::float_similarity_per_signal_embedded`.
    public func floatSimilarityPerSignal(queryVectors: [String: [Float]], contentIDs: [String],
                                         metric: FloatMetric = .cosine) async
        -> [(modelID: String, similarities: [String: Float])]

    /// `floatNearestPerSignalWithDiscrimination(query:limit:metric:)` with the
    /// query's embeddings handed in: a slot `queryVectors` names probes with
    /// that vector; any other slot embeds `query` itself, so every outcome,
    /// dark ones included, equals the text form's. 2.25.0.
    /// Rust mirror: `CorpusContentEngine::float_nearest_per_signal_with_discrimination_embedded`.
    public func floatNearestPerSignalWithDiscrimination(query: String, queryVectors: [String: [Float]],
                                                        limit: Int, metric: FloatMetric = .cosine) async
        -> [(modelID: String, outcome: FloatLaneOutcome, discrimination: FloatDiscriminationSignal?)]

    /// The scoped nearest read (SPEC 2.45.0, B-16c): the same outcomes as the
    /// form above, ranked over the content ids in `scope` only. Per held slot
    /// the scope's stored whole-record rows (vector index 1, serving
    /// generation) are read in ONE `VectorStore.vectors(forItemIDs:modelID:vectorIndex:)`
    /// call, scored and quantised as `floatSimilarityPerSignal(queryVectors:contentIDs:metric:)`
    /// scores them, ranked nearest first with ties by content id and cut at
    /// `limit`: the scope's own top-k, never the estate's top-k filtered
    /// afterwards. An empty scope is `.hits([])`; a scope with no stored row
    /// is `.unavailableNoFloatRows`. A passage-indexed engine ranks the scope
    /// through the exact admitted scan. 2.43.0.
    /// Rust mirror: `CorpusContentEngine::float_nearest_per_signal_with_discrimination_within`.
    public func floatNearestPerSignalWithDiscrimination(query: String, queryVectors: [String: [Float]],
                                                        limit: Int, metric: FloatMetric = .cosine,
                                                        within scope: Set<CorpusContentID>) async
        -> [(modelID: String, outcome: FloatLaneOutcome, discrimination: FloatDiscriminationSignal?)]

    /// The scoped farthest read: the bottom `limit` of the scope's own stored
    /// rows, farthest first, ties by content id; reads and values as the
    /// scoped nearest read. A passage-indexed engine reports `.storeError`.
    /// 2.43.0. Rust mirror: `CorpusContentEngine::float_farthest_per_signal_within`.
    public func floatFarthestPerSignal(query: String, limit: Int, metric: FloatMetric = .cosine,
                                       within scope: Set<CorpusContentID>) async
        -> [(modelID: String, outcome: FloatLaneOutcome)]

    /// Retrain the embedding basis on the full corpus and re-embed every active
    /// index unit. In GLK an index unit is exactly one canonical Drawer; in
    /// standalone mode it may be a document or configured passage.
    /// For a trainable provider: gathers all chunk texts,
    /// trains a FRESH basis from scratch through the TrainableEmbeddingBasis seam,
    /// UPSERTs it into corpus_provider_basis (one row per (modelID, modelVersion)),
    /// and re-embeds every chunk (binary v0 + float v1) replacing stale vectors.
    /// For a non-trainable provider — or a reopened-from-basis corpus — it is a
    /// vector refresh with no basis row written. Deterministic (pass `now`).
    public func reindex(now: Date) async throws
    public func reindex(
        now: Date, budget: RetrainingBudget
    ) async throws -> CorpusRetrainingReport

    // Production attached path; GeniusLocusKit passes the hardcoded backstop
    // budget (10,000,000 documents, 24 h). Every active document is trained on
    // and re-embedded; a skipped report is a kept baseline, not an error.
    public func reindex(
        now: Date, budget: RetrainingBudget, laneScope: LaneScope = .all,
        progress: (@Sendable (CorpusRetrainingProgress) -> Void)? = nil
    ) async throws -> CorpusRetrainingReport

    // B-25's retrain-owed read and its growth constants are not `Corpus`
    // members: they are declared on `CorpusContentEngine` only (§ 1.1,
    // "Retrain owed").

    /// B-24: the retrain's progress report and its phase. `reEmbedding` is
    /// reported once per re-embed chunk (B-26).
    public enum RetrainingPhase: String, Sendable, Equatable {
        case training, reEmbedding = "re-embedding", publishing
    }
    public struct CorpusRetrainingProgress: Sendable, Equatable {
        public let phase: RetrainingPhase
        public let modelID: String   // trainable model ids, comma-joined
        public let done: Int
        public let total: Int
    }

    /// Remove a canonical content id from BM25 + the Corpus-owned vector scope.
    /// In GLK this removes derived rows only; LocusKit Drawer content is untouched.
    public func remove(sourceID: String) async throws

    /// STANDALONE 1.0 COMPATIBILITY: total chunks in BundleStore.
    public func count() async throws -> Int

    /// STANDALONE 1.0 COMPATIBILITY: resolve chunk IDs to document IDs, from the
    /// warm in-memory chunkSourceMap (no table scan; unmapped IDs absent
    /// from the result). Retired from GLK in 1.1 because every Corpus result is
    /// already keyed by Drawer id; retained only for standalone 1.0 callers.
    /// Rust: `source_ids_for_chunks(&[Uuid])`.
    public func sourceIDs(forChunkIDs ids: [UUID]) -> [UUID: String]

    // Estate lifecycle primitive:
    /// Destroy CorpusKit's derived recall index. Clears BM25, CorpusKit-owned
    /// id maps, CorpusKit-scoped vectors, provider basis/count rows, and
    /// checkpoints. It MUST NOT delete canonical documents/Drawers or vectors
    /// owned by other GLK lanes, and MUST NOT call an unqualified
    /// `destroyAllVectors`. Standalone BundleStore rows are preserved. Called by
    /// GeniusLocusKit.destroy(storage:corpusStorage:handle:).
    public func destroyRecallIndex() async throws

    /// STANDALONE ONLY (SPEC B-15, § 13): in one transaction, raise the chunk clock
    /// to the highest stamp among the source's held chunks (any origin), mint one
    /// chunk-clock stamp at `now`, write the erasure row (`corpus_erasures`, immutable, S-250),
    /// fence the covered keys in each recorded initialised engine (S-256, SPEC § 13.5), and scrub
    /// the covered chunks (text "",
    /// content_hash NULL, root NULL), which locally is every held chunk; after the
    /// commit, remove the source from recall with `removed_sources.removed_at` = `now`.
    /// The mint fails with `counterExhausted`, nothing written, only when a logical
    /// carry needs physical time past Int64.max: a held chunk at physical Int64.max
    /// with a logical count below 65535 still has a successor; one at 65535 or above
    /// has none. No default for `now` and no wall-clock read. No production caller in either port; in
    /// GLK, erasure begins in LocusKit and GLK calls `remove` for the Drawer id, so
    /// CorpusKit never scrubs or owns Drawer text.
    /// Rust: `expunge(&self, source_id, now_millis)`.
    public func expunge(sourceID: String, now: Date) async throws

    /// Canonical-content-aggregated BM25 recall. GLK rows are Drawer-keyed
    /// directly; standalone passage scores fold to their document id. Used by
    /// the Hunter BM25 prefilter path (corpus lane).
    /// Empty query or limit ≤ 0 returns []. Rust: `bm25_top_k_by_source`.
    public func bm25TopKBySource(query: String, limit: Int) async throws -> [(sourceID: String, score: Float)]

    /// The scoped form `bm25TopKBySource(query:limit:within:)` (B-16a) is on `CorpusContentEngine` (§ 1.1 concordance).

    /// All canonical content IDs represented in the derived Corpus index. In
    /// GLK this is read from index/checkpoint state, not BundleStore, and is used
    /// only for reconciliation with the injected content source.
    /// Rust: `indexed_source_ids() -> HashSet<String>`.
    public func indexedSourceIDs() async throws -> Set<String>

    /// STANDALONE compatibility roots over CorpusKit-owned content. GLK uses the
    /// LocusKit/GLK content and composition roots; it does not create a second
    /// Corpus content Merkle identity.
    public func corpusMerkleRoot(for sourceID: String) async throws -> MerkleRoot
    public func globalCorpusMerkleRoot() async throws -> MerkleRoot

    // Composition seam (GLK/NeuronKit reach these through the Corpus, not around it):

    /// The estate's shared VectorStore: the store this Corpus holds through the
    /// shared-per-storage lookup, the same instance every CorpusKit opener over this
    /// storage holds (SPEC I-24). The composition
    /// layer (GeniusLocusKit) registers this instance as the estate's shared
    /// vector lane instead of constructing a second VectorStore over the same
    /// table. One store, one resident array, one on-disk sidecar.
    /// Rust: `shared_vector_store(&self) -> Arc<VectorStore>`.
    public var sharedVectorStore: VectorStore

    /// Embed the query text via the default provider (models[0]) and return the
    /// binary Engram. Used by GLK composition; not part of the sealed-Corpus
    /// four-verb SDK surface (SPEC B-8 applies to `recall`, not to this seam).
    /// Rust: `embed(&self, text) -> CorpusKitResult<Engram>`.
    public func embed(_ text: String) async throws -> Engram

    /// Float-lane embed via the default provider. Returns the pooled float
    /// vector before SimHash projection. Rust: `embed_float`.
    public func embedFloat(_ text: String) async throws -> [Float]

    /// `true` when the default provider supports the float lane (the on-device
    /// Core AI / host-inference lane). `false` for `.deterministic`.
    /// Rust: `supports_float(&self) -> bool`.
    public var supportsFloat: Bool

    /// The modelID of the default provider (models[0]). Rust: `model_id() -> &str`.
    public var modelID: String
}

/// Persistence for a trained provider's serialized basis blob.
/// One row per (modelID, modelVersion). Lives in CorpusKit core; never imports
/// CorpusKitProviders (the blob bytes are opaque here).
public actor BasisStore {
    /// Additive schema (kit-ID "CorpusKitBasis", version 2): corpus_provider_basis(
    /// model_id TEXT, model_version TEXT, basis BLOB, trained_at TIMESTAMP/ISO8601,
    /// trained_chunk_count INTEGER, ext JSON nullable — the forward-compatible ext-slot contract forward-compat slot,
    /// inert in 1.0), PK (model_id, model_version). NO Bool columns; dates TEXT ISO8601.
    public static let schemaDeclaration: SchemaDeclaration
    public init(storage: any Storage)
    /// UPSERT the basis row (retrain replaces in place — one row per key).
    public func upsert(_ row: PersistedBasis) async throws
    /// Load the persisted basis for a provider key, or nil.
    /// Runs its reads inside one PersistenceKit transaction (read committed), so it
    /// waits for an open basis publish and returns the old or the new basis whole.
    /// A caller already inside a transaction uses the `from:` form (internal to the
    /// kit): on SQLite this public load throws `transactionConflict` there.
    public func load(modelID: String, modelVersion: String) async throws -> PersistedBasis?
    /// The trained chunk count of the persisted basis, or nil when none is stored.
    /// Reads only the first part row's metadata columns (never the basis blob).
    public func trainedChunkCount(modelID: String, modelVersion: String) async throws -> Int?
    /// Delete every basis row (used by Corpus.destroyRecallIndex()).
    public func deleteAll() async throws
}
```

**Rust:**

```rust
pub struct Corpus { /* storage, bundle_store, estate_clocks,
                       inverted_index: Arc<InvertedIndexStore>, rebuild_duty,
                       vector_store: Arc<VectorStore>, basis_store, counts_store,
                       removed_source_store, slots, ingest_queue, claim_gate, ... */ }
impl Corpus {
    pub fn migrate(storage: Arc<dyn Storage>, models: &[EmbeddingModelConfig], now: i64) -> CorpusKitResult<()>;

    /// Standalone construction checks content and derived schemas. It creates
    /// missing schemas and registers current ones without migrating them.
    /// The § 1.1 attached constructor
    /// accepts Arc<dyn CorpusContentSource> and omits content/chunk schemas.
    /// LOAD-ON-OPEN: when the model is
    /// trainable AND a basis was persisted for its (model_id, model_version), the
    /// trained provider is reconstructed from that blob (trained-ready on open).
    pub fn open(storage: Arc<dyn Storage>, model: EmbeddingModelConfig) -> CorpusKitResult<Self>;

    /// now_millis: Unix epoch in milliseconds (caller-supplied for determinism).
    /// FIRST-INGEST AUTO-TRAIN: a trainable provider with no persisted basis
    /// trains a fresh basis on the first ingest; later ingests fold in (no retrain).
    /// STANDALONE 1.0 compatibility; unavailable in attached GLK mode.
    pub fn ingest(&self, text: &str, source_id: &str, now_millis: i64) -> CorpusKitResult<()>;
    /// STANDALONE 1.0 compatibility. The § 1.1 `CorpusContentEngine::recall`
    /// returns Vec<CorpusContentHit>.
    pub fn recall(&self, query: &str, limit: usize, now_millis: i64) -> CorpusKitResult<Vec<ScoredChunk>>;

    /// Attached/GLK queue payload contains identity and revision metadata only.
    pub fn enqueue_source_change(&self, change: CorpusContentChange) -> CorpusKitResult<()>;

    /// Retrain the embedding basis on the full corpus and re-embed every index
    /// unit (one Drawer per unit in GLK; document or passage in standalone mode).
    /// Trainable provider: trains a FRESH basis (reconstructed
    /// from the empty-basis blob — train_on_corpus is additive), UPSERTs it into
    /// corpus_provider_basis, re-embeds every chunk replacing stale vectors.
    /// Non-trainable / reopened-from-basis: vector refresh, no basis row.
    /// now_millis is the only clock source (deterministic).
    pub fn reindex(&self, now_millis: i64) -> CorpusKitResult<()>;
    pub fn reindex_with_budget(
        &self,
        now_millis: i64,
        budget: &RetrainingBudget,
    ) -> CorpusKitResult<CorpusRetrainingReport>;
    /// B-24: `reindex_with_budget` with a progress callback.
    pub fn reindex_with_budget_reporting(
        &self,
        now_millis: i64,
        budget: &RetrainingBudget,
        progress: &dyn Fn(&CorpusRetrainingProgress),
    ) -> CorpusKitResult<CorpusRetrainingReport>;

    // B-25's retrain-owed read and its growth constants are not `Corpus`
    // members: they are declared on `CorpusContentEngine` only (§ 1.1,
    // "Retrain owed").

    pub enum RetrainingPhase { Training, ReEmbedding, Publishing }  // as_str(): training | re-embedding | publishing
    pub struct CorpusRetrainingProgress { pub phase: RetrainingPhase, pub model_id: String, pub done: usize, pub total: usize }

    // The same bounded surface is implemented by CorpusContentEngine, the GLK path.

    pub fn remove(&self, source_id: &str) -> CorpusKitResult<()>;
    pub fn count(&self) -> CorpusKitResult<usize>;

    /// STANDALONE ONLY (SPEC B-15, § 13): in one transaction, raise the chunk clock to
    /// the highest held chunk stamp of the source, stamp at `now_millis`, write the
    /// erasure row, fence the covered keys in each recorded initialised engine (S-256), and scrub the
    /// covered chunks (every held one); after the commit,
    /// remove from recall with `removed_at` = `now_millis`. The mint fails with
    /// `CounterExhausted`, nothing written, only when a logical carry needs physical
    /// time past i64::MAX: a held chunk at physical i64::MAX with a logical count below
    /// 65535 still has a successor; one at 65535 or above has none. No wall-clock
    /// read; no production caller.
    /// GLK erasure is owned by LocusKit/GLK. Swift: `expunge(sourceID:now:)`.
    pub fn expunge(&self, source_id: &str, now_millis: i64) -> CorpusKitResult<()>;

    /// Source-aggregated BM25 recall. A canonical-admission or keyword-load failure is an error.
    /// Swift: `bm25TopKBySource(query:limit:)`.
    pub fn bm25_top_k_by_source(&self, query: &str, limit: usize) -> CorpusKitResult<Vec<(String, f32)>>;

    // The scoped form `bm25_top_k_by_source_within` (B-16a) is on `CorpusContentEngine` (§ 1.1 concordance).

    /// Canonical IDs represented by the derived index; GLK does not read a
    /// BundleStore. Swift: `indexedSourceIDs()`.
    pub fn indexed_source_ids(&self) -> CorpusKitResult<std::collections::HashSet<String>>;

    /// STANDALONE content roots. GLK uses LocusKit/GLK content roots.
    pub fn corpus_merkle_root(&self, source_id: &str) -> CorpusKitResult<MerkleRoot>;
    pub fn global_corpus_merkle_root(&self) -> CorpusKitResult<MerkleRoot>;

    // Composition seam:
    pub fn shared_vector_store(&self) -> Arc<VectorStore>;
    pub fn embed(&self, text: &str) -> CorpusKitResult<engram_lib::Engram>;
    pub fn embed_float(&self, text: &str) -> CorpusKitResult<Vec<f32>>;
    pub fn supports_float(&self) -> bool;
    pub fn model_id(&self) -> &str;

    // Estate lifecycle primitive:
    /// Clear BM25 + CorpusKit id maps + CorpusKit-scoped vectors + basis/count
    /// rows and checkpoints. Preserve canonical content and unrelated GLK vectors;
    /// an unqualified destroy-all-vectors operation is forbidden.
    pub fn destroy_recall_index(&self) -> CorpusKitResult<()>;

    // Bulk-import path, both ports. Swift twin: internal `Corpus.ingestBatchImport`,
    // driven by the import drain. It chunks, stamps through the estate chunk clock
    // (SPEC I-26), writes bundle rows and BM25 postings and folds maintained counts;
    // it neither bootstrap-trains a basis nor embeds (a later `reindex` embeds the
    // whole corpus once). On a SQLite estate both ports write each slice's BM25
    // postings into a private shard SQLite file in parallel and merge the shards
    // through the single estate writer; other backends take a serial per-item path.
    // Distinct from `ingest_batch`'s serial-write bounded pool. Queue variants:
    // `enqueue_ingest_batch_import` / `import_queue_depth` (Swift
    // `enqueueIngestBatchImport` / `importQueueDepth`).
    pub fn ingest_batch_import(&self, items: &[(String, String, i64)]) -> CorpusKitResult<()>;
}

/// Persistence for a trained provider's serialized basis blob.
/// One row per (model_id, model_version). Core crate; never depends on
/// corpus-kit-providers (the blob bytes are opaque here).
pub struct BasisStore { /* storage: Arc<dyn Storage> */ }
pub struct PersistedBasis {
    pub model_id: String, pub model_version: String, pub basis: Vec<u8>,
    pub trained_at_secs: i64, pub trained_chunk_count: usize,
}
impl BasisStore {
    /// corpus_provider_basis(model_id TEXT, model_version TEXT, basis BLOB,
    /// trained_at TIMESTAMP/ISO8601, trained_chunk_count INTEGER, ext JSON nullable
    /// — the forward-compatible ext-slot contract forward-compat slot, inert in 1.0), PK (model_id, model_version).
    /// kit-ID "CorpusKitBasis", version 2. No Bool columns; dates TEXT ISO8601.
    pub fn schema_declaration() -> SchemaDeclaration;
    pub fn new(storage: Arc<dyn Storage>) -> Self;
    pub fn upsert(&self, row: &PersistedBasis) -> CorpusKitResult<()>;
    /// Runs its reads inside one PersistenceKit transaction (read committed), so it
    /// waits for an open basis publish and returns the old or the new basis whole.
    /// A caller already inside a transaction uses the `load_from` form (crate-private):
    /// on SQLite this public load nests there as a SAVEPOINT.
    pub fn load(&self, model_id: &str, model_version: &str) -> CorpusKitResult<Option<PersistedBasis>>;
    /// The trained chunk count of the persisted basis, or None when none is stored.
    /// Reads only the first part row's metadata columns (never the basis blob).
    pub fn trained_chunk_count(&self, model_id: &str, model_version: &str) -> CorpusKitResult<Option<usize>>;
    pub fn delete_all(&self) -> CorpusKitResult<()>;
}
```

### `InvertedIndexStore` Swift surface

- `static func openForStorage(storage: any Storage) async throws -> InvertedIndexStore`:
  the one way to open a storage's store. It creates the `iix_*` tables on a
  storage that has none and opens current ones; it never upgrades, and refuses
  an older schema with "run `mootx01 upgrade`". The init is internal. It returns
  the store that storage instance shares (`shared(storage:)`, held weakly;
  CORPUSKIT_SPEC I-27), and refuses a Storage that is not a class instance with
  `invalidConfiguration`. `open()` loads or checks the persisted postings and
  declares nothing; the Swift `Corpus` migrates `InvertedIndexStore.schemaDeclaration`
  itself.

- `index(itemID:tokens:) async throws`: replaces the item's `iix_termfreqs` and
  `iix_doclens` rows in a transaction of its own, inside a write session of its
  own (below). It deletes the existing rows, then uses plain inserts for one row
  per distinct term and one document-length row. Empty tokens leave the item with
  no rows.
- `index(itemID:tokens:into:) async throws -> KeywordPostingsChange`, passing a
  transaction's `txn.rowStore`: writes through that row store and joins the
  caller's transaction, and returns the change for the caller to commit to the
  resident index once that transaction has committed (SPEC I-23a). The row store
  is required.
- **Write session.** `beginWrites()`, `commitWrites(_ changes: [KeywordPostingsChange])`
  and `abandonWrites()`. A caller that writes postings inside its own transaction
  calls `beginWrites()` before the transaction, then `commitWrites` with the
  returned changes after it commits, or `abandonWrites()` if it fails or rolls
  back. `commitWrites` applies each change to the resident index; a change the
  index cannot apply (a replaced main-part record whose prior terms it cannot
  match), or an apply whose charge growth the ledger refuses, drops the resident
  index, releases its charge and schedules the rebuild duty; queries use the
  SQLite scorer until the duty publishes a new main part. A `Corpus` with no
  queue mounted has no duty: its next query builds (SPEC I-23a).
  `abandonWrites` changes nothing resident, so a rollback leaves no trace.
- `topK(queryTerms:k:parameters:algorithm:)` and
  `topK(queryTerms:k:parameters:isAllowed:)` (`async throws`): return
  positive-score hits only; a hit whose score is 0 is dropped, so the result
  may hold fewer than `k`.
- `remove(itemID:)` and `deleteAll()`: each deletes from both postings tables in
  a transaction of its own.
- After `deleteAll()`, with no other write session open: a store that held a
  resident index reinstalls it empty. On a store whose cold build left no
  resident index, the clear asks the resident-memory ledger: granted installs
  the empty resident index (`.resident`); refused leaves it non-resident
  (`.nonResident(.ledgerRefusal)`) and schedules the rebuild duty. A diskBacked
  store never installs. With another write session open, the clear drops the
  resident index and its counts and schedules the rebuild duty
  (`.nonResident(.dropAwaitingRebuild)`, or `.nonResident(.ledgerRefusal)` while a
  refusal stands); a diskBacked store only drops.

### `BM25ResidentIndex` and `KeywordPostingsChange` (both ports)

The resident index of SPEC I-23a: a built main part (raw term frequencies and
document lengths), a tombstone bit per main-part record, a write overlay and live
counters. Swift `public struct BM25ResidentIndex: Sendable`; Rust
`pub struct BM25ResidentIndex`, exported from the crate root.

- Swift `init(termFreqs: BM25Weighting.TermFreqTable, docLengths: [String: Int])`;
  Rust `BM25ResidentIndex::new(&TermFreqTable, &HashMap<String, usize>)`: builds
  the main part.
- Swift `documentCount`, `totalLength`, `overlayDocumentCount`, `tombstoneCount`
  and `documentFrequency(of:)`; Rust `document_count()`, `total_length()`,
  `overlay_document_count()`, `tombstone_count()` and `document_frequency(&str)`:
  the live counters.
- Swift `mutating func apply(_ change: KeywordPostingsChange) -> Bool`; Rust
  `apply(&mut self, &KeywordPostingsChange) -> bool`: retires the item's earlier
  version (from the overlay, or by tombstoning its main-part record), then adds
  the new one to the overlay unless its term frequencies are empty. Returns false,
  and changes nothing, when it would retire a main-part record whose
  `priorTerms` / `prior_terms` are absent or do not all match the record.
- Swift `topK(queryTerms:k:parameters:algorithm:)`, `topK(queryTerms:k:parameters:isAllowed:)`
  and `exhaustiveScan(queryTerms:k:parameters:)`; Rust `top_k`, `top_k_within`
  and `exhaustive_scan`: rank the main part and the overlay together, with IDF and
  length norm computed per query from the live counters. WAND and BMW give the
  exhaustive scan's ranking. Swift uses the pruning algorithm only when
  `BM25Weighting` reports the parameters' bounds exact, else it scans; Rust's
  `top_k` uses the algorithm it is given. All of these return positive-score
  hits only (a score of 0 is dropped), so a result may hold fewer than `k`. The
  same holds for `InvertedIndex`'s `topK`, `exhaustiveScan` and `scopedTopK`
  (Rust `top_k`, `exhaustive_scan`, `scoped_top_k`).
- `KeywordPostingsChange`: `itemID` / `item_id`, `termFrequencies` /
  `term_frequencies`, `length`, `priorTerms` / `prior_terms` (optional: the
  item's earlier terms, read only while a resident index exists). Swift
  `Sendable, Equatable`; Rust `Debug, Clone, PartialEq, Eq`.
- `BM25Weighting.idf(numDocs:docFreq:)`, `impact(termFrequency:docLength:idf:averageDocLength:parameters:)`
  and `impactBound(maxTermFrequency:minDocLength:idf:averageDocLength:parameters:)`;
  Rust `BM25Weighting::idf`, `impact` and `impact_bound`: the one scoring formula
  and its quantized bound (the impact at the largest term frequency and the
  shortest document, plus 1).

### `KeywordIndexResidency` (both ports)

Whether the keyword index is held in heap, for estate status (SPEC I-23a, Residency is reported).

- Swift `public enum KeywordIndexResidency: Sendable, Equatable { case resident; case nonResident(Reason) }`
  with `public enum Reason: Sendable, Equatable { case ledgerRefusal; case diskBacked; case dropAwaitingRebuild }`; Rust
  `pub enum KeywordIndexResidency { Resident, NonResident(NonResidentReason) }` and
  `pub enum NonResidentReason { LedgerRefusal, DiskBacked, DropAwaitingRebuild }`, both `Debug, Clone, Copy, PartialEq, Eq`,
  exported from the crate root.
- Swift `CorpusContentEngine.keywordIndexResidency: KeywordIndexResidency { get async }`; Rust
  `CorpusContentEngine::keyword_index_residency(&self) -> KeywordIndexResidency`. The store's own value is
  Swift `InvertedIndexStore.residency` (public read, set inside the kit) and Rust `InvertedIndexStore::residency()`.
- `resident` when the index holds its charge on `ResidentMemoryLedger.shared`, or has not been refused one;
  `nonResident(.ledgerRefusal)` from a refused build or growth charge until a later build charge succeeds;
  `nonResident(.diskBacked)` when the storage's residency hint is `.diskBacked`; `nonResident(.dropAwaitingRebuild)`
  when the resident index was dropped, or a `deleteAll` left none, and its rebuild has not published (the rebuild
  duty, or in a `Corpus` with no queue mounted the next query's build). Precedence: `diskBacked`, then
  `ledgerRefusal`, then `dropAwaitingRebuild`, then `resident`. A non-resident index answers every query from SQLite
  with the same top-k, scores and tie order, and no error.
- Test seam: Rust `InvertedIndexStore::open_with_resident_memory_ledger(storage: &Arc<dyn Storage>, ledger:
  &'static ResidentMemoryLedger) -> CorpusKitResult<Arc<Self>>` opens a store charged to the given ledger. It is
  not shared per storage (SPEC I-27): it is for tests that charge a private ledger. The Swift twin is the internal
  `init(storage:residentMemoryLedger:)`.

Callers of the own-transaction forms must not already be inside a transaction
on the same storage: SQLite refuses nested transactions. This precondition also
applies to the equivalent Rust `index`, `remove` and `clear_all` forms below.
Rust `index_into` is the equivalent of the Swift transaction-row-store form;
neither form opens a transaction of its own.

### `InvertedIndexStore` Rust surface

The Rust store holds the estate `Arc<dyn Storage>` and reads and writes `iix_termfreqs` and `iix_doclens` through it, as the Swift store does. It opens no connection of its own. Errors are `persistence_kit::StorageError`.

- `open_for_storage(&storage) -> CorpusKitResult<Arc<InvertedIndexStore>>`: the one way to open a storage's store for writing. It creates the `iix_*` tables on a storage that has none and opens current ones; it never upgrades, and refuses an older schema as `StoreUnavailable("…: run `mootx01 upgrade`")`. It then returns the store shared by every holder of this storage object (`shared_for`, held weakly; CORPUSKIT_SPEC I-27). `new` is crate-private.
- `open_readonly_for_storage(&storage) -> StorageResult<Arc<InvertedIndexStore>>`: returns the same shared store and runs no DDL. On a SQLite estate it checks that the tables and the columns query hydration reads exist. Read-only is the caller's contract, stated on `CorpusContentEngine::open_readonly`; the store does not enforce it.
- `index(item, tokens)`: indexes one document in a transaction of its own.
- `index_into(item, tokens, &dyn RowStore) -> StorageResult<KeywordPostingsChange>`: joins the caller's open transaction and returns the change for `commit_writes`. Twin of Swift `index(itemID:tokens:into:)`.
- `begin_writes()`, `commit_writes(&[KeywordPostingsChange])`, `abandon_writes()`: the write session, as in Swift.
- `index_batch(&[(&str, &[String])]) -> StorageResult<Vec<String>>`: one transaction for the batch. A document whose write fails is set aside and the rest commit; the returned ids are the set-aside documents. A storage fault is returned as the error.
- `merge_shard(path, items: &[(String, HashMap<String, usize>, usize)])`: merges an import postings shard through `Storage::merge_shard` inside a write session, and commits the shard's items to the resident index as new records when the merge succeeds.
- `remove(item)`, `clear_all()`: each in a transaction of its own.
- After `clear_all()`, the same as Swift `deleteAll()`: with no other write session open, a resident store reinstalls the index empty; on a store whose cold build left no resident index the clear asks the resident-memory ledger, granted installs it resident, refused leaves it non-resident with `NonResidentReason::LedgerRefusal` and schedules the rebuild duty; DiskBacked never installs. With another write session open, the clear drops the resident index and schedules the rebuild duty; a DiskBacked store only drops.
- `build_index` → `StorageResult<(InvertedIndex, HashMap<String, u32>)>`: always loads the durable tables, keyset-paged at 50,000 rows per page, and rebuilds an index without touching the cache. A load error is returned, as in Swift.
- `top_k` / `top_k_within` → `StorageResult<Vec<SparseHit>>`: return positive-score hits only (a score of 0 is dropped); query the resident index, built from the tables on first use and after a write session dropped it. A failed load is returned and nothing is cached, as in Swift; `top_k_within` admits items through `is_allowed` before top-k.
- `document_count` → `StorageResult<usize>`: counts `iix_doclens` rows directly and returns a storage error if the count fails, as in Swift.
- `durable_commit_count()`: transactions this store committed itself; read by tests.

Engine write path (Rust, parity with Swift): each `WRITE_TRANSACTION_RECORDS` (2,000) slice of a batch is one storage transaction that carries its BM25 postings, vector rows, coverage rows and checkpoints, in that order. The drain flush writes the batch's postings in one keyword transaction (`index_batch`). `reindex_keywords` writes one storage transaction per 2,000 records. The bulk re-embed relies on the storage's `with_bulk_writes` for its one connection.

The 1.0 `Corpus` writes postings through storage transactions per `COMMIT_CHUNK_ITEMS` and merges import shards with `Storage::merge_shard`.

- `IngestPostingsShard::create(path, &EstateConfiguration) -> StorageResult<Self>`: a worker's postings shard over `persistence_kit::SqliteShard`, keyed with the estate configuration's whole-file key (the key `merge_shard` attaches it under); exclusive create. `add(item, tf, doc_len)` accumulates; `finish() -> StorageResult<String>` writes the sorted rows, closes, and returns the path; `remove_file(path)` removes the shard and its sidecars.

### `RemovedSourceStore` (standalone 1.0 compatibility)

Standalone persistence for source IDs whose recall has been suppressed by
`Corpus.remove`. Because `BundleStore.chunks` is append-only (I-2), a reindex
would re-embed and re-index a removed source's chunks, resurrecting it in
recall. `RemovedSourceStore` records which sources are removed so every path that
rebuilds from chunks (reindex, the training reads at ingest) can exclude them; the
keyword index needs no filter, because remove and expunge delete the source's
chunk postings from the `InvertedIndexStore` (CORPUSKIT_SPEC I-15). A source is
reactivated when it is re-ingested: `Corpus.ingest` calls `clearRemoved` before
inserting new chunks, so a later reindex includes the source again.

Schema: `removed_sources(source_id TEXT PK, removed_at TEXT ISO8601)`.
Kit-ID "CorpusKitRemovedSources", version 1. No Bool columns; dates TEXT
ISO8601. `appendOnly` is false: a reactivation deletes the row.

**Swift:**

```swift
public actor RemovedSourceStore {
    public static let schemaDeclaration: SchemaDeclaration  // kit-ID "CorpusKitRemovedSources", v1
    public init(storage: any Storage)
    /// Record a removal (UPSERT on source_id PK). `now` is caller-supplied (determinism).
    public func markRemoved(_ sourceID: String, now: Date) async throws
    /// Reactivate: delete the removed row so future rebuilds include the source.
    /// `rowStore`: a transaction block's `txn.rowStore` when the call is part
    /// of a caller's block (PERSISTENCEKIT_SPEC B-2a); nil = the storage's own.
    public func clearRemoved(_ sourceID: String, into rowStore: (any RowStore)? = nil) async throws
    /// The full set of removed source IDs (the active-chunk filter reads this).
    public func removedIDs() async throws -> Set<String>
    /// Delete every removed-source row (used by Corpus.destroyRecallIndex()).
    public func deleteAll() async throws
}
```

**Rust:**

```rust
pub struct RemovedSourceStore { /* storage: Arc<dyn Storage> */ }
impl RemovedSourceStore {
    pub fn schema_declaration() -> SchemaDeclaration;  // kit-ID "CorpusKitRemovedSources", v1
    pub fn new(storage: Arc<dyn Storage>) -> Self;
    pub fn mark_removed(&self, source_id: &str, now_secs: i64) -> CorpusKitResult<()>;
    pub fn clear_removed(&self, source_id: &str) -> CorpusKitResult<()>;
    /// `clear_removed` through a transaction block's row store (PERSISTENCEKIT_SPEC B-2a).
    pub fn clear_removed_into(&self, source_id: &str, rows: &dyn RowStore) -> CorpusKitResult<()>;
    pub fn removed_ids(&self) -> CorpusKitResult<HashSet<String>>;
    pub fn delete_all(&self) -> CorpusKitResult<()>;
}
```

Both ports are at parity for standalone compatibility. A GLK-composed Corpus
does not open this content-lifecycle table; it derives active membership from
LocusKit changes and its own Drawer-keyed checkpoint/index state. A standalone
`Corpus` owns the `RemovedSourceStore` instance
internally and drives it through `remove` / `expunge` / `ingest` / `reindex` /
`destroyRecallIndex`; external callers do not hold a reference to it directly.
`removed_sources` is local recall state, not the replicated erasure record: that
is `CorpusErasureStore`, below.

### `CorpusErasureStore` (standalone erasure record, SPEC § 13.1)

The replicated record that a source was expunged (S-211, S-218 item 1, S-250). Each expunge writes
one immutable row, keyed by a UUID derived from the erasure namespace, the source and that
expunge's own stamp, carrying the stamp at full width. Written by `Corpus.expunge` through the
local transaction and by the inbound seam on receipt. A held id is a no-op; no row is updated in
place. A source's erasure frontier is the maximum stamp over its rows, folded on read. Never
deleted: re-ingest, `destroyRecallIndex` and a sync delete leave it in place.

Schema: kit-ID `"CorpusKitErasures"`, version 1, declared in the current version with no migration
step: `corpus_erasures(id UUID PK, source_id TEXT NOT NULL, physical_time INT NOT NULL,
logical_count INT NOT NULL, node_id INT NOT NULL)`. No Bool column and no wall-clock column;
presence of the row is the fact. A standalone `Corpus` declares it at open; the attached profile
lists `corpus_erasures` in `CorpusSchemaProfile.attachedExcludedTables` (Rust
`attached_excluded_tables()`), so an attached schema has no such table.

Key derivation (V1, S-250, S-255): `erasureUUID(for: sourceID, stamp:)` is the RFC 4122 version-5
UUID of the name `sourceID` US `physicalTime` US `logicalCount` US `nodeID` (base-10 ASCII; US is
U+001F), under the erasure namespace `92becb59e7eba5559c7d7551183ce0b8` (the first 16 bytes of
SHA-256 of `CorpusKit.erasureNamespace:`, raw, a literal constant in both ports). Golden: source
`source-S`, stamp (100, 0, 1) gives `691659ef-2f6e-59c5-8109-aeecb39d7d2f`. Stamps compare
lexicographically on (`physical_time`, `logical_count`, `node_id`); a chunk is covered iff its
stamp is at or before the folded frontier (V2).

**Swift**:

```swift
public actor CorpusErasureStore {
    public static let tableName: String                      // "corpus_erasures"
    public static let schemaDeclaration: SchemaDeclaration   // kit-ID "CorpusKitErasures", v1
    public init(storage: any Storage)
    /// The deterministic UUIDv5 row id of one source/stamp fact (V1).
    public static func erasureUUID(for sourceID: String, stamp: HLC) -> UUID
    /// The folded erasure frontier of a source (the maximum stamp over its held rows), or nil if
    /// the source is not erased. Throws `StorageError.backendUnavailable` when a held fact's stamp
    /// cannot be read.
    public func erasureStamp(sourceID: String) async throws -> HLC?
    /// One (sourceID, stamp) pair per held erasure row, ordered by source then stamp, so a source
    /// with several rows appears several times. Throws `StorageError.backendUnavailable` when a
    /// fact's source_id is not text or its stamp cannot be read.
    public func allErasures() async throws -> [(sourceID: String, stamp: HLC)]
    /// Record a local erasure as an ordinary local write, so sync queues it outbound. Inserts a row;
    /// a held id is a no-op. Returns the source's maximum frontier after the insert. No row-store parameter; the
    /// transaction form used by `Corpus.expunge` is internal.
    @discardableResult
    public func recordErasure(sourceID: String, stamp: HLC) async throws -> HLC
}
```

**Rust**:

```rust
pub struct CorpusErasureStore { /* storage: Arc<dyn Storage> */ }
impl CorpusErasureStore {
    pub fn schema_declaration() -> SchemaDeclaration;   // kit-ID "CorpusKitErasures", v1
    pub fn new(storage: Arc<dyn Storage>) -> Self;
    /// Folded frontier; `DecodingFailure` when a held fact is unreadable, `StoreUnavailable` on a storage error. Swift: `erasureStamp(sourceID:)`.
    pub fn erasure_stamp(&self, source_id: &str) -> CorpusKitResult<Option<HLC>>;
    /// One (source id, stamp) pair per held row, ordered by source id then stamp. Swift: `allErasures()`.
    pub fn all_erasures(&self) -> CorpusKitResult<Vec<(String, HLC)>>;
    /// Local write through the storage's row store; a held id is a no-op. Returns the source's maximum
    /// frontier after the insert. Swift: `recordErasure(sourceID:stamp:)`.
    pub fn record_erasure(&self, source_id: &str, stamp: HLC) -> CorpusKitResult<HLC>;
}
/// The deterministic UUIDv5 row id of one source/stamp fact (V1).
pub fn erasure_uuid(source_id: &str, stamp: HLC) -> Uuid;
```

The inbound sync-tagged merge is internal to each port.

### Sync engine state, pull and reconcile (S-259, S-256)

Implemented in both ports (SPEC § 13.9, § 13.10). The durable record is
`corpus_sync_engine_state` (`engine_kind` TEXT primary key; `initialization_state` TEXT,
`initializationIntent` or `initialized`), local and never replicated.

**Swift**:

```swift
public enum CorpusSyncEngineKind: Sendable { case cloudKit, federation }
public enum CorpusSyncEngineInitializationState: Sendable { case initializationIntent, initialized }
public actor CorpusSyncEngineStateStore {
    public static func openForStorage(storage: any Storage) async throws -> CorpusSyncEngineStateStore
    /// The recorded state for an engine kind, or nil if none. Throws when the record cannot be read.
    public func state(for kind: CorpusSyncEngineKind) async throws -> CorpusSyncEngineInitializationState?
}
extension CorpusKitSync {
    /// Records intent durably, runs the engine's normal public initialisation, then finalises to
    /// `initialized`. A re-enable never downgrades `initialized` (SPEC § 13.9).
    public static func enable(engine: any SyncEngine, kind: CorpusSyncEngineKind,
                              manifest: SyncManifest, storage: any Storage) async throws
    /// Runs the engine's pull, then reconciles erasure-derived state, and returns the exact
    /// `SyncReceipt`. Throws when the cleanup fails.
    public static func pull(engine: any SyncEngine, corpus: Corpus) async throws -> SyncReceipt
}
extension Corpus {
    /// Re-runs exact-ID derived cleanup for every covered chunk (SPEC § 13.8). Idempotent.
    public func reconcileErasureDerivedState() async throws
}
```

**Rust**:

```rust
pub enum CorpusSyncEngineKind { Federation }   // no CloudKit backend in Rust
pub enum CorpusSyncEngineInitializationState { InitializationIntent, Initialized }
pub struct CorpusSyncEngineStateStore { /* storage: Arc<dyn Storage> */ }
impl CorpusSyncEngineStateStore {
    pub fn open_for_storage(storage: &Arc<dyn Storage>) -> CorpusKitResult<Self>;
    /// CorpusKitSyncEngineState v1, only the composition's owned table.
    pub fn schema_declaration() -> SchemaDeclaration;
    pub fn state(&self, kind: CorpusSyncEngineKind) -> CorpusKitResult<Option<CorpusSyncEngineInitializationState>>;
}
impl CorpusKitSync {
    pub fn enable(engine: &mut dyn SyncEngine, kind: CorpusSyncEngineKind,
                  manifest: SyncManifest, storage: Arc<dyn Storage>) -> CorpusKitResult<()>;
    pub fn pull(engine: &mut dyn SyncEngine, corpus: &Corpus) -> CorpusKitResult<SyncReceipt>;
}
impl Corpus {
    pub fn reconcile_erasure_derived_state(&self) -> CorpusKitResult<()>;
}
```

Settled: the Swift engine parameter is `any SyncEngine`; the Rust state read is `state(kind)`; the
composition state lives in `Sources/CorpusKit/CorpusSyncEngineStateStore.swift` and
`rust/src/sync_engine_state_store/`; the state declaration is `CorpusKitSyncEngineState` version 1.
`recordErasure` / `record_erasure` return the source's maximum frontier after the insert;
`allErasures` / `all_erasures` return one pair per held fact, ordered by source then stamp, with a
source repeated once per fact. The Rust key is the two-argument free function `erasure_uuid`, the
counterpart of the Swift static `erasureUUID(for:stamp:)`. The generic `enable` and `pull`, the `cloudKit` kind included, are current APIs and are not blocked on
`ConvergenceKitCloudKitTestSupport`; only the real CloudKit engine and transport proof waits on it.
The Rust enable takes its manifest by value. The fence and outbox retirement in expunge and on receipt
are implemented in both ports (SPEC § 13.5); parity and caller-contract status is in SPEC § 13.10.

Under R-315, a read or write that reaches an unreadable or miskeyed stored erasure fact fails closed;
a refused write changes nothing. A source-scoped read (`erasureStamp` / `erasure_stamp`) or an inbound
chunk of that source under a key not already held reaches a corrupt fact stored under that source (a
held key is a write-once no-op that returns before the erasure check). Whole-table reads (`allErasures` /
`all_erasures`) and a fresh Corpus open reach every fact. A requested-key write (`recordErasure` /
`record_erasure`) also reaches the row occupying that key, even when a source-scoped read does not.
Swift returns `StorageError.backendUnavailable` (CorpusErasureStore+StoredFact.swift:8, 18, 25); Rust public
operations return `CorpusKitError::DecodingFailure` (erasure_store/stored_fact.rs:10, 12, 18), and the inbound seam
returns `StorageError::BackendError` carrying the DecodingFailure text (inbound_sync_storage/corpus_error.rs:5-6).
Rust maps storage errors to `StoreUnavailable` (store_unavailable.rs:6-7). This case requires storage
corruption: the inbound seam refuses malformed `corpus_erasures` rows with `ConstraintViolation`
before storage, and local writes use typed columns.

### `CorpusInboundSyncStorage` (inbound sync seam, SPEC § 13.4)

`CorpusInboundRowStore.countGrouped` / `InboundRows::count_grouped` forwards
the table, grouping key and optional predicate unchanged to the base row store.

The standalone sync composition primitive (S-218 item 7): a `Storage` that wraps
the standalone storage, the storage a sync engine is handed. Every call forwards
unchanged to the wrapped storage except two: the row store (Swift `rowStore`, Rust
`row_store()`) and `transaction()` hand back a row store that applies the rules
below, over the wrapped storage's own row store or, inside a transaction block, over
that transaction's. The forwarded calls include the no-tables fact
(Swift `hasNoTables()`, Rust `has_no_tables()`): the wrapper returns the wrapped
storage's answer, or its error, unchanged, never the protocol default's
`featureGated` refusal (S-243, S-499 item 4); the bulk-write bracket with
options (Swift `withBulkWrites(options:_:)`, Rust `with_bulk_writes_options`),
which forwards its options unchanged; the index-drop window (Swift
`withIndicesDropped(_:_:)`, Rust `with_indices_dropped`), which opens the wrapped
storage's own window, where the protocol default runs the body and drops no
index; the audit-table probe (Swift `auditTableExists()`, Rust
`audit_table_exists()`), which returns the wrapped storage's answer, or its
error, never the default's `featureGated` refusal; and the WAL checkpoint (Swift
`checkpointWAL(mode:)`, Rust `checkpoint_wal`), which passes the mode unchanged
and returns the wrapped storage's result, or its error, never the default's
`noWAL`. The rules apply to the sync-tagged
writes (`insertSync` / `upsertSync` / `deleteSync`; Rust `insert_sync` /
`upsert_sync` / `delete_sync`) and hold whether the engine inserts or upserts:

- Keys: a chunk or erasure `id` is accepted only as a typed UUID or the canonical
  36-character hyphenated text in either case; any other `id` (braced, simple or
  `urn:uuid:` text, other text, another type, absent) is refused with nothing
  written (Swift `StorageError.constraintViolation`, Rust `ConstraintViolation`).
  An accepted `id` is stored as the typed UUID (Swift `.uuid`, Rust
  `TypedValue::Uuid`), never as the spelling it arrived in: canonical text in upper,
  lower or mixed case is parsed to the UUID first. The held-id lookup (write-once,
  the erasure insert) and the stamp-bounded scrub match by that typed UUID, so two
  spellings of one UUID are one row.
- `chunks` insert or upsert, checked in this order: the `id` form (Keys, above);
  engine lifecycle, using the actual transaction row store and wrapped base storage identity;
  write-once, where a held `id` (matched as the typed UUID, whatever spelling the
  write carries) changes nothing and the write returns normally; the source, where a
  `source_id` that is missing or not text is refused with the constraint-violation
  error and nothing written; then coverage, where a chunk of an erased source covered
  by the folded erasure frontier (V2), or whose stamp columns cannot be read, is stored
  with `text` `""` and `content_hash` NULL, every other column as received, and a
  held erasure fact stored under that source that is unreadable or miskeyed fails the write with nothing written (R-315:
  Swift `StorageError.backendUnavailable`, CorpusErasureStore+StoredFact.swift:8, 18, 25; Rust
  `StorageError::BackendError` carrying the `DecodingFailure` text, inbound_sync_storage/corpus_error.rs:5-6); otherwise it is stored as received. `corpus_metadata` is not
  touched; every `Corpus` open recomputes the roots, in both ports. An unresolved intent,
  unreadable lifecycle or initialized-but-unbound instance returns an operational refusal
  (Swift `StorageError.backendUnavailable`, CorpusSyncEngineStateStore.swift:31, 65; Rust
  `StorageError::BackendUnavailable`, sync_engine_state_store/states_in.rs:10, 15, initialized_engines_in.rs:21, 26, operational.rs:3-4), even for a
  held-id-only duplicate; malformed id refusal precedes lifecycle validation.
- `corpus_erasures` insert or upsert: refused with nothing written (Swift
  `StorageError.constraintViolation`, Rust `ConstraintViolation`) when `id` is not
  `erasureUUID(source_id, stamp)` for the row's own stamp (typed, or its canonical text in
  either case), when `source_id` is missing or not text, or when a stamp column is missing or
  not an integer, or `logical_count` / `node_id` is outside 32 bits. Otherwise the row is stored
  under the typed UUID (Keys, above) if its id is absent; a held id changes nothing and the write
  returns normally (S-250). The stamp-bounded scrub then runs for that source with the folded
  frontier, also after a no-op write, and the `corpus_metadata` row is always written, with a NULL
  root when no unscrubbed chunk remains, in one transaction where the storage offers one. The folded
  frontier then raises the wrapped storage's shared estate chunk clock (Swift
  `EstateHLCClock.shared(storage:)`, Rust `EstateClocks::shared`) to at least that stamp, never
  lowering it (SPEC § 13.1, clock floor).
- Conflict target: a `chunks` or `corpus_erasures` upsert conflicts on `id` whatever
  conflict columns the caller names (Swift `conflictColumns`, Rust
  `conflict_columns`; `["source_id"]`, `[]` or any other list), so no caller-chosen
  column can select another held row and replace it. A row under a new key is stored
  beside the held rows, which are unchanged; a row under a held key meets only the
  rules above (write-once for a chunk, insert-if-absent for an erasure).
- `corpus_erasures` delete: a no-op returning 0 rows.
- Table names: sync-tagged writes match `chunks` and `corpus_erasures` in any ASCII letter case
  and apply their rules under the canonical lower-case name. `chunks` deletes are forwarded under
  `chunks`; other table names are forwarded unchanged.

Clock floor at open (SPEC § 13.1): the chunk-clock seed is the maximum over the
`chunks` and `corpus_erasures` stamps (`selectChunkSeed` / `select_chunk_seed`), so
no chunk stamped after an open is at or before a held erasure. A raise that lands
while the clock is unseeded is remembered and installed with the seed (the greater
of the persisted seed and the floor). Rust `Corpus` also raises the live clock to the current
source frontier before allocation; sharded import raises the captured frontiers of input sources
before any import stamp. Expunge floors on held source facts and chunks, including when no chunks
exist. Canonical admission rechecks the source frontier and stores a newly covered physical insert
scrubbed under its allocated id and HLC, excluding it from counts and derived inputs; it does not
remint or retry (SPEC § 13.1).

`CorpusKitSync.enable` supplies the seam through normal public engine initialization; no shipping
standalone application composer invokes that primitive. Both expunge and inbound erasure apply
retire the exact covered keys through each recorded initialized engine's public outbox and fence
APIs, inside the erasure transaction (S-256; SPEC § 13.5). Real CloudKit proof remains pending
(SPEC § 13.10).

**Swift:**

```swift
public final class CorpusInboundSyncStorage: Storage {
    // Forwards every Storage requirement to the wrapped storage; its rowStore
    // applies the rules above to the sync-tagged writes.
}
// Entry: CorpusKitSync.inboundStorage(wrapping: any Storage) -> CorpusInboundSyncStorage (§ 3)
```

**Rust:**

```rust
pub struct CorpusInboundSyncStorage { /* base: Arc<dyn Storage> */ }
impl CorpusInboundSyncStorage {
    /// The composition entry: wrap the standalone storage.
    pub fn new(storage: Arc<dyn Storage>) -> Self;
}
impl Storage for CorpusInboundSyncStorage { /* forwards; row_store() applies the rules above */ }
```

---

The Rust `TrainableEmbeddingBasis` trait gains an additive
`reconstruct_trainable_basis(&self, basis) -> Result<Box<dyn TrainableEmbeddingBasis>>`
sibling of `reconstruct_basis` (the trainable-returning reconstruct the Corpus
needs to rebuild a fresh provider for `reindex`/first-ingest, since Rust has no
runtime trait-object downcast and `train_on_corpus` is additive). Swift gets this
for free via its runtime `as? TrainableEmbeddingBasis` cast on the reconstructed
provider, so no Swift protocol change is required.

---

## § 7.1 — Selected stored signal (attached engine)

The whole-record dense extension exposes one-provider reads with caller-admitted
canonical source IDs. These APIs do not change the legacy all-provider methods.
Behavior is specified by B-16d in `CORPUSKIT_SPEC.md`.

```swift
public func queryStoredSignal(
    query: String, modelID: String, limit: Int,
    within: Set<CorpusContentID>
) async throws -> (
    generation: String?, outcome: FloatLaneOutcome, incompleteGeneration: Bool
)?

public enum StoredSignalReadError: Error, Sendable {
    case generationChanged
}
```

```rust
pub fn query_stored_signal(
    &self, query: &str, model_id: &str, limit: usize,
    within: &HashSet<CorpusContentId>,
) -> CorpusKitResult<Option<(Option<String>, FloatLaneOutcome, bool)>>;
```

`nil` / `None` means the named provider cannot be selected. The tuple's generation
is its captured current basis digest, absent if unpublished; the boolean reports
whether `within` contains sources outside that basis's coverage. Admission and
basis coverage precede top-k. Swift throws `StoredSignalReadError.generationChanged`
if the basis changes during the read; Rust returns `CorpusKitError::StoreUnavailable`
with the generation-change reason. Neither port substitutes another provider.
The selected outcome retains ordinary float-lane missing/vocabulary/error states.

Swift's API lives in `CorpusKitWholeRecordDense`; Rust's twin is in
`content_engine/float_lane.rs`. The product consumer is GLK's independent signal
reader. No scoped-build, alternate-precision or direct-span API is implied.

## § 7.5: ModelDirectoryResolver

`ModelDirectoryResolver` (Swift) / `model_dir_for` (Rust) locates the
encoder model directory for a given model ID. W2's `SpanEncoderFactory`
calls it at session startup; nil means model absent and recall runs
lexical-only.

**Search order (Swift: 3 slots):**
1. `<dataDirectory>/models/<modelID>/`: the configured directory
2. Bundle resources `<modelID>/` directory: the Mootx01-App targets' resource, or a test bundle (Apple only)
3. the installed share, `<install dir>/../share/mootx01/models/<modelID>/`, from `MootProductIdentity.InstalledShare`

**Search order (Rust: 2 slots):**
1. `<dataDirectory>/models/<modelID>/`: the configured directory
2. the installed share, from `moot_product_identity::installed_share`

The installed share comes from the resolver the encoders and the fact extractor share (INSTALLER_INTERFACE
§ The installed share): the install directory is the executable's directory after
links are resolved, or, for an executable at `<X>.app/Contents/MacOS/<exe>` (the daemon
provider bundle), the directory holding `<X>.app`. No path inside an app bundle is a
share candidate.

**Integrity:** `vocab.txt` sha256 is verified against `EncoderModelSeed.tokenizerHash`
for the named model. A mismatch returns nil and logs one line. The large model
weights are NOT re-hashed at resolve time (sealed by the build pipeline).

**Required files:** a slot passes when its `vocab.txt` hash matches and one complete
file set for the model is present.
- Swift (one runtime, Core AI): `vocab.txt` and the Core AI assets (directories). A span encoder has either of two complete sets: the two-asset form `<artifact>-embed.aimodel` + `<artifact>-encode.aimodel` (fp16: inputs `input_hi`/`input_lo` from `TokenIDSplit.hiLo`, embed then encode, pooled `[R, dim]`) or the one asset `<artifact>.aimodel` (Int16 `input_ids`). When both sets are present the two-asset form is used; when neither set is complete the load throws `modelUnavailable`. `<artifact>` is `ArcticEmbedS` for `arctic-embed-s-w60` and `MiniLM-L6-v2` for `minilm-l6-v2-w60` (`Encoder/spanArtifactName.swift`). The cross encoder needs both `<artifactName>-embed.aimodel` and `<artifactName>-encode.aimodel` (`CrossEncoderProfile.artifactName`).
- Rust, ONNX Runtime: `vocab.txt` and the graph directory `<artifact>/` (the manifest's
  `onnx_dir`): `ArcticEmbedS` for `arctic-embed-s-w60`, `MiniLM-L6-v2` for `minilm-l6-v2-w60`, `MsMarcoMinilmL6CrossV1`
  (`CrossEncoderProfile::artifact_name()`) for `ms-marco-minilm-l6-cross-v1`.

Rust checks the model's one set without reading `MOOTX01_ENCODER_RUNTIME`; the factory
picks the runtime later, and a directory without that runtime's files is its
`ModelUnavailable` (CORPUSKIT_SPEC § 12.5a).

In both ports a load whose compute walk finds no rung to run the model on ends
`modelUnavailable` / `ModelUnavailable` `"<model id>: <reasons>"`. Outside a
compile-ahead capture, a rung whose compiled entry is missing is skipped with the
reason `<unit>: compiled entry missing; not compiled at use` and nothing is queued;
inside one, Swift lets ModelRuntimeKit's `ModelCompileAhead.Waiting` through
(CORPUSKIT_SPEC § 12.2, § 12.5a).

### Swift

```swift
// In CorpusKitProviders:
public enum ModelDirectoryResolver {
    /// Returns the model directory URL, or nil when absent or vocab sha256 mismatches.
    /// `executableURL` overrides `InstalledShare.currentExecutableURL` for the installed
    /// share (slot 3); injectable in tests to exercise an install layout without a real binary.
    public static func encoderModelDirectory(
        for modelID: String,
        dataDirectory: URL,
        bundle: Bundle = .main,
        executableURL: URL? = nil
    ) -> URL?
}

// Seed constants for the bundled arctic-embed-s-w60 model. Two consumers, both
// through one GeniusLocusKit seam (GENIUSLOCUSKIT_INTERFACE 3.2.0): the activation
// path seeds the active `encoder_models` row from them at open, and the
// `mootx01 upgrade` backfill seeds it over a closed estate.
public enum EncoderModelSeed {
    public static let modelID: String         // "arctic-embed-s-w60"
    public static let modelVersion: String    // "e596f507467533e48a2e17c007f0e1dacc837b33"
    public static let dim: Int                // 384
    public static let queryPrefix: String     // "Represent this sentence for searching relevant passages: "
    public static let docPrefix: String       // ""
    public static let pooling: String         // "cls"
    public static let tokenizerHash: String   // sha256(vocab.txt)
    public static let windowWords: Int        // 60
    public static let overlapDivisor: Int     // 2
    public static let maxSpans: Int           // 32
    public static let maxSequence: Int        // 512
}
```

### Rust

```rust
// In corpus-kit-providers:
/// Returns Some(PathBuf) for a verified model directory, None otherwise.
pub fn model_dir_for(model_id: &str, data_dir: &Path) -> Option<PathBuf>;
```

### Concordance

| Concept | Swift | Rust | Status |
|---|---|---|---|
| Model directory resolution | `ModelDirectoryResolver.encoderModelDirectory(for:dataDirectory:bundle:executableURL:)` | `model_dir_for(model_id, data_dir)` | Confirmed |
| Installed share | slot 3: `InstalledShare` | slot 2: `installed_share` | Confirmed |
| Injected executable | `encoderModelDirectory(...executableURL:)` (public parameter) | private `model_dir_for_executable` (the unit tests' seam) | Confirmed |
| Seed constants | `EncoderModelSeed.*` | compile-time constants in `model_directory_resolver` | Confirmed |
| Required files | span: `<artifact>-embed.aimodel` + `<artifact>-encode.aimodel` + `vocab.txt`, or `<artifact>.aimodel` + `vocab.txt` (either complete set); the cross encoder `<artifactName>-embed.aimodel` + `<artifactName>-encode.aimodel` + `vocab.txt` (one runtime) | the model's one set: `vocab.txt` + `<artifact>/` (ONNX) | Confirmed |

---

## § 8: Examples

The example below exercises standalone CorpusKit's 1.0 compatibility surface.
GLK composition uses the § 1.1 attached-content surface and does not call
`Chunker`, `BundleStore`, or `HybridRecall.recall` directly.

```swift
import CorpusKit
import CorpusKitProviders

// 1. Preview a whole sequence without persisting its call-local stamps.
var previewHLC = HLCGenerator(nodeID: 1)
let preview = try Chunker.chunk(text: document, sourceID: "doc-42",
    now: now, hlcGenerator: &previewHLC)  // throws counterExhausted only at the true top

// 2. Persist through a Corpus configured over storage, using its estate clock.
try await corpus.ingest(document, sourceID: "doc-42", now: now)
let bundle = BundleStore(storage: storage)
let chunks = try await bundle.chunksForSource("doc-42")
let bm25 = BM25Index(tokenizer: DeterministicTokenizer())
await bm25.index(chunks)

// 3. Embed the query with a model-tagged provider, then recall.
let provider = MiniLMTextProvider(inference: runMiniLM)
let probe = try await provider.embed("how does overlap work?")
let hits = try await HybridRecall.recall(
    probe: probe, query: "how does overlap work?",
    modelID: provider.modelID, limit: 10,
    vectorStore: vectorStore, bm25: bm25, bundleStore: bundle)
```

---

## § 9: Swift/Rust Concordance

One row per public concept. Each Swift symbol and Rust symbol is a real
top-level public declaration found in source (file:line cited). The
shape rule states how (if at all) the two ports are allowed to differ.
The test/vector binding names the conformance/parity test that proves
Swift == Rust for that concept.

Status legend: **Confirmed** = both present and test-bound;
**Accepted target** = normative 1.1 surface awaiting implementation;
**Exempt** = platform or build-feature binding with no counterpart in the other port by design (R-241);
**Not present in code** = this interface describes it and neither port declares it.

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Status |
|---|---|---|---|---|---|---|
| Canonical content identity | `CorpusContentID` (`CorpusContentID.swift:9`) | `CorpusContentId` (`content/corpus_content_id.rs:4`) | public alias / pub alias | String identity; GLK value is exactly `Drawer.id`; non-empty, no U+001F | `CorpusContentBoundaryTests.swift` / `content_boundary_tests/` | Confirmed |
| Content source | `CorpusContentSource` (`CorpusContentSource.swift:30`) | `CorpusContentSource` (`content/corpus_content_source.rs:11`) | public protocol / pub trait | read-by-id (single and batch), cursor-paged changes, deterministic live-id enumeration; the cursor is an opaque `String` in both ports | `CorpusContentBoundaryTests.swift` / `content_boundary_tests/` | Confirmed |
| Standalone content store | `CorpusContentStore` (`CorpusContentStore.swift:11`) | `CorpusContentStore` (`content/corpus_content_store.rs:9`) | public protocol / pub trait | extends source with `put`/`remove`; conformer `CorpusDocumentStore`; unavailable in attached mode | `CorpusContentBoundaryTests.swift` / `content_boundary_tests/` | Confirmed |
| Index-unit policy | `CorpusIndexUnitPolicy` (`CorpusIndexUnitPolicy.swift:5`) | `CorpusIndexUnitPolicy` (`schema_profile/corpus_index_unit_policy.rs:5`) | public enum / pub enum | `wholeContent` in every build; `tokenWindows` only under trait `StandalonePassages` / feature `standalone-passages`, standalone-only | `CorpusContentBoundaryTests.swift` / `content_engine_tests/` | Confirmed |
| Canonical recall result | `CorpusContentHit` (`CorpusContentHit.swift:18`) | `CorpusContentHit` (`content_engine/corpus_content_hit.rs:7`) | public struct / pub struct | identical canonical content id, fused score, optional keyword and vector scores, optional range evidence (`CorpusEvidence`, `CorpusEvidence.swift:19` / `content_engine/corpus_evidence.rs:6`) | `DualTextIndexingTests.swift`, `SSCFactsBM25Tests.swift` / `content_engine_tests/` | Confirmed |
| Operating mode and configuration | `CorpusOperatingMode`, `CorpusContentConfiguration` (`CorpusOperatingMode.swift:5`, `CorpusContentConfiguration.swift:8`) | `CorpusOperatingMode`, `CorpusContentConfiguration` (`schema_profile/corpus_operating_mode.rs:5`, `schema_profile/corpus_content_configuration.rs:10`) | public enum + struct / pub enum + struct | validating constructor rejects attached + passages and bad windows before any write; Swift stored `let` fields ↔ Rust private fields with accessors | `CorpusContentBoundaryTests.swift` / `content_engine_tests/` | Confirmed |
| Content engine | `CorpusContentEngine` (`CorpusContentEngine.swift:55`) | `CorpusContentEngine` (`content_engine.rs:224`) | public actor / pub struct | Swift `actor` + `async throws` + `now: Date` ↔ Rust struct + sync `CorpusKitResult` + `now_millis`; verb pairing in § 1.1 "Engine verbs". Swift `rebuildAfterPhysicalRemoval` is Swift-only by ruling R-71, an accepted difference and not a gap (§ 1.1). Known gaps: Rust `reindex` has no lane scope; Rust `train_trainable_slots` has no budget or bounded-id parameters. | `CorpusContentEngineTests.swift`, `SharedContentCharacterizationTests.swift` / `content_engine_tests/`, `shared_content_characterization_tests/` | Confirmed (gaps listed) |
| Index job payload | `ContentIndexJob` (`ContentIndexJob.swift:20`) | `ContentIndexJob` (`content_engine/content_index_job.rs:8`) | public struct / pub struct | identity, revision, digest, cursor; never text; Codable keys ↔ serde keys are the cross-port wire contract | `ContentDrainBusyStoreTests.swift` (`busyStoreLeavesJobPending`: enqueue/drain JSON round trip) / `content_engine_tests/` | Confirmed |
| Chunk | `Chunk` (`Chunk.swift:30`) | `Chunk` (`chunk.rs:40`) | public struct / pub struct | identical fields; idiom: Swift `UUID`/`Int`/`[String:String]` ↔ Rust `Uuid`/`usize`/`BTreeMap`; content-addressed v5 id | `ChunkTests.swift` / `chunk_tests.rs` | Confirmed |
| ScoredChunk | `ScoredChunk` (`ScoredChunk.swift:9`) | `ScoredChunk` (`chunk/scored_chunk.rs:7`) | public struct / pub struct | identical; Swift `Float`/`Float?` ↔ Rust `f32`/`Option<f32>` | `ChunkTests.swift` / `chunk_tests.rs` | Confirmed |
| ChunkerConfiguration | `ChunkerConfiguration` (`ChunkerConfiguration.swift:7`) | `ChunkerConfiguration` (`chunker/chunker_configuration.rs:4`) | public struct / pub struct | identical; defaults 800/100/true (Swift default-arg init / Rust `Default`) | `ChunkerTests.swift` / `chunker_tests.rs` | Confirmed |
| Chunker (namespace) | `Chunker` (`Chunker.swift:23`), `Chunker.chunk` (`Chunker.swift:43`) | `chunk` (`chunker/chunk.rs:25`) / `chunk_with_default_hlc` (`chunker/chunk_with_default_hlc.rs:10`) | public enum (caseless) / pub fn | Sanctioned stateless-namespace idiom; both main chunk functions require caller instant and mutable generator, with logical carry (I-26). Both throw / return `CorpusKitResult` at the true top (`counterExhausted`) and leave the generator unchanged; neither traps (6.0.0, S-187). Rust's default helper owns a fresh whole sequence, previews/tests only, never estate writes; it has no production caller and no Swift twin, and its binding is the Rust test named here. | `ChunkerTests.swift` / `chunker_tests.rs` (`chunk_with_default_hlc_matches_chunk_over_a_fresh_generator_and_restarts_per_call`: same chunks as `chunk` over a fresh node-1 generator at the same `now`, stamps start at (now, 0, 1) and ascend, each call restarts at (now, 0, 1)); `chunk_clock_vectors.json` | Confirmed |
| BM25Parameters | `BM25Parameters` (`Engine/BM25Parameters.swift:8`) | `BM25Parameters` (`engine/bm25_weighting/bm25_parameters.rs:5`) | public struct / pub struct | identical; defaults k1=1.5, b=0.75; Swift `Double` ↔ Rust `f64` | `BM25Tests.swift` / `bm25_tests.rs` | Confirmed |
| BM25Index | `BM25Index` (`BM25Index.swift:27`) | `BM25Index` (`bm25_index.rs:36`) | public actor / pub struct | Swift `actor` (async isolation) / Rust owned state with `&mut self` mutators, `&self` reads: sanctioned actor↔owned-state seam; verbs `index`↔`index_documents`, `topK`↔`top_k`, `remove`, `documentCount`↔`document_count` | `BM25Tests.swift` / `bm25_tests.rs` | Confirmed |
| BundleStore | `BundleStore` (`BundleStore.swift:32`) | `BundleStore` (`bundle_store.rs:59`) | public actor / pub struct | Swift `actor` over `Storage` / Rust `Arc<dyn Storage>`; Swift `async throws` ↔ Rust sync `CorpusKitResult`; Rust adds `open()` (schema apply). The `chunks` table is not declared `appendOnly`: the stamp-bounded scrub clears verbatim text and `content_hash` in covered chunks on expunge and recomputes its root, which is NULL once every row is scrubbed (SPEC I-2, I-13, § 13.2); the stamp-bounded form is `scrubText(sourceID:coveredBy:)` ↔ `scrub_covered(source_id, erasure)` (`Int` ↔ `usize`, no row-store parameter; the Swift transaction form is internal); the store exposes no row delete, and a removed source is suppressed from recall through `RemovedSourceStore`. Insert is idempotent (the first write of an id wins) and takes the write's instant (`insert(_:now:into:)` / `insert(chunks, now_millis)` / `insert_into(chunks, now_millis, rows)`, 6.0.0, S-187). The `chunks` table carries `physical_time`, `logical_count`, `node_id` (NOT NULL, full-width; I-26) and index `idx_chunks_hlc` on them; `deriveChunkHLC(packed:createdAt:now:)` / `derive_chunk_hlc(packed, created_at_millis, now_millis)` provide the pure upgrade backfill derivation (§ 3) | `BundleStoreTests.swift` / `bundle_store_tests/` | Confirmed |
| HybridRecallConfiguration | `HybridRecallConfiguration` (`HybridRecallConfiguration.swift:5`) | `HybridRecallConfiguration` (`hybrid_recall/hybrid_recall_configuration.rs:4`) | public struct / pub struct | identical; defaults 0.6/0.4/60/off; Swift `Double`/`Double?` ↔ Rust `f64`/`Option<f64>` | `HybridRecallTests.swift` / `hybrid_recall_tests.rs` | Confirmed |
| HybridRecall (namespace) | `HybridRecall` (`HybridRecall.swift:21`) | `recall` free fn (`hybrid_recall/recall.rs:42`) | public enum (caseless) / pub fn | Swift caseless-enum namespace `HybridRecall.recall` / Rust free function: sanctioned stateless-namespace idiom; Swift `async throws` ↔ Rust sync `CorpusKitResult` (no async runtime) | `HybridRecallTests.swift` / `hybrid_recall_tests.rs` | Confirmed |
| Tokenizer | `Tokenizer` (`Tokenizer.swift:10`) | `Tokenizer` (`tokenizer.rs:13`) | public protocol / pub trait | identical surface; Swift protocol-extension default `keywordTokens` ↔ Rust trait default delegating to `default_keyword_tokens`; idiom `vocabID`↔`vocab_id`, `Int32`↔`i32` | `TokenizerTests.swift` / `tokenizer_tests.rs` | Confirmed |
| Word ranges | `Spanner.wordRanges(_:)` (`Encoder/Spanner.swift:87`) | `spanner::word_ranges` (`encoder/spanner/word_ranges.rs:13`) | public static / pub fn | Swift caseless-enum namespace / Rust module free function; both return the UTF-8 byte range of each `words(content)` token in the original content (Swift `[Range<Int>]` ↔ Rust `Vec<Range<usize>>`), built on the same scan as `defaultKeywordTokens` / `default_keyword_tokens` (§ 10 "Word ranges") | `WordRangesFixtureTests.swift` / `word_ranges_fixture_tests.rs`, `Tests/SharedVectors/word_range_vectors.json` | Confirmed |
| CorpusKitSync | `CorpusKitSync` (`CorpusKitSync.swift:16`) | `CorpusKitSync` (`sync_manifest.rs:11`) | public enum (caseless) / pub struct | Swift caseless-enum namespace / Rust unit struct: sanctioned stateless-namespace idiom; both expose `manifest(...)→SyncManifest` (ConvergenceKit's type), two tables (`chunks`, `corpus_erasures`) at `schemaVersion` 2 (7.0.0, S-211); Swift adds `inboundStorage(wrapping:)`, whose Rust twin is `CorpusInboundSyncStorage::new` | `SyncManifestTests.swift`, `CorpusErasureSyncTests.swift` / `hybrid_recall_tests.rs` (manifest exercised), `corpus_erasure_tests/` | Implemented in both ports |
| Erasure record store | `CorpusErasureStore` (`CorpusErasureStore.swift`) | `CorpusErasureStore` (`erasure_store/`, re-exported from `lib.rs`) | public / pub | table `corpus_erasures` (kit-ID `"CorpusKitErasures"` v1, no migration step, no Bool, no wall-clock column); one immutable row per expunge, a held id a no-op (S-250); reads `erasureStamp(sourceID:)` ↔ `erasure_stamp(source_id)` (folded frontier, `HLC?` ↔ `Option<HLC>`) and `allErasures()` ↔ `all_erasures()` (one pair per row, ordered by source then stamp), both failing with an operational error (Swift `StorageError.backendUnavailable`; Rust `DecodingFailure` for an unreadable fact, `StoreUnavailable` for storage errors); local write `recordErasure(sourceID:stamp:)` ↔ `record_erasure(source_id, stamp)` (returns the source's maximum frontier); never deleted; excluded from the attached profile (SPEC § 13.1) | `CorpusErasureSyncTests.swift` / `corpus_erasure_tests/` (V2, G4, G6, G10, R5; V3 checks immutable rows and their folded maximum) | Implemented in both ports |
| Erasure key | `CorpusErasureStore.erasureUUID(for:stamp:)` (static) | `erasure_uuid(source_id, stamp)` (free fn) | public static / pub fn | UUIDv5 over the erasure namespace (raw bytes `92becb59e7eba5559c7d7551183ce0b8`, the first 16 bytes of SHA-256 of `"CorpusKit.erasureNamespace:"`) and the name `sourceID US physicalTime US logicalCount US nodeID`; one row per expunge; the one-argument form is removed | V1 `source-S` at (100, 0, 1) → `691659ef-2f6e-59c5-8109-aeecb39d7d2f`; `Tests/SharedVectors/corpus_erasure_identity_vectors.json` e1 to e7 | Implemented in both ports |
| Inbound sync seam | `CorpusInboundSyncStorage` (`CorpusInboundSyncStorage.swift`), entry `CorpusKitSync.inboundStorage(wrapping:)` | `CorpusInboundSyncStorage` (`inbound_sync_storage/`, re-exported), entry `CorpusInboundSyncStorage::new(storage)` | public final class / pub struct | a `Storage` over the standalone storage; the id, write-once, source, coverage and conflict-target rules of SPEC § 13.4, with the erasure rule now the derived-id check, a held id as a no-op (S-250) and the bounded scrub on the folded frontier; no production composer (S-218 item 7) | `CorpusErasureSyncTests.swift` / `corpus_erasure_tests/` (G1 to G7, G7b, G11, G12, R2, R4 to R6, K1, M2; G13 refuses a key that does not match the fact's own source and stamp) | Implemented in both ports |
| Standalone expunge | `Corpus.expunge(sourceID:now:)` | `Corpus::expunge(source_id, now_millis)` | public / pub | `now: Date` ↔ `now_millis: i64`, no default; in one transaction in both ports raises the chunk clock over held source stamps (Rust includes the held erasure frontier even with no chunks), mints, writes the erasure row (immutable, S-250), fences the covered keys of each recorded initialised engine (S-256, both ports), scrubs (every held chunk) and recomputes the root; then removes from recall with `removed_at` = `now`; the mint fails with `counterExhausted` ↔ `CounterExhausted`, nothing written, only when a logical carry needs physical time past `Int64.max` (a held chunk at physical `Int64.max` with a logical count below 65535 still has a successor); no wall-clock read; no production caller (7.0.0; SPEC B-15) | `CorpusErasureSyncTests.swift` / `corpus_erasure_tests/` (G8, G14, R2; K1 local expunge: Swift `k1TextSpelledChunkKeysAreStoredTypedAndScrubbed` ↔ Rust `k1_text_spelled_chunk_keys_are_stored_typed_and_scrubbed`; the single transaction: Swift `k2ExpungeIsOneTransactionWithTheScrub` (K2) ↔ Rust `k2_expunge_is_one_transaction_with_the_scrub` (K2)) | Implemented in both ports |
| CorpusKitError | `CorpusKitError` (`CorpusKitError.swift:6`) | `CorpusKitError` (`error/corpus_kit_error.rs:4`) | public enum / pub enum | the same fourteen cases in both ports: the six 1.0 cases, `drainTimeout`, `counterExhausted` / `CounterExhausted` (6.0.0; the chunk clock's only refusal, and the queue clock's at the generator's top, SPEC I-26), `ingestAccountingMaintenanceRequired` / `IngestAccountingMaintenanceRequired` (6.1.0; the accounting foundation's typed guard, SPEC B-14), `notTrainable`, `attachedModeViolation`, `invalidConfiguration`, `staleRevision`, `retrainingSkipped`. `drainTimeout(pending: Int, inFlight: Int)` (`CorpusKitError.swift:17`) ↔ `DrainTimeout { pending: usize, in_flight: usize }` (`error/corpus_kit_error.rs:13`), the encode drain's no-progress case (SPEC B-31); `is_store_busy()` is false for it. Both ports give the same text for every case: Swift `CustomStringConvertible` (`CorpusKitError+Description.swift`), Rust `Display` (`error/corpus_kit_error.rs:41`); Rust adds the `Error` impl and `is_store_busy()`. The described `contentUnavailable` and `migrationIncomplete` cases are not present (§ 4) | `ContentDrainBusyStoreTests.swift`, `SharedVectorStoreTests.swift` / `content_engine_tests/`; `drainTimeout`: `ContentDrainProgressTests.swift` / `content_engine_queue/tests/drain_await.rs` (`maps_timeout_depths`, `preserves_other_error`); text: `descriptionMatchesSharedVectors`, `sharedVectorCoverage` (`CorpusKitErrorTests.swift`) / `description_matches_shared_vectors`, `shared_vector_coverage` (`corpus_kit_error_text_tests.rs`), over `corpus_kit_error_text_vectors.json` | Confirmed |
| CorpusKitResult | (Swift uses `async throws`) | `CorpusKitResult` (`error/corpus_kit_result.rs:5`) |/ pub type alias | Rust `Result<T, CorpusKitError>` alias ↔ Swift typed `throws`: sanctioned error-channel idiom (Swift has no Result-alias surface) | `chunk_tests.rs` / `corpus_tests/` (result threaded through) | Confirmed |
| EmbeddingModel selector | `EmbeddingModel` (`EmbeddingModel.swift:42`) | `EmbeddingModelConfig` (`corpus/embedding_model_config.rs:15`) | public enum / pub enum | paired cases `deterministic`/`randomIndexing`/`lsa` ↔ `Deterministic`/`RandomIndexing`/`Lsa`; Swift-only `nlEmbedding`/`nlContextualEmbedding` (`#if canImport(NaturalLanguage)`, R-241); Rust-only `Pretrained` (R-241). The described `miniLM`/`mpNet`/`embeddingGemma` host-inference cases are not present (§ 7) | `CorpusTests.swift` / `corpus_tests/` | Confirmed (paired cases) |
| Corpus | `Corpus` (`Corpus.swift:75`) | `Corpus` (`corpus/corpus_struct.rs:21`) | public actor / pub struct | Swift `actor` (`init async throws`) / Rust `struct` (`open()`, `inverted_index: Arc<InvertedIndexStore>`, the storage's shared keyword store); Swift `async throws`+`Date` ↔ Rust sync `CorpusKitResult`+`now_millis`: sanctioned actor↔owned-state + async↔sync seam | `CorpusTests.swift` / `corpus_tests/` | Confirmed |
| DeterministicTokenizer | `DeterministicTokenizer` (`DeterministicTokenizer.swift:14`) | `DeterministicTokenizer` (`rust/providers/src/deterministic_tokenizer.rs:30`) | public struct / pub struct | identical FNV-1a fold; Swift default-arg init ↔ Rust `new`/`with_parameters`/`Default`; lives in providers target both ports | `TokenizerTests.swift` / `deterministic_tokenizer_tests.rs` | Confirmed |
| MiniLMTextProvider | `MiniLMTextProvider` (`MiniLMTextProvider.swift:33`) | `MiniLMTextProvider` (`rust/providers/src/text_providers/mini_lm_text_provider.rs:24`) | public struct / pub struct | Both ports: model_id "minilm-v6", projectionSeed 0x4D49_4E4C_4D5F_7631, FNV-1a tokenizer (vocab 30522, max 128), host inference closure (Swift `@Sendable ([Int32]) async throws -> [Float]` ↔ Rust sync `InferenceFn`); async↔sync seam is sanctioned. Conforms to SynapseKit `EmbeddingProvider`. Bit-identical engram for shared (text → pooled vector) (SPEC C-8b) | `embedding_provider_vectors.json` / `minilm_conformance_tests.rs` (no Swift test reads it) | Present both ports; Rust leg test-bound only |
| MPNetTextProvider | `MPNetTextProvider` | `MPNetTextProvider` | public struct / pub struct | Both ports: model_id "mpnet-base-v2", projectionSeed 0x4D50_4E45_545F_7631, FNV-1a tokenizer (vocab 30522, max 128), host inference closure (same async↔sync seam). Conforms to SynapseKit `EmbeddingProvider`. Bit-identical engram for shared pooled vector (SPEC C-8b) | `embedding_provider_vectors.json` / no Rust test | Not present in code (neither port declares the type; no Rust conformance test reads the `mpnet` rows) |
| EmbeddingGemmaProvider | `EmbeddingGemmaProvider` | `EmbeddingGemmaProvider` | public struct / pub struct | Both ports: model_id "embedding-gemma-300m", projectionSeed 0x454D_4247_4D5F_7631, FNV-1a tokenizer (vocab 256000, max 2048), host inference closure (same async↔sync seam). Conforms to SynapseKit `EmbeddingProvider`. Bit-identical engram for shared pooled vector (SPEC C-8b) | `embedding_provider_vectors.json` / no Rust test | Not present in code (neither port declares the type; no Rust conformance test reads the `embedding-gemma` rows) |
| Telemetry: ingest | `Intellectus.report` ×2 in `BundleStore.insert` emitting `corpuskit.ingest.latency_ms` + `corpuskit.ingest.chunk_count` | `report!` ×2 in `BundleStore::insert` | internal emit / internal emit | identical metric names, tags (`kit=CorpusKit`), value semantics; SPEC § 7.2 | `CorpusKitTelemetryTests.swift` §1-§4 / `corpuskit_telemetry_tests/` §1-§4 | Confirmed |
| Telemetry: recall | `Intellectus.report` ×4 in `HybridRecall.recall` emitting `corpuskit.recall.*` | `report!` ×4 in `hybrid_recall::recall` | internal emit / internal emit | identical metric names, tags (`kit=CorpusKit`, `model_id`), value semantics; SPEC § 7.2 | `CorpusKitTelemetryTests.swift` §1-§4 / `corpuskit_telemetry_tests/` §1-§4 | Confirmed |
| Float-lane outcome | `FloatLaneOutcome` (`CorpusKitWholeRecordDense/FloatLaneOutcome.swift:18`, product `CorpusKitWholeRecordDense`) | `FloatLaneOutcome` (`corpus/float_lane/float_lane_outcome.rs:10`, always compiled) | both public/pub | ranked `(itemID, similarity)` hits or a typed unavailable state; returned by the float query extensions of both `Corpus` and `CorpusContentEngine` (engine item ids are canonical content ids) | `CorpusKitWholeRecordDenseTests` / `float_lane_tests/` | Confirmed |
| BM25 weighting (Lane D) | `BM25Weighting` (`Engine/BM25Weighting.swift`) | `BM25Weighting` (`engine/bm25_weighting.rs`) | both public/pub | Swift caseless-enum namespace (static `idf`, `impact`, `impactBound`, `build`, `buildTermIDMap`, `queryPairs`) / Rust unit struct with the same associated functions (`idf`, `impact`, `impact_bound`, ...): sanctioned stateless-namespace idiom; quantization is the free function `quantizeImpact` / `quantize_impact` in both ports; scores are bit-identical (CORPUSKIT_SPEC I-23a) | `BM25Tests.swift` / `bm25_tests.rs` | Confirmed |
| Impact posting | `ImpactPosting` (`Engine/ImpactPosting.swift:27`) | `ImpactPosting` (`engine/sparse_types/impact_posting.rs:10`) | both public/pub | identical 2-field struct: `termID: UInt32`/`term_id: u32`, `impact: Int32`/`impact: i32`, one (termID, impact) entry in the sorted impact list | `BM25Tests.swift` / `bm25_tests.rs` | Confirmed |
| Sparse search result | `SparseHit` (`Engine/SparseHit.swift:27`) | `SparseHit` (`engine/sparse_types/sparse_hit.rs:9`) | both public/pub | identical 2-field struct: `id: String`, `score: Float`/`f32`, one ranked BM25 result | `BM25Tests.swift` / `bm25_tests.rs` | Confirmed |
| Fused (sparse+dense) hit | `FusedHit` (`Engine/FusedHit.swift:30`) | `FusedHit` (`engine/sparse_types/fused_hit.rs:16`) | both public/pub | identical 3-field struct: `id: String`, `score: Float`/`f32`, `perLane: [LaneTag: Float]`/`per_lane: HashMap<LaneTag, f32>`, merged result from RRF lane fusion; `perLane`/`per_lane` carries per-lane score contributions | `HybridRecallTests.swift` / `hybrid_recall_tests.rs` | Confirmed |
| Inverted index | `InvertedIndex` (`Engine/InvertedIndex.swift:57`) | `InvertedIndex` (`engine/inverted_index.rs:50`) | both public/pub | identical postings store: Swift `struct` / Rust `struct`; both implement `topK(query:k:algorithm:)` / `top_k(query, k, algorithm)` against item-id-ordered impact lists, the algorithm defaulting to Block-Max WAND in Swift; the internal posting cursor is logarithmic per step in both ports (binary-searched block lookup from a forward-moving block index, galloping seek), and the cursors are sorted once per query and kept in (current item, term id) order by re-inserting each moved cursor; internally items are dense ordinals in item-id order (ordinal → item-id table on the index, strings only at the predicate and the returned hits; SPEC B-16b) | `InvertedIndexTests.swift`, `InvertedIndexBlockMaxTests.swift` / `inverted_index_tests/` | Confirmed |
| Inverted index store | `InvertedIndexStore` (`Engine/InvertedIndexStore.swift:44`) | `InvertedIndexStore` (`engine/inverted_index_store.rs:53`) | both public/pub | Swift `actor` / Rust owned-state struct; both persist `iix_termfreqs` / `iix_doclens` through the estate storage (SPEC I-23) and hold the resident BM25 index, main part plus overlay, charged to the ledger and rebuilt by the rebuild duty (SPEC I-23a); one store per storage instance (SPEC I-27); `Corpus` and the content engine both use it; the transaction contracts are listed under the `InvertedIndexStore` surfaces in § 7 | BM25 resident, overlay, ledger and rebuild-duty tests in both ports | Confirmed |
| Lane tag (alias) | `LaneTag` (`Engine/LaneTag.swift:17`, `public typealias LaneTag = SynapseKit.LaneTag`) | re-exported `synapsekit::engine::hit::LaneTag` (`engine/mod.rs`) | both public/pub | CorpusKit re-exports the canonical `SynapseKit.LaneTag` in both ports; the type is owned by SynapseKit (see SynapseKit concordance). In Swift this is an explicit typealias; in Rust it is a re-export at `use synapsekit::engine::hit::LaneTag`. The canonical concordance row lives in SynapseKit's concordance table. | (governed by SynapseKit parity) | Confirmed (re-export alias; canonical row in SynapseKit) |
| Fusion (Lane E) | `Fusion` (`Engine/Fusion.swift:46`) |(`engine/fusion/fuse.rs:30`, `engine/fusion/fuse_scored.rs:28`: free fns `fuse`, `fuse_scored`) | Swift public caseless-enum namespace / Rust pub free functions | Swift groups lane-fusion under a caseless-enum namespace `Fusion.fuse(sparse:dense:limit:)` / `Fusion.fuseScored(sparse:dense:limit:)`; Rust exposes the identical operations as module-level free functions `fuse(...)` / `fuse_scored(...)`: sanctioned stateless-namespace idiom. Fusion logic (RRF rank combination) is byte-identical. | `HybridRecallTests.swift` / `hybrid_recall_tests.rs` | **Confirmed (Swift namespace / Rust free-fn idiom)** |
| WAND query algorithms | `InvertedIndex.Algorithm` (`Engine/InvertedIndex+Query.swift:10`) | `Algorithm` (`engine/inverted_index/algorithm.rs:7`) | both public/pub | Two query strategies: `wand` / `Wand` and `blockMaxWand` / `BlockMaxWand`, parametrising `topK` / `top_k` at query time; both return the `exhaustiveScan` top-k exactly. | `InvertedIndexBlockMaxTests.swift` / `inverted_index_tests/` (WAND and Block-Max WAND against the exhaustive scan) | Confirmed |
| Term-frequency table | `BM25Weighting.TermFreqTable` (`Engine/BM25Weighting.swift`, `[String: [String: Int]]`) | `TermFreqTable` (`engine/bm25_weighting/term_freq_table.rs`, `HashMap<String, HashMap<String, usize>>`) | both public type aliases | Term to item id to frequency, the input of `BM25Weighting.build`, `BM25ResidentIndex` and the SQLite scorer. Same semantics in both ports. | `BM25WeightingTests.swift` / `bm25_conformance_test.rs` | Confirmed |
| Retired counts upgrade operations | `CorpusProviderCountsStore.inspectRetiredLegacyCounts()` / `deleteRetiredLegacyCounts()` (`CorpusProviderCountsStore+RetiredLegacyCounts.swift`), report types `CorpusCountsUpgradeReport`, `CorpusCountsUpgradeObservation`, `CorpusCountsUpgradeClassification`, `CorpusCountsUpgradeReason`, `CorpusCountsUpgradeAction` | `CorpusProviderCountsStore::inspect_retired_legacy_counts()` / `delete_retired_legacy_counts()` (`corpus_provider_counts_store/retired_legacy_counts.rs`; types and implementation in `counts_upgrade/`), same report types | public actor methods / pub fns | Swift `async throws` ↔ Rust sync `CorpusKitResult`; both return one key-sorted `CorpusCountsUpgradeReport`; Swift inspection is a non-transactional diagnostic read and Rust inspection and deletion are both Serializable (SPEC B-14); Swift types are `Sendable` and `Equatable` (value types, so no Clone or Copy analogue), Rust report and observation derive `Debug`, `Clone`, `PartialEq`, `Eq`, and the Rust enums derive `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq` and are `#[non_exhaustive]`; no time parameter (no clock read); reason, classification and action names are the same in both ports up to case (SPEC B-14) | `CorpusCountsUpgradeTestsClassification.swift`, `CorpusCountsUpgradeTestsDelete.swift`, `CorpusCountsUpgradeTestsFault.swift`, `CorpusCountsUpgradeTestsFixture.swift` / `corpus_counts_upgrade_tests/`, `Tests/SharedVectors/retired_counts_upgrade_vectors.json` | Accepted target (4.1.0): both ports and their tests land together |
| Dead reason | `deadReason` on `SpanEncoder`, `SpanInference`, `PairScorer`, `PairInference` (`Encoder/SpanEncoder.swift`, `Encoder/SpanInference.swift`, `Encoder/PairScorer.swift`, `Encoder/PairInference.swift`; defaults in the `+Defaults.swift` extensions); hosted wrappers' `isDead()` (`CorpusKitHosting.swift`) | `dead_reason()` on the same four traits (`encoder/span_encoder.rs`, `encoder/span_encoder/span_inference.rs`, `encoder/pair_scorer.rs`, `encoder/pair_scorer/pair_inference.rs`); hosted wrappers' `is_dead()` (`rust/providers/src/hosting.rs`) | public protocol requirement / trait method | `String?` default `nil` ↔ `Option<String>` default `None`; Core AI seams (Swift) and ONNX seams (Rust) answer from their call gate; provider and runtime-accounting types forward it; `isDead()` is `async` in Swift (§ 10 "Dead reason") | `CorpusKitHostingTests.swift`, `EncoderPlacementReportingTests.swift`, `CoreAICallGateTests.swift`, `CEMCoreAILiveTests+DeadReason.swift` (ZIT) / `span_encoder_tests/dead_reason_contract.rs`, `pair_scorer_tests/dead_reason_contract.rs`, `runtime_accounting/dead_reason_tests.rs`, `hosting/is_dead_tests.rs` | Implemented in both ports |
| Encoder and scorer over a mootai child | `MootAIEncodeChannel`, `ChildSpanEncoder`, `ChildPairScorer` (`CorpusKitProviders/Encoder/`, `#if os(macOS)`); `MootAIChild` conformance (`MootAIChild+EncodeChannel.swift`) | `MootAIEncodeChannel`, `ChildSpanEncoder`, `ChildPairScorer` (`rust/providers/src/mootai_encode_channel.rs`, `child_span_encoder.rs`, `child_pair_scorer.rs`); `MootAIChild` impl (`mootai_child_encode_channel.rs`) | public protocol + final classes / pub trait + structs | Swift `async throws` + `timeoutSeconds: TimeInterval` ↔ Rust sync `Result` + `timeout: Duration` + `cancelled: &AtomicBool`; Swift stored `let` properties ↔ Rust accessors `model_directory()`, `compute_unit()`; the same failure mapping and placement rule (§ 10.2); Swift macOS only, Rust every platform | `ChildSpanEncoderTests.swift`, `ChildPairScorerTests.swift` / `child_span_encoder_tests.rs`, `child_pair_scorer_tests.rs` | Implemented in both ports |
| Pair-scorer loader for a given profile | (none) | `hosting::pair_scorer_loader_for` (`rust/providers/src/hosting/pair_scorer_loader_for.rs`) | n/a / pub fn | Rust only: it hosts a cross-encoder profile other than MiniLM through ONNX Runtime pair sessions (SPEC § 12.5a); Swift's `pairScorerLoader(directory:)` hosts MiniLM only | — / `rust/providers/tests/integration/pair_scorer_loader_for_tests.rs` (`pair_scorer_loaders_use_the_hosted_profile`) | Exempt |
| Span-encoder loader for a given spec | (none) | `hosting::span_encoder_loader_for` (`rust/providers/src/hosting/span_encoder_loader_for.rs`) | n/a / pub fn | Rust only: it hosts a span encoder spec other than Arctic (for example `EncoderModelSpec::floor()`, minilm-l6-v2-w60, Linux-only per `distribution/required-models.tsv`); Swift's `CorpusKitHosting` hosts Arctic only | — / `rust/providers/tests/integration/span_encoder_loader_for_tests.rs` (`span_encoder_loaders_use_the_hosted_spec`), `rust/providers/tests/integration/span_encoder_loader_for_live.rs` (`floor_span_encoder_loader_encodes_on_cpu`) | Exempt |

**Internal estate clocks (outside this table).** The estate chunk and queue
clocks (S-167, SPEC I-26) are internal implementation, not public declarations,
so they take no concordance row and no status from the legend above; this note
records their cross-port pairing only. Swift: the internal class `EstateHLCClock`
(`EstateHLCClock.swift:10`) and the internal function `selectChunkSeed`
(`SelectChunkSeed.swift:11`). Rust: the private module `estate_clock`
(`lib.rs:52`), with the crate-visible `EstateClocks` (`estate_clock/estate_clocks.rs:14`) and
`select_chunk_seed` (`estate_clock/select_chunk_seed.rs:11`). Both serve the legacy `Corpus` chunk
clock and the `Corpus` / `CorpusContentEngine` queue clock with the contract in
§ 3 "Internal estate clock contract" and SPEC I-26: Storage-instance lifetime, the
full-width seed selection, the uniqueness contract across lifetimes, the
single chunk stamping seam `sendPackedHLC` / `send_packed_hlc` (the only chunk
refusal, `counterExhausted`, which the queue clock also gives at the top),
chunk-only logical carry and clamp, plain queue sends, leaf locks, deterministic
single-writer sharded stamping, and the concurrent-instance
and queue-reopen limits. Cross-port agreement is tested by
`CorpusChunkClockTests.swift`, `EstateHLCClockTests.swift`, `ChunkClockRefusalTests.swift`,
`QueueClockTests.swift` / `chunk_clock_tests.rs`, `estate_clock_tests/`, `queue_clock_tests.rs`,
`chunker_tests.rs` and the in-crate `estate_clock::{clock_vector_tests, stamp_tests, raise_tests}`, `corpus_ingest_queue` and
`content_engine_queue` unit tests, over `Tests/SharedVectors/chunk_clock_vectors.json`
(chunk clock only).

**Notes on the three named text providers.**
`MiniLMTextProvider` ships in both ports. `MPNetTextProvider` and
`EmbeddingGemmaProvider` are not present in either port; the paragraph below
describes the contract this interface set for all three. The inference seam is
host-supplied on every platform: Swift callers wrap a Core AI model; Rust
callers wrap whatever runtime the host chooses (the kit bundles no model
weights and links no ML-runtime crate). The seam payload is identical on
both ports (token IDs in, pooled float vector out) so for any shared
(text → pooled vector) pair the projected Engram is bit-identical
(SPEC C-8b). The shared fixture is
`Tests/SharedVectors/embedding_provider_vectors.json` (rows for `minilm`,
`mpnet` and `embedding-gemma`). Today only
`rust/providers/tests/minilm_conformance_tests.rs` reads it, for the `minilm`
rows. No Swift test reads the fixture: no Swift conformance test exists.

---

## § 10: Encoder contract (span rerank)

Core target (`CorpusKit` / `corpus_kit::encoder`):

```swift
public struct EncoderModelSpec: Sendable, Equatable, Codable {
    public enum Pooling: String, Sendable, Codable { case mean, cls }
    public let modelID, modelVersion: String; public let dim: Int
    public let queryPrefix, docPrefix: String; public let pooling: Pooling
    public let tokenizerHash: String
    public let windowWords, overlapDivisor, maxSpans, maxSequence: Int
    public static let floor: EncoderModelSpec           // minilm-l6-v2-w60
}
public enum EncoderError: Error, Sendable, Equatable {
    case modelUnavailable(String)
    case tokenizerMismatch(expected: String, actual: String)
    case loadFailed(String)
    case inferenceFailed(String)
    case engineRefused(String)   // 3.2.0: a compile the Neural Engine refused, discarded; transient
    case deadlineExceeded(String)   // a Core AI prediction passed its bound; the call is left running; never transient, never retried
    case modelDead(String)          // the model is dead (a prediction overran or threw); no Core AI call is made
}
public protocol SpanEncoder: Sendable {
    var spec: EncoderModelSpec { get }
    var deadReason: String? { get }                      // default nil: why the model is dead, nil while it lives
    func encodeQuery(_ text: String) async throws -> [Float]
    func encodeSpans(_ spans: [String]) async throws -> [[Float]]
    func computePlacement() async -> ComputePlacement?   // default nil: no compute-unit choice
    func reattemptEngine() async                         // default no-op; a no-op on a dead model
}
public protocol SpanInference: Sendable {
    var deadReason: String? { get }                      // default nil: the seam's dead mark
    func pooledBatch(_ texts: [String]) async throws -> [[Float]]
    func computePlacement() async -> ComputePlacement?   // default nil
    func reattemptEngine() async                         // default no-op; a no-op on a dead model
}
/// Where a Core AI seam loaded its asset: the load path taken, not a placement proof.
/// The ladder is engine, then GPU when the engine refuses, then CPU when the GPU refuses too.
public struct ComputePlacement: Sendable, Equatable, CustomStringConvertible {
    /// The unit a load requests and the one it lands on; the raw values are the
    /// estate `encoder` settings' and the wire's spelling.
    public enum Unit: String, Sendable, Equatable, CaseIterable {
        case neuralEngine = "neural-engine", gpu, cpu
        public var fallbackOrder: [Unit]                  // self, then every later unit of neural-engine, gpu, cpu
    }
    public let unit: Unit
    public let fallbackReason: String?                    // the requested unit's refusal; nil on the requested unit
    public static let neuralEngine: ComputePlacement      // .on(.neuralEngine)
    public static func on(_ unit: Unit) -> ComputePlacement
    public static func fallback(_ unit: Unit, reason: String) -> ComputePlacement
    public var description: String                        // "<unit>" | "<unit> (fallback: <reason>)"
}
public struct EmbeddingProviderSpanInference<Provider: EmbeddingProvider>: SpanInference
// CoreAISpanInference (CorpusKitProviders): the texts sorted by token count, one inference per chunk over
// [B, L] inputs padded onto the smallest shape of the span asset form's ShapeLadder (read from the entrypoint
// names; in the two-asset form the embed and encode ladders must match; the product ships 1×32, 1×64,
// 16×128, 64×128, 16×256, 1×512) on entrypoint r<B>_l<L> (two-asset form: embed_r<B>_l<L>, then
// encode_r<B>_l<L>), reading the CLS-pooled [B, dim] fp16 output as Float, dropping the padded rows and
// returning each vector at its text's index (ADR-028 E3 as amended 2026-09-26, E4; the one Apple seam since
// ADR-029; the Neural Engine form and load policy of SPEC § 12.2).
/// Read for provenance on Apple platforms; never applied (the span encoder
/// runs on the Neural Engine). Rust `configured_encode_threads`.
public enum SpanEncoderThreads {
    public static let environmentKey: String   // "MOOTX01_ENCODE_THREADS"
    public static func configured(environment: [String: String]) -> Int?   // positive integer or nil
}

public struct ProviderSpanEncoder: SpanEncoder {
    public static let defaultBatchSize = 64
    public init(spec: EncoderModelSpec, inference: any SpanInference, batchSize: Int = 64)
    public var deadReason: String? { get }                      // the seam's
    public func computePlacement() async -> ComputePlacement?   // the seam's
    public func reattemptEngine() async                         // forwarded to the seam (a no-op on a dead model)
}
public enum Spanner {
    public static func spans(wordCount: Int, windowWords: Int, overlapDivisor: Int, maxSpans: Int) -> [(start: Int, end: Int)]
    public static func words(_ content: String) -> [String]     // defaultKeywordTokens
    public static func wordRanges(_ content: String) -> [Range<Int>]   // UTF-8 byte range of each words() token
}
```

```rust
pub mod encoder {
    pub enum Pooling { Mean, Cls }                       // serde: "mean" | "cls"
    pub struct EncoderModelSpec { /* same fields, snake_case serde names */ }
    impl EncoderModelSpec { pub fn floor() -> Self }
    pub enum EncoderError { ModelUnavailable(String), TokenizerMismatch { expected: String, actual: String }, LoadFailed(String), InferenceFailed(String), EngineRefused(String), DeadlineExceeded(String), ModelDead(String) }
    // The ONNX path bounds each session.run (OnnxCallBounds) and keeps the dead mark per OnnxGraphSet.
    pub trait SpanEncoder: Send + Sync {
        fn spec(&self) -> &EncoderModelSpec;
        fn encode_query(&self, text: &str) -> Result<Vec<f32>, EncoderError>;
        fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError>;
        fn compute_placement(&self) -> Option<ComputePlacement> { None }   // the seam's, forwarded by ProviderSpanEncoder
        fn dead_reason(&self) -> Option<String> { None }                   // why the model is dead, None while it lives
    }
    pub trait SpanInference: Send + Sync {
        fn pooled_batch(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError>;
        fn compute_placement(&self) -> Option<ComputePlacement> { None }   // None: no unit choice, printed "cpu"
        fn dead_reason(&self) -> Option<String> { None }                   // the seam's dead mark, forwarded by ProviderSpanEncoder
    }
    pub enum PlacementUnit { NeuralEngine, Gpu, Cpu }    // as_str(): "neural-engine" | "gpu" | "cpu"
    pub struct ComputePlacement {
        pub unit: PlacementUnit,
        pub fallback_reason: Option<String>,             // the requested unit's refusal; None on the requested unit
        pub provider: String,                            // "coreml" | "cpu" | "cuda" | ...
    }
    impl ComputePlacement {
        pub fn on(unit: PlacementUnit, provider: impl Into<String>) -> Self;
        pub fn fallback(unit: PlacementUnit, provider: impl Into<String>, reason: impl Into<String>) -> Self;
    }
    impl fmt::Display for ComputePlacement { /* "<unit>" | "<unit> (fallback: <reason>)" */ }
    pub struct EmbeddingProviderSpanInference<P: EmbeddingProvider>(pub P);
    pub struct ProviderSpanEncoder;  // new(spec, Box<dyn SpanInference>, batch_size), with_threads(threads), batch_size(), threads(); dead_reason() is the seam's
    pub const DEFAULT_ENCODER_BATCH_SIZE: usize = 64;
    pub const ENCODE_THREADS_ENVIRONMENT_KEY: &str = "MOOTX01_ENCODE_THREADS";
    pub fn configured_encode_threads() -> usize;   // the key as a positive integer, else available parallelism (one stderr line)
    pub mod spanner { pub fn spans(word_count, window_words, overlap_divisor, max_spans) -> Vec<(usize, usize)>; pub fn words(content: &str) -> Vec<String>; pub fn word_ranges(content: &str) -> Vec<Range<usize>>; }
}
pub use encoder::{EncoderError, EncoderModelSpec, SpanEncoder};   // crate root
```

**Dead reason.** `SpanEncoder`, `SpanInference`, `PairScorer` and
`PairInference` each carry a read-only dead reason: Swift
`var deadReason: String? { get }`, `nil` by default in a protocol extension;
Rust `fn dead_reason(&self) -> Option<String>`, `None` by default. It says why
the model is dead (the dead mark below, "Call bounds and the dead mark"), and is
`nil` / `None` while the model lives. The Core AI seams (Swift
`CoreAISpanInference`, `CoreAIPairInference`) and the ONNX seams (Rust
`OnnxSpanInference`, `OnnxPairInference`) answer from their call gate (Rust:
the dead mark of the seam's `OnnxGraphSet`); a Swift seam over two models (the
two-asset span form, the pair) gives the embed model's reason, else the encode
model's. `ProviderSpanEncoder` and
`ProviderPairScorer` forward their seam's, and the runtime-accounting wrappers
the factories return when given a `RuntimeModelAccountingContext` forward the
wrapped encoder's or scorer's. The hosted wrappers read it (§ 10 providers,
`CorpusKitHosting`).

**Word ranges.** `Spanner.wordRanges(_:)` / `spanner::word_ranges` return UTF-8
byte offsets into the original content, in both ports. Byte offsets let the two
ports return identical values, which the shared fixture checks directly, and
name a position inside a `Character` with no `String.Index` conversion: the end
of `cafe` in `cafe` + U+0301 sits before the accent. Swift callers slice
through `content.utf8`; Rust callers slice `&content[r]`.

- One range per token of `words(content)`, the same count, range `i` paired with
  `words(content)[i]`; ascending and non-overlapping; bounds on scalar
  boundaries; tokenizing the slice at range `i` gives exactly
  `[words(content)[i]]`.
- A range covers the original scalars, not the lowered text. `İ` (U+0130)
  lowers to `i` + U+0307, and U+0307 is not alphabetic, so `aİb` gives `ai` at
  `[0, 3)` and `b` at `[3, 4)`. `ẞ` lowers to `ß` and the Kelvin sign to `k`:
  the lengths change, and the range still covers the original.
- Both sigma forms fold to σ in the token, while the range covers the original
  Σ or ς.
- A range is exact to the scalar: a non-alphabetic combining mark after a word,
  such as U+0301, is outside it.
- The text of words `[s, e)` is the bytes `ranges[s].lowerBound ..<
  ranges[e-1].upperBound` (S-493).
- Ranges do not overlap because U+0130, the one scalar here whose lowercase
  has more than one scalar, has a separator as its second scalar. The tests
  check ascending, non-overlapping ranges on every fixture case and on their
  concatenation; that is not a proof for all of Unicode.
- One internal scan (`scanKeywordTokens.swift` / `tokenizer/scan_keyword_tokens.rs`) yields each (range,
  token) pair; `defaultKeywordTokens` / `default_keyword_tokens` (so `words`)
  and `wordRanges` / `word_ranges` are both built on it, so they cannot drift.

The fixture is `Tests/SharedVectors/word_range_vectors.json` (14 cases), read by
the twin tests `WordRangesFixtureTests.swift` / `word_ranges_fixture_tests.rs`:
`wordsMatchFixtureCrossPort` / `words_match_fixture_cross_port`,
`wordRangesMatchFixtureCrossPort` / `word_ranges_match_fixture_cross_port`,
`wordRangesReproduceWordsCrossPort` / `word_ranges_reproduce_words_cross_port`
and `wordRangesSliceVerbatimSpanCrossPort` /
`word_ranges_slice_verbatim_span_cross_port`.

Providers target (`CorpusKitProviders` / `corpus_kit_providers`):

```swift
public enum SpanEncoderFactory {
    public static let vocabularyFileName = "vocab.txt"
    // async: the Core AI load is. Builds CoreAISpanInference over the directory's span asset form (the two
    // assets when both are present, else the one asset) on
    // computeUnit (the estate's encoder.compute_unit or encoder.bulk_compute_unit), falling back
    // neural-engine, gpu, cpu (SPEC § 12.2).
    public static func make(spec: EncoderModelSpec, modelDirectory: URL, batchSize: Int = 64,
                            runtimeAccounting: RuntimeModelAccountingContext? = nil,
                            computeUnit: ComputePlacement.Unit = .neuralEngine) async throws -> any SpanEncoder
    public static func hexDigest(of data: Data) -> String          // SubstrateKernel.SHA256
}
public struct WordPieceTokenizer: Tokenizer {      // BERT uncased WordPiece over vocab.txt, [CLS]…[SEP]; ids match the Rust `tokenizers` BERT pipeline, literal special-token text included (ordinary text in both ports, SPEC § 12.4), pinned by Tests/Conformance/wordpiece_reference_v1.json
    public init(vocabularyLines: [String], vocabID: String, maxTokens: Int) throws
    public init(contentsOf url: URL, vocabID: String, maxTokens: Int) throws
}
// 3.8.0: the Core AI encoders' ladder reads ModelRuntimeKit's ModelProcessPolicy (the engine refusal rule; MODELRUNTIMEKIT_INTERFACE)
public enum CorpusKitHosting {                   // 3.8.0: CorpusKit's models under ModelRuntimeKit's ModelHost
    public static let spanEncoderModelID: String  // "arctic-embed-s-w60" (EncoderModelSeed)
    public static let pairScorerModelID: String   // "ms-marco-minilm-l6-cross-v1" (CrossEncoderProfile.minilmL6)
    public static func spanEncoderLoader(directory: URL) -> ModelHostLoaders.SpanEncoderLoader   // an engine refusal throws ModelEngineRefusal
    public static func pairScorerLoader(directory: URL) -> ModelHostLoaders.PairScorerLoader
    // The hosted wrappers both loaders return: isDead() async -> Bool is true when the wrapped
    // encoder's or scorer's deadReason is not nil.
}
public final class CoreAISpanInference: SpanInference {   // one asset: r<B>_l<L>: input_ids [B, L] Int16, attention_mask [B, L] Float16 -> pooled [B, dim] Float16; two assets: embed_r<B>_l<L>: input_hi, input_lo [B, L] Float16 -> embeddings; encode_r<B>_l<L>: embeddings, attention_mask [B, L] Float16 -> pooled [B, dim] Float16; a token id outside 0...524_287 in the two-asset form throws inferenceFailed
    public init(modelDirectory: URL, spec: EncoderModelSpec, tokenizer: any Tokenizer,
                computeUnit: ComputePlacement.Unit) async throws   // no default: the factory chooses
    public var deadReason: String? { get }                      // from the call gate; two assets: embed's, else encode's
    public func pooledBatch(_ texts: [String]) async throws -> [[Float]]
    public func computePlacement() async -> ComputePlacement?   // .on(requested) or .fallback(unit, reason:)
    public func reattemptEngine() async                         // only when the engine was requested, is not held, and MOOTX01_ENCODER_UNIT is not gpu; tries the engine only, never the GPU, and a failed or refused attempt keeps the current unit; a no-op on a dead model
}
public final class CoreAIPairInference: PairInference {   // embed_r<B>_l<L>: input_hi, input_lo, token_type_ids [B, L] Float16 -> embeddings [B, 384, 1, L] Float16; encode_r<B>_l<L>: embeddings, attention_mask [B, L] Float16 -> logits [B] Float16
    public init(modelDirectory: URL, profile: CrossEncoderProfile, tokenizer: WordPieceTokenizer,
                computeUnit: ComputePlacement.Unit) async throws   // no default: the factory chooses
    public let backend: String            // "coreai"
    public var fixedLength: Int? { get }  // the ladder's longest shape (the export's 512, the profile's maximum)
    public var deadReason: String? { get }   // from the call gates: embed's, else encode's
    public func computePlacement() async -> ComputePlacement?   // .on(requested) or .fallback(unit, reason:)
    public func reattemptEngine() async                         // only when the engine was requested, is not held, and MOOTX01_ENCODER_UNIT is not gpu; tries the engine only, never the GPU, and a failed or refused attempt keeps the current unit; a no-op on a dead model
    public let tokenizer: WordPieceTokenizer
    public func logits(query: String, spans: [String]) async throws -> [Float]
}
```

The pair's `computePlacement()` reports the embed model's fallback, else the encode model's, and `reattemptEngine()` re-attempts both.

A Core AI load retries the engine rung, three tries (after 0.5 s, then 1.5 s), on any
error in ModelRuntimeKit's engine refusal set, not only Core AI's transient `Code=54`
resource refusal: a `KernelError` from the engine load under contention is retried
the same way. A refusal that carries Core AI's GPU fall-back marker is not retried.
Only the last try's refusal walks on to the GPU or, under the wait rule, ends the
load (SPEC § 12.2; `EngineLoadPolicy+Load.swift:23`).

```rust
// 3.8.0: OnnxGraphSet reads model_runtime_kit::process_policy once, at open (the refusal rule, the intra-op thread count, and the two calls refused_in_process and note_refusal, which it keeps and calls for its own GPU bar and refusal note); it reads no process state elsewhere.
// corpus_kit_providers::hosting (3.8.0): CorpusKit's models under model_runtime_kit's ModelHost
pub const SPAN_ENCODER_MODEL_ID: &str;            // "arctic-embed-s-w60"
pub const PAIR_SCORER_MODEL_ID: &str;             // "ms-marco-minilm-l6-cross-v1"
pub fn arctic_spec() -> EncoderModelSpec;         // from EncoderModelSeed
pub fn span_encoder_loader(directory: PathBuf) -> SpanEncoderLoader;   // span_encoder_loader_for(arctic_spec(), directory)
pub fn span_encoder_loader_for(spec: EncoderModelSpec, directory: PathBuf) -> SpanEncoderLoader;   // Rust only
pub fn pair_scorer_loader(directory: PathBuf) -> PairScorerLoader;   // pair_scorer_loader_for(CrossEncoderProfile::minilm_l6(), directory)
pub fn pair_scorer_loader_for(profile: CrossEncoderProfile, directory: PathBuf) -> PairScorerLoader;   // Rust only
// pair_scorer_loader_for builds its scorer from the given profile, used as given (its tokenizer hash is checked
// against the directory's vocab.txt); the host keys the loader under the profile's own model id.
// span_encoder_loader_for builds its encoder from the given spec through SpanEncoderFactory::make_with_batch: a vocab.txt
// whose hash is not spec.tokenizer_hash is ModelHostError::Failed before any load; an engine refusal is ModelHostError::EngineRefused.
// The hosted wrappers the loaders return: is_dead() is true when the wrapped encoder's or scorer's
// dead_reason() is Some.
pub const VOCABULARY_FILE_NAME: &str = "vocab.txt";
pub struct SpanEncoderFactory;
impl SpanEncoderFactory {
    pub fn make(spec: &EncoderModelSpec, model_dir: &Path) -> Result<Box<dyn SpanEncoder>, EncoderError>;   // DEFAULT_ENCODER_BATCH_SIZE, configured_encode_threads(), the engine
    pub fn make_with_batch(spec: &EncoderModelSpec, model_dir: &Path, batch_size: usize, threads: usize, unit: PlacementUnit) -> Result<Box<dyn SpanEncoder>, EncoderError>;
    pub fn make_with_runtime(spec: &EncoderModelSpec, model_dir: &Path, batch_size: usize, threads: usize, runtime: EncoderRuntime) -> Result<Box<dyn SpanEncoder>, EncoderError>;   // the engine
    pub fn make_with_runtime_accounting(spec: &EncoderModelSpec, model_dir: &Path, accounting: &RuntimeModelAccountingContext, unit: PlacementUnit) -> Result<Box<dyn SpanEncoder>, EncoderError>;
    pub fn make_with_batch_and_runtime_accounting(spec: &EncoderModelSpec, model_dir: &Path, batch_size: usize, threads: usize, accounting: &RuntimeModelAccountingContext, unit: PlacementUnit) -> Result<Box<dyn SpanEncoder>, EncoderError>;
    pub fn hex_digest(bytes: &[u8]) -> String;                   // substrate_kernel::sha256
}
// feature "onnx" (the default runtime): one asset's fixed-shape graphs and the providers its sessions run on.
impl OnnxGraphSet { pub fn open(directory: &Path, artifact: &str, model_id: &str, cache_dir: &Result<PathBuf, OnnxRuntimeError>, unit: PlacementUnit) -> Result<Self, EncoderError>; pub fn placement(&self) -> ComputePlacement; pub fn input_names(&self) -> &[String]; pub fn output_shape(&self, name: &str) -> Option<&[i64]>; }
// output_shape is the graph's declared shape for the named output (None when the graph does not declare it as a tensor).
// load reads the graph's declared inputs (OnnxInputForm::from_input_names): `input_ids` is the Ids form; all of
// `input_high`, `input_mid` and `input_low` is the fp16 three-plane form (pad_chunk_planes: base-64 digits of each id);
// neither is LoadFailed naming the declared inputs. In the three-plane form an id outside 0..=8_388_607 is InferenceFailed.
impl OnnxSpanInference { pub fn load(spec: &EncoderModelSpec, model_dir: &Path, unit: PlacementUnit) -> Result<Self, EncoderError>; }
// OnnxPairInference::load picks the pair form from the graph's declared input names (OnnxPairForm::from_graph):
// {input_ids, attention_mask, token_type_ids} is the Ids form (int32 ids and token types, fp16 mask; logits `[rows]`);
// {input_high, input_mid, input_low, attention_mask, token_type_ids} is the fp16 three-plane form (base-64 planes, fp16
// mask and token types; logits `[rows, width]`, column 0 is read as the raw logit). Any other input set, or in the
// three-plane form logits not declared as rank 2 or with a width below one (a dynamic width included), fails the load
// as InferenceFailed.
// open walks the rungs from the requested unit on (model_runtime_kit::walk_under_rule), each rung's session through
// onnx_runtime_lib::open_rung_session with OnnxRuntimeLib's lists for its unit (macOS: Core ML CPUAndNeuralEngine,
// then Core ML CPUAndGPU, then the CPU provider); a CPU request tries the CPU rung alone (SPEC § 12.5a).
```

The factory's check order and failure classes are SPEC § 12.4. The Core AI
seam tokenises its texts and plans them onto the span asset form's `ShapeLadder`
(read from the entrypoint names at load; in the two-asset form the embed and
encode ladders must match): inputs in token count
order, a chunk closing when the next input needs a shape that cannot carry
the chunk's rows, each chunk on the smallest shape that holds it (shortest
length, then fewest rows), attention 0 on every pad position and the padded
rows all pad; runs one inference over `[B, L]` `input_ids` and
`attention_mask` (two-asset form: embed over `input_hi`/`input_lo`, then
encode over its `embeddings` and `attention_mask`), reads the CLS-pooled
`[B, dim]` output and drops the padded rows. The ladder bounds the shapes
Core AI specialises to the span asset form's (six in the product; SPEC § 12.2). The pair seam (§ 10.1) plans
onto the same ladder. Empty text is never sent:
it returns `[]` and the encoder maps it to the zero vector (ADR-028 E3 as
amended, E4; ADR-029).

Call bounds and the dead mark (SPEC § 12.2). Each prediction the two
seams make has a bound of 30 s, far above any real prediction; it exists
only to end a call that never returns. A load and an entrypoint lookup
have no bound (the engine guard's log read included): each ends on its
answer or error. A prediction overrun ends the call with
`EncoderError.deadlineExceeded`; the Core AI call cannot be cancelled and
is left running. A prediction overrun marks the model dead, and so does a
runtime error Core AI's prediction throws; a lookup error is
`inferenceFailed` and marks nothing. The prediction that throws still throws `inferenceFailed`
(`"<model>: prediction: <error>"`), a `CancellationError` Core AI throws
included. Only the caller's own cancellation passes through as
`CancellationError`, and it marks nothing. Every later call on a dead
model throws `EncoderError.modelDead` at once, with no Core AI call. Dead
is final for that loaded model: `reattemptEngine()` never revives it. A new
seam from a factory load is a new model, live. Neither case is an engine
refusal or transient (`EngineLoadPolicy.isRefusal` and `isTransient` are
false for both), so a hosted dead or overrun model is never a
`ModelEngineRefusal`. What cannot be released: a prediction that never
returns keeps its own thread, its input arrays and its device memory; the caller
holds none of them.

Rust's ONNX path (`OnnxGraphSet`, under both ONNX seams) has the same
rule (`OnnxCallBounds::LIVE_RUN` 30 s for one `session.run`; `live()`
returns it; creating a session has no bound), the same errors and texts
and the same dead mark, final for that `OnnxGraphSet`. Rust has no task
cancellation, so nothing passes through but an overrun or a dead model.
An error creating a shape's session keeps Rust's classes and marks
nothing: `LoadFailed`; `ModelUnavailable` `"<model id>: <reasons>"` for a
walk with no rung, a rung with no compiled entry skipped as `<unit>: compiled
entry missing; not compiled at use` outside a compile-ahead capture
(CORPUSKIT_SPEC § 12.5a); or `EngineRefused` and the
fall-back. A fall-back load error keeps its class and marks nothing (Rust
only). A lookup that meets a fall-back in progress waits for it to end
(Rust only). A stuck `session.run` keeps its helper thread, its inputs,
the session and that session's lock.

### 10.1 Cross-encoder contract (2.7.0)

Core target: `CrossEncoderProfile` (`modelID`, `modelVersion`,
`tokenizerHash`, `maxSequence`, `pool`, `head`, `spans`, `rrfK`;
`artifactName`; `static let minilmL6` / `fn minilm_l6()`), `PairScorer`
(`profile`, `backend`, `score(query:spans:)`, `computePlacement()`,
`reattemptEngine()`, `deadReason`, default `nil`; Rust `dead_reason()`, default
`None`; "Dead reason" above), `PairInference` (`backend`, `logits(query:spans:)`,
`computePlacement()`, `reattemptEngine()`, `deadReason`; `computePlacement()`
and `deadReason` default to `nil` and `reattemptEngine()` to a no-op, and
`ProviderPairScorer` forwards all three to its seam; Rust has
`compute_placement()` and `dead_reason()`, both defaulting to `None` and
forwarded by `ProviderPairScorer`), `ProviderPairScorer` (`defaultBatchSize` 8 /
`DEFAULT_PAIR_BATCH_SIZE`), `RerankDirective` (`Action` `bypass` | `apply`,
`profileID`, `reason`; `.apply(reason:)`, `.bypass(reason:)`); Rust
`corpus_kit::encoder::{CrossEncoderProfile, PairScorer, PairInference,
ProviderPairScorer, RerankAction, RerankDirective}`, re-exported at the crate
root with `PairScorer`, `RerankAction`, `RerankDirective` and
`CrossEncoderProfile`.

`CrossEncoderEffort` (3.1.0): the recall
effort level. Swift `public enum CrossEncoderEffort: String, Sendable,
Equatable, Hashable, CaseIterable, Codable { case low, medium, high, ultra }`
with `pool`, `head`, `spans` (50 / 30 / 3, 100 / 60 / 3, 150 / 100 / 3,
512 / 300 / 3) and `static let spelledList` (`low, medium, high or ultra`);
Rust `corpus_kit::encoder::CrossEncoderEffort { Low, Medium, High, Ultra }`
(re-exported at the crate root) with `ALL`, `SPELLED_LIST`, `as_str()`,
`parse(&str) -> Option<Self>`, `pool()`, `head()`, `spans()`.

Providers target: `WordPieceTokenizer.tokenizePair(_:_:) -> PairTokens`
(`ids`, `tokenTypeIDs`),
`PairScorerFactory.make(profile:modelDirectory:batchSize:runtimeAccounting:computeUnit:)`
(`computeUnit` default `.neuralEngine`),
`CoreAIPairInference(modelDirectory:profile:tokenizer:computeUnit:)` (Apple);
Rust `PairScorerFactory::{make, make_with_batch, make_with_runtime,
make_with_runtime_accounting, make_with_batch_and_runtime_accounting}`
(`make` and `make_with_runtime` on the engine, the others taking
`unit: PlacementUnit`), under the `onnx` feature
`OnnxPairInference::{load(profile, dir, unit), shapes, encode_pair}` with
`pad_pairs`, `OnnxPairForm` (`onnx_pair_form`);
`model_directory_resolver::CROSS_ENCODER_MODEL_ID`. Full signatures:
`CROSSENCODER_INTERFACE.md`.

### 10.2 The encoder and the scorer over a mootai child (both ports, macOS for Swift)

Providers target (`CorpusKitProviders`, `#if os(macOS)` / `corpus_kit_providers`,
every platform):

```swift
public protocol MootAIEncodeChannel: Sendable {
    func exchange(model: String?, startUnit: ModelComputeUnit?, packageID: String?, timeoutSeconds: TimeInterval,
                  answersWork: Bool, _ build: @Sendable (UInt64) -> MootAIProtocol.Request) async throws
        -> MootAIProtocol.Response
    func hostSpanEncoder(directory: URL) async
    func hostPairScorer(directory: URL) async
}
extension MootAIChild: MootAIEncodeChannel        // ModelRuntimeKit's child; hosts the directory as spanEncoder / pairScorer
public final class ChildSpanEncoder: SpanEncoder {
    public init(spec: EncoderModelSpec, modelDirectory: URL, computeUnit: ComputePlacement.Unit,
                channel: any MootAIEncodeChannel)
    public let spec: EncoderModelSpec
    public let modelDirectory: URL
    public let computeUnit: ComputePlacement.Unit
}
public final class ChildPairScorer: PairScorer {
    public init(profile: CrossEncoderProfile, modelDirectory: URL, computeUnit: ComputePlacement.Unit,
                channel: any MootAIEncodeChannel)
    public let profile: CrossEncoderProfile
    public let modelDirectory: URL
    public let computeUnit: ComputePlacement.Unit
    public let backend = "mootai"
}
```

```rust
pub trait MootAIEncodeChannel: Send + Sync {
    fn exchange(&self, model: Option<&str>, start_unit: Option<ModelComputeUnit>, package_id: Option<&str>,
                timeout: Duration, answers_work: bool, build: &dyn Fn(u64) -> WorkerRequest, cancelled: &AtomicBool)
        -> Result<(WorkerResponse, u64), MootAIFailure>;
    fn host_span_encoder(&self, directory: &Path);
    fn host_pair_scorer(&self, directory: &Path);
}
impl MootAIEncodeChannel for MootAIChild           // exchange is MootAIChild::exchange_on_unit
pub struct ChildSpanEncoder;   // new(spec, model_directory: PathBuf, compute_unit: PlacementUnit, channel: Arc<dyn MootAIEncodeChannel>), model_directory(), compute_unit(); impl SpanEncoder
pub struct ChildPairScorer;    // new(profile, model_directory: PathBuf, compute_unit: PlacementUnit, channel: Arc<dyn MootAIEncodeChannel>), model_directory(), compute_unit(); impl PairScorer, backend() "mootai"
```

`MootAIEncodeChannel` is the one call a child encoder makes: ModelRuntimeKit's
unit-keyed exchange (Swift `exchange(model:startUnit:...)`, Rust
`exchange_on_unit`), plus the two calls that host a model directory in the
child. `MootAIChild` conforms in both ports. Rust's `exchange` adds
`cancelled`; the child encoders pass a flag that is never set. Encode and score
ignore the timeout (Swift `timeoutSeconds` 0, Rust `Duration::ZERO`), because
ModelRuntimeKit's exchange owns their watchdog.

`ChildSpanEncoder` is a `SpanEncoder` whose model runs in a mootai child.
`ChildPairScorer` is a `PairScorer` whose model runs in a mootai child, with
backend `"mootai"`. Each call hosts `modelDirectory` in the child
(`hostSpanEncoder` / `hostPairScorer`), then exchanges one request for the
spec's or profile's model id, sending the encoder's `computeUnit` as the
child's start unit, with no package id and `answersWork` false. An empty span
list returns `[]` with no exchange. An answer whose vector count, vector
dimension or score count does not fit the request, or with a non-finite score,
is `inferenceFailed`.

Failures map by case:

| Child failure | `EncoderError` |
|---|---|
| answered `waiting` | `engineRefused`, with the child's reason |
| answered `modelOff` or `unavailable`; the `unavailable` failure (`MootAIFailure.unavailable` / `MootAIFailure::Unavailable`) | `modelUnavailable("<model id>: <reason>")` |
| the breaker open (`unavailableBackend`) | `modelUnavailable("<model id>: the breaker of the model's mootai child is open")` |
| the previous child not exited | `modelUnavailable("<model id>: <the failure's text>")` |
| every other failure | `inferenceFailed` |

A child encoder never throws `deadlineExceeded` or `modelDead`. Swift passes a
`CancellationError` through.

`computePlacement()` / `compute_placement()` reads the model's load state from
the last answer: `running` is the unit it runs on, `runningLower` is that unit
as a fall-back with the child's reason; `waiting`, `off`, a state with no unit,
no state for the model, and a failed exchange give `nil` / `None`. Rust's
placement provider is `"mootai"`. `reattemptEngine()` is the protocol's
default no-op (Swift; Rust's traits have no re-attempt). `deadReason` /
`dead_reason()` stays `nil` / `None`: a model in the child dies with its child.

---

*End of CorpusKit Interface.*

## The Neural Engine rule (3.2.0)

```swift
// CorpusKitProviders (Darwin)
public struct CoreAIEngineRefusal: Error, Sendable, Equatable, CustomStringConvertible, CoreAIMarkedRefusal {   // CoreAIMarkedRefusal: ModelRuntimeKitProviders', so MRK's GPU-fallback check reads every marker
    public let asset: String; public let evidence: String; public let markers: [String]; public let removedEntries: Int   // evidence: the first marker line, or the log read error; markers: every marker line, in log order ([] for an unreadable log); removedEntries: the count of cache entries the exact-path removal removed, or on a purge the count of assets the purge cleared; 0 when the removal or the purge throws
    public init(asset: String, evidence: String, markers: [String], removedEntries: Int)
}
public enum CoreAIEngineGuard {
    public typealias LogReader = @Sendable (_ since: Date) throws -> [String]
    public static let subsystem: String              // "com.apple.metalperformanceshadersgraph"
    public static let processLog: LogReader          // OSLogStore(scope: .currentProcessIdentifier), canary read back
    public struct LogUnavailable: Error, CustomStringConvertible
    public static func loggingSwitchedOff(_ mode: String?) -> Bool   // OS_ACTIVITY_MODE disable/off
    @TaskLocal public static var logReader: LogReader   // processLog; a test binds a scripted log
    public static func compile<T>(_ asset: URL, cacheRoot: URL = CoreAICompiledCache.defaultRoot,
                                  _ load: () async throws -> T) async throws -> T
                                  // one load; the purge signature (CoreAICompiledCache.isPurgedSpecialization): CoreAICompiledCache.purge(package:root:) with the guard's cacheRoot (purge(package:root:deleting:) when a test sets the internal purgeDeleter), then the purge error; a purge with a logged refusal: the purge only, then CoreAIEngineRefusal (removedEntries: the count of assets the purge cleared; 0 when the purge throws); a refusal alone: the exact-path removal, then CoreAIEngineRefusal; any other error clears nothing
}
// CoreAICompiledCache, CoreAIEngineMarkers, CoreAIMarkedRefusal: ModelRuntimeKitProviders (MODELRUNTIMEKIT_INTERFACE); CorpusKitProviders imports them.
```

```rust
// corpus_kit_providers::engine_refusal (the ONNX encoders' Core ML provider)
pub const COREML_FALLBACK_MARKER: &str;   // "Hardware fall back after plan build failure"
pub type LogReader = dyn Fn(Instant) -> Result<Vec<String>, String>;
pub fn refusal_in(lines: &[String]) -> Option<String>;
pub fn refusal_since(started: Instant) -> Option<String>;   // non-unix: no unified log, always Some (unreadable)
// corpus_kit_providers::onnx_graph_set
pub const REATTEMPT_SECONDS: u64;         // 60: engine re-attempt interval from a fallback
// corpus_kit_providers::onnx_call_bounds (feature "onnx"; the gate, onnx_call_gate, is crate-internal)
pub struct OnnxCallBounds { pub run: Duration, /* private timer */ }
impl OnnxCallBounds {
    pub const LIVE_RUN: Duration;         // 30 s: one session.run
    pub fn live() -> Self;
}
```

Behaviour: CORPUSKIT_SPEC § The Neural Engine rule.
The encoders load through ModelRuntimeKit's `CoreAIModelLoad.load` over every asset of the model: one ladder walk, one placement, and MRK's engine guard on the engine rung and its compiled-entry check on the engine and GPU rungs. CorpusKit's guard is the one the process hands MRK (`CoreAIModelLoad.engineGuard`).
The purge recovery (ModelRuntimeKitProviders' `CoreAICompiledCache.isPurgedSpecialization`, and the `CoreAICompiledCache.purge(package:root:)` clear in `compile`, which never loads again) is Swift-only and Rust has no twin: the signature is Core AI's (Swift's Objective-C error bridge), and the Rust encoders load through ONNX Runtime's Core ML execution provider, whose compiled-graph cache (`onnx-coreml`) holds Core ML plans, not Core AI's precompiled engine entries, and carries no such error.

## Accounting bootstrap: foundation and pending entries (SPEC B-14, 6.1.0)

The contract is SPEC B-14. This section states the surface that exists and the
surface that is pending. The helper names below are Swift `internal` or Rust
`pub(crate)` items; the typed guard is a public enum case.

| Surface | Status | Visibility |
|---|---|---|
| `CorpusKitIngestWork` v1 declaration (`corpus_ingest_work`, `corpus_ingest_model_work`, `corpus_ingest_checkpoints`) | implemented, both ports | internal |
| structural marker reader (bootstrap-needed) | implemented, both ports | internal |
| checkpoint reader (`readCheckpoint` / `read_checkpoint`) and accounting snapshot reader (`readSnapshot` / `read_snapshot`) | implemented, both ports | internal; run in the caller's transaction |
| `CIMV` and `CIAT` frames, pure codecs and exact comparison | implemented, both ports | internal |
| checked epoch successor | implemented, both ports; pure arithmetic, reserves nothing | internal |
| `ingestAccountingMaintenanceRequired` / `IngestAccountingMaintenanceRequired` | implemented, both ports | public enum case (§ 4) |
| counts and basis caller-row-store seams | implemented, both ports; the public defaults keep their signatures and behaviour | internal |
| public bootstrap and context entries, attached and standalone | pending; no signature approved | none |
| journal initialization, accounting writer, shared-token advance, epoch allocator | pending | none |
| READY publisher and resident acknowledgment | pending; depends on SynapseKit's installed-success contract (R-313) | none |
| standalone legacy bootstrap entry and legacy writers | pending; not present on this base | none |

The foundation is not a completed bootstrap and not a concurrency fence. No entry
runs on any shipped path, and no writer advances the journal token.

**Declaration.** Three local, nonreplicated, metadata-only tables, INTEGER signed
64-bit, TIMESTAMP as ISO8601 TEXT, NOT NULL except the named nullable columns, no
index beyond the primary keys.

- `corpus_ingest_work` (key `chunk_id`): source ID, stamp, original write instant,
  admission epoch and sequence, requirements bitmap, lifecycle bitmap, keyword epoch
  and admission sequence.
- `corpus_ingest_model_work` (key `chunk_id`, `model_id`, `model_version`,
  `accounting_epoch`): representation, requirements, basis generation, nullable basis
  digest and codec identity, derived bitmap and sequence, payment bitmap, paid
  sequence and payment revision.
- `corpus_ingest_checkpoints` (key `scope_kind`, `resource_id`): bootstrap version,
  accounting epoch, revision, last admission sequence, maintenance state,
  model-version and snapshot blobs (both NOT NULL; an unbootstrapped snapshot is a
  zero-length blob), update instant.

Bit assignments and cross-column rules are in SPEC B-14. Unknown v1 bits are
rejected. The declaration is not part of the attached profile, and no profile
changes.

**Marker predicate.** An estate row with `scope_kind` `estate`, an empty
`resource_id`, `bootstrap_version` 1, a positive accounting epoch and revision, and
`maintenance_state` `ready`.

**Structural reader.** Checks the public schema ledger version
(`schemaLedgerVersion` / `schema_ledger_version_for`) for the declaration's kit.
Absent or 0: bootstrap needed, with no row query. Version 1: the estate row is read
structurally: an absent marker or a valid incomplete state means needed; a valid
ready marker means not needed, without proving resident installation. Any other
ledger version or a malformed marker is an error. Mapping: a
malformed marker and an unsupported ledger version are `decodingFailure`; an undeclared
or missing table and an I/O failure keep their underlying storage classification, per
port (R-220). The reader issues no schema
ensure, open, table-existence probe, transaction or write.

**Frames.** `CIMV` maps a model version to an opaque codec, and `CIAT` maps a model
ID to epoch, revision and a complete `CIMV`. Both are versioned (version byte 1)
with ASCII magic. Integers are little-endian: 32-bit entry counts and length prefixes,
and 64-bit epochs and revisions. Strings are UTF-8 with a 32-bit length prefix. Keys are compared
as raw UTF-8 bytes. Entries must be strictly increasing and unique, and each frame
must be consumed exactly. Bounds are checked before allocation and narrowing.
Invalid UTF-8, truncation, trailing bytes, unsupported versions and duplicates are
`decodingFailure`. Exact comparison of expected and current typed accounting
snapshots returns the guard on any identity, membership, binding or counter mismatch;
it does not read storage or compare historical stored frames.

**Epoch successor.** 0 to 1 and MAX-1 to MAX. MAX returns
`ingestAccountingMaintenanceRequired` before any mutation. A negative value is
malformed. This is not the chunk clock's `counterExhausted`.

**Counts and basis seams.** The counts restore, load and reset paths and the basis
load and reset paths take the caller's row store internally. Whole reset runs
references, counts, v3 vocabulary, v4 dictionary, v4 payload, skipping absent tables. The public methods keep
their signatures, and the seams open no transaction. The reset helpers clear all
rows in their tables; they do not establish contributor ownership. The caller must
satisfy R-312 before invoking them on shared state.

**Pending entries.** The two bootstrap routes are not present on this base.

| Route | Entry | Status |
|---|---|---|
| GeniusLocusKit attached estate | the content engine's full corpus-path reindex, as the bootstrap entry | pending; no signature approved |
| standalone 1.0 store | legacy `Corpus` full corpus-path reindex, as the bootstrap entry | pending; no legacy entry on this base |

The attached entry's inputs, as the contract requires them: the storage handle that the
held `mootx01 upgrade` estate phase covers, a content source over that same storage
(injected; CorpusKit does not import LocusKit), the model list, and the caller's
instant (`now` / `now_millis`). The mechanism by which the entry learns that the
resident quiesce is in force is part of the pending signature. Outside the hold it
returns the guard before any write. An unaccounted contributor is likewise an
initial zero-write refusal, before any epoch reservation. Under the hold, the
source's active content IDs and current records form the closed cohort; historical
membership remains unknown, with no open-time or empty-store bootstrap.

The pending shared-token chain reads the token before the first write. Each own
transaction compares the exact token carried from the previous step, writes and
advances atomically, and carries that exact result forward. Publication validates
it unchanged. Any mismatch returns the typed guard with no further writes, never a
rebase to the latest token. Late-stale refusal leaves owned shadows for the next
held upgrade's B-30 admission; an ordinary failed reindex still abandons them.
These writer and bootstrap behaviours are not implemented by the foundation.

**Publication order (pending bootstrap contract).** The engine publishes only after its own transaction has ended.
Publishing from inside a caller's open transaction is a documented caller error. The
port outcomes are: Swift SQLite storage refuses with `transactionConflict`, and Rust
SQLite and Swift InMemory storage nest the publish and can see the caller's
uncommitted rows. SynapseKit's deferred-recovery behaviour is its own contract and is
not restated here. A READY marker is written only after every required obligation has
succeeded, the durable publication has validated, and the resident publication has
reported installed success. Until that acknowledgment exists, no READY marker is
written.

## Owned building shadows (SPEC B-30)

No public signature changes. Four calls are now the owners SynapseKit's
`buildingShadowGenerations()` / `building_shadow_generations()` names (SYNAPSEKIT_SPEC
B-16d):

- the engine reindex: Swift `reindex(now:laneScope:)` and
  `reindex(now:budget:laneScope:progress:)`; Rust `reindex`,
  `reindex_with_budget` and `reindex_with_budget_reporting`
- `buildWingLSA` / `build_wing_lsa`
- `reclaimEstateLSA` / `reclaim_estate_lsa`
- `RoomTopicStore.build`

Each call starts by listing the building shadows and keeping those of the models
it owns: trainable slot IDs, `lsa-v1/<wing>`, `lsa-v1` and `nmf-v1/<room>`
respectively. When the call publishes, it resumes such a shadow: it does not begin
a new generation, it re-derives every row into the existing one, and it publishes
that generation. When the call returns or throws without publishing, it abandons
the shadow. Either way, after the call returns no owned model is left `building`.

Two visible effects:

- A budget-skipped engine reindex (`completedModelIDs` empty) and a refused or
  cancelled provider build can now delete an unfinished shadow's rows.
- A completed build that found an unfinished shadow at G publishes G.

`reclaimEstateLSA` / `reclaim_estate_lsa` can throw SynapseKit's shadow-busy refusal. It
comes from `hasServingVectors` / `has_serving_vectors`, which is asked only when `lsa-v1`
has no building shadow and no provider row, so the refusal is raised before any shadow is
begun. Swift rethrows it unchanged; Rust returns it as the call's `Err` string. A caller
tells it from other failures with SynapseKit's busy test, never by its text (ADR 0306).

### The engine reindex publishes its basis with the shadow

Both ports, the five engine reindex entries above. No signature changes.

- Training commits the trainable slots' counts and counts references at training
  time. The new basis row is not written then: it is written only in the publish
  transaction, which flips the trainable models' shadow generation to serving in
  the same storage transaction (SynapseKit `withShadowMutationTransaction` and
  `publishShadowRegistry`; Rust `with_shadow_mutation_transaction` and
  `publish_shadow_registry_into`). A reader of the persisted estate sees the old basis
  with the old generation or the new basis with the new generation, never a mix.
- A pass stopped before publish (a kill, an error, a budget or cancellation skip)
  leaves the old basis serving with the old vectors. Any in-process exit that does
  not publish restores the slots' serving basis in memory.
- While the pass runs, the process's own queries embed with the new basis. The
  estate is rebuilding and makes no serving promise until publish.
- The publish refuses when a trainable model's shadow is no longer `building` at
  the generation the pass began or resumed; the basis is not written. The publish
  is attempted 5 times in all while the shadow boundary is busy. Both refusals are
  a store-unavailable error (Swift throws `CorpusKitError.storeUnavailable`, Rust
  returns `CorpusKitError::StoreUnavailable`). Both ports carry the same texts:
  `reindex publish refused: <model_id> no longer holds its building shadow` when
  a model's shadow is no longer building (`<model_id>` is that model's ID), and
  `reindex publish refused: the shadow mutation boundary stayed busy for 5
  attempts` when every attempt is refused busy.

Rust only, with the `test-seams` feature: `CorpusContentEngine` has
`pub fn publish_busy_refusals(&self) -> u64`. It returns how many busy refusals
the reindex publish commit has met since the engine opened (0 at open), one per
refused attempt. An integration test reads it to prove the attempt count.
`pub fn set_before_reindex_publish(&self, hook: Option<Box<dyn Fn() + Send + Sync>>)`
(also `test-seams` only) sets a hook that runs in every reindex pass that reaches
the end of its re-embed, just before the publish transaction, unless an armed kill
(`arm_reindex_kill_before_publish`) takes the pass first (`None` clears it).
Swift's `_setBeforeReindexPublish(_:)` (internal, `@testable`) sets the async hook
the pass awaits at the same point, skipped the same way when
`_armReindexKillBeforePublish()` is armed.

`trainTrainableSlots` / `train_trainable_slots` called directly (reconcile, migration),
and the first-ingest train, commit basis and counts together at
once, with no shadow. The young-basis settle does not call it directly: it runs the
reindex pass, so its basis rows commit at publish.

One reindex pass runs at a time per engine. Only the engine's reindex entries, its public train
entries and its first-ingest train outside a pass take the gate: Swift's two `reindex` overloads (`reindex(now:laneScope:)`,
`reindex(now:budget:laneScope:progress:)`) and `trainTrainableSlots`; Rust's `reindex`,
`reindex_with_budget_reporting` (`reindex_with_budget` delegates to the latter, so it waits through
it) and `train_trainable_slots`. Each waits for a running pass of the same engine, a reindex or a
settle, to end (a reindex before its Find step; Swift: in arrival order). The first-ingest train
(a direct ingest, or a drain that meets an untrained slot) also waits for the gate outside a pass and
checks again once it holds it, since the pass it waited on may have trained the slot; inside a held
pass (a reindex reaches it there) it takes no gate and trains only that pass's own slots. A keyword-only reindex
(`reindexKeywords()` / `reindex_keywords()`) takes no gate and does not wait. The young-basis settle
never waits, it skips. Once it holds the gate, it checks again that its retrain is still owed (a pass
that ran between its first check and its attempt at the gate may have made the basis stable or caught it up) and returns
without a pass if not. A progress callback (and a test
hook run before publish) must not start a reindex, a direct train or an ingest into an untrained slot
on the same engine: it would
deadlock, in both ports (the Rust pass lock is not re-entrant; a Swift waiter inside a held pass is
never resumed).

A shadow left by a killed pass stays `building` until the owning job's next engine
reindex resumes it (that call starts by listing the building shadows and keeps its
own, above) or a later begin replaces it.

One pending exception (6.1.0, SPEC B-14 and B-30): a late stale-token refusal of the
attached full reindex bootstrap returns with its owned building shadows still in
place, and writes nothing more. The next held `mootx01 upgrade` run's B-30 admission
resumes or abandons them. This path is not yet implemented. An ordinary failed
reindex still abandons every owned building shadow.
