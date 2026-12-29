# CORPUSKIT changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries from the kit changelog

- 2026-10-16 — comment-trim: comments trimmed across CorpusKit's Swift and Rust sources, tests, Package.swift and both Cargo.toml files (27,394 to 26,014 comment lines); history, phase tags and review labels removed and false comments corrected to the code; comment-only.
- 2026-10-16 — capture-lock-contention: Rust InvertedIndexStore writes BM25 postings through the estate storage, and the QueueBackend test doubles implement the stream-scoped drain (queuekit-drain-required).
- 2026-10-16 — test-tempdir-cleanup: every CorpusKit test in both ports removes its temp files on pass and fail (Swift .scratchDirectory trait, Rust ScratchDir guard).
- 2026-10-16 — shadow-reclaim-guard: each shadow-build owner (engine reindex, wing LSA build, RoomTopicStore build) resumes or abandons its building shadows on start, both ports (SPEC B-30).
- 2026-10-16 — windows-osstr: rust-providers engine_refusal builds for Windows (unix path bytes gated to cfg(unix), UTF-8 text compared elsewhere).
- 2026-10-16 — windows-syslog: rust-providers engine_refusal calls syslog(3) only on unix; elsewhere the log check reports the log unreadable (SPEC 3.13.0).
- 2026-10-17 — one-store-per-storage step 2: every CorpusKit VectorStore opener goes through SynapseKit's shared per-storage lookup, both ports (SPEC I-24, 3.14.0).
- 2026-10-17 — comment-review-1017: 63 comment findings fixed (false comments corrected, deferred-work notes restated, history labels removed); comment-only.
- 2026-10-17 — corpuskit-unused-deps: unused LatticeLib (Swift) and substrate-ml (Rust core) dependencies removed.
- 2026-10-17 — removal-stateless-rows: rebuildAfterPhysicalRemoval removes stateless models' vector rows for removed drawers and tombstones them (SPEC 3.16.0).
- 2026-10-17 — removal-trainable-rows: physical-removal rebuild deletes removed drawers' vector rows in every slot and generation, trainable included (SPEC 3.17.0).
- 2026-10-17 — recall-tombstone-filter: recall and every result verb drop tombstoned content ids in every family, both ports; retained shared-family rows are swept once their last claim is released (SPEC I-25, 3.18.0).
- 2026-10-17 — tombstone-followups: the release sweep reads its tombstones through the partial index idx_corpus_index_state_shared_rows_retained, declared with the sweep's own predicate, in both ports (SPEC I-25, 3.19.0); dead Swift reIngestBitmap() deleted.
- 2026-10-17 — tombstone-followups: partial index on shared_rows_retained in both ports, dead reIngestBitmap removed, v1-estate open documented and tested (SPEC/INTERFACE 3.19.0)
- 2026-10-18 — index-after-ladder: comments and SPEC/INTERFACE 3.19.1 follow PersistenceKit's index-after-ladder; CorpusVectorStoreLookup doc names current behaviour.
- 2026-10-19 — comment-drift-1019 and public-path-allowlist: allIndexStates docs state the real use; SPEC/INTERFACE 3.19.2 cite R-71 (shared families)
- 2026-10-19 — ee-path-citations: no CorpusKit file names an EE-only tool path; candle tests take MOOT_CANDLE_MODEL_DIR
- 2026-10-19 — rust-sqlcipher-parity: the core crate's rusqlite dev-dependency uses persistence-kit's sqlcipher features, with a gate test that the linked engine is SQLite 3.53.1 / SQLCipher 4.16.0 (core 447/0).
- 2026-10-20 — private-doc-citations: comments, tests and the lane guide state the fact inline or cite the published SPEC section (ruling R-71, I-25) instead of naming private docs
- 2026-10-20 — mootai-wire-in: compiled-cache text no longer describes the removed inline host; CoreAILoadSentinel guards only the in-process LLMLingua w8a16 load (SPEC/INTERFACE 3.19.3)
- 2026-10-20 — mootai-wire-in: child-death clear named for the mootai child (R-158) in CoreAICompiledCache and the SPEC (SPEC/INTERFACE 3.19.4)
- 2026-10-21 — drain-checkpoint-flake (K-228): the encode drain wait re-arms on per-job outcomes and batch phases, not busy deferrals or same-content holds, in both ports; deterministic Rust busy-progress regression (SPEC/INTERFACE 3.20.0).
- 2026-10-22 — drain-checkpoint-flake (K-276): SPEC/INTERFACE 3.21.0 state the kit-wide lower-kit error rule (R-220), and the drain notes cite it; Rust drain tests renamed to their Swift twins' names (R-14), drain_await_error split into maps_timeout_depths and preserves_other_error, the two late-busy live-barrier tests merged into late_busy_times_out_the_live_barrier over both tables; Swift twin lateBusyPassInvalidatesProgressUntilAClearPassCompletes added (SPEC/INTERFACE 3.21.0).
- 2026-10-22 — corpus-init-error-category (K-283): the legacy `Corpus` init (Swift `init(storage:models:)`, Rust `Corpus::open_many`) throws `invalidConfiguration` / `InvalidConfiguration` for an empty model list instead of `storeUnavailable`, both ports; SPEC/INTERFACE 3.21.1 name the case (the § 6 row and the init precondition), and the red twin tests pass in both ports.
- 2026-10-22 — corpus-progress-determinism (K-321, K-322): the drain-progress tests progressingBatchSettles / progressing_batch_settles no longer read the wall clock (zero no-progress window, scripted outstanding poll that drives one real drain pass, no sleeps), and the Swift late-busy test takes its progress mark per busy pass, both ports, test-only; SPEC/INTERFACE 3.21.2 cite R-71 for the Swift-only physical-removal rebuild and R-241 for the platform embedding providers.
- 2026-10-22 — corpus-k378-gap-label (K-378): Swift `rebuildAfterPhysicalRemoval` is Swift-only by ruling R-71, not a parity gap, in the INTERFACE content-engine concordance row and the lane guide's mapping row and D23; lane-guide SPEC/INTERFACE anchors past SPEC :1062 re-anchored; the 3.19.2 description requote recorded (SPEC/INTERFACE 3.21.3, documentation only).
- 2026-10-22 — corpus-expunge-now (K-379): the removal verb takes the caller-supplied clock in both ports; Swift `removeContent(id:now:)` loses its `Date()` default and Rust `remove_content(id, now_millis)` replaces its `SystemTime::now()` read, so the tombstone updated_at is the caller-supplied instant (SPEC/INTERFACE 4.0.0, MAJOR, R-152 item 3).
- 2026-10-23 — corpus-agents-code-anchors (K-391): packages/kits/CorpusKit/AGENTS.md code anchors (Swift, Rust, manifest and cross-lane `file:line` references) re-pointed to where the cited symbols and text sit now; the claim-false rows D4, D5, D9, D10, D24, D26 and D6 are held in full; D27 is held; D28 is held for its last clause only; D30 is held for its `corpus_tests.rs:284` reference only; D36 is held for its `cold_load` clause only; M2 is held for its "no trait or feature handling" sentence only; the `candle_provider.rs:5` analogue clauses are held in the Internal map and the mapping table's `AppleNLProvider` and `CoreAI{Span,Pair}Inference.swift` rows; all held rows and clauses keep their original anchors pending a K-391 ruling; documentation only.
- 2026-10-23 — corpus-clock-gate-names (K-394): Swift test `k379ClockGateRemoveContentStampsTheCallerInstantIntoUpdatedAt` renamed from `...StampsRemovalInstant` so it pairs with Rust `k379_clock_gate_remove_content_stamps_the_caller_instant_into_updated_at` under R-14; the GeniusLocusKit parity citation already names the Rust form; test-only.
- 2026-10-23 — corpus-agents-drift-rows (K-402): the lane guide's held claim-false drift is removed: the K-391 hold sentence; rows D4, D5, D9, D10, D24, D26 and D27; D28's constant-comment clause, D30's `corpus_tests.rs:284` reference, D36's `cold_load` clause, M2's "no trait or feature handling" sentence (M2 now states the `moot-test.json` trait path) and the `candle_provider.rs:5` analogue clauses; D6 is kept, trimmed to the `Package.swift:53` `swift test --traits` text that is still there; documentation only.
- 2026-10-23 — corpus-agents-drift-rows (K-402, comments): `Package.swift:28-29` no longer says make passes no traits (it passes them from a moot-test.json, which CorpusKit has none of) and `rust-providers/src/lib.rs:53` says the `candle_provider` module is always declared with its contents gated by the `candle` feature; comment-only, no line moved.
- 2026-10-23 — corpus-agents-anchors (K-382): CorpusKit lane guide SPEC and INTERFACE anchors re-pointed to the 4.0.0 documents.
- 2026-10-24 — test-migration-CorpusKit (no K or R ids): CorpusKit tests that ran over 5 seconds now use the smallest data that still crosses each limit they check: chunk sizes, page sizes and candidate pools. The one remaining slow test in each port says why it must wait. No behaviour, SPEC or INTERFACE change.
- 2026-10-24 — corpus-empty-test-files (K-538): Eleven empty Swift test files are removed from CorpusKit. The interface now cites only tests that exist as evidence for each cross-port claim, and it records, as a labelled known divergence, that seven content-engine behaviours are tested only in Rust until the Swift tests are restored. CorpusKit INTERFACE 4.0.2.
- 2026-10-24 — corpus-guide-drift (K-551): the CorpusKit maintainer guide and four code comments now match the code (current anchors, 62 core and 23 provider Rust test files, validation commands, and an honest note that no Swift test reads the MiniLM shared fixture); no behaviour or interface changed.
- 2026-10-24 — corpus-n-provider-fixture-drop: CorpusKit drops an unused five-provider test fixture whose readers and most of whose providers were already retired; no behaviour changed. CorpusKit INTERFACE 4.0.3.
- 2026-10-24 — corpus-manifest-text: the CorpusKit package descriptions now name the providers each port actually ships (Random Indexing, LSA, MiniLM) and say how to enable the Apple NL encoders through make; no behaviour changed.
- 2026-10-24 — corpus-swift-engine-test-gaps (K-538, K-552): the Swift CorpusKit engine regains its seven invariant tests (stale-job rejection, canonical derived keys, same-revision replay, remove, attached open, claims, reindex) as twins of the Rust tests, and the CorpusKit SPEC and INTERFACE share one version again. CorpusKit SPEC and INTERFACE 4.0.4.
- 2026-10-24 — sqlite-open-routing-CorpusKit (R-261, R-272): CorpusKit's remaining direct SQLite opens, seven in Rust tests and one Swift test probe, now go through the shared PersistenceKit entry point. No product behaviour changes.
- 2026-10-25 — corpus-model-lab-role (S-98): CorpusKit's live encoder peak tests describe the model lab by its role and locate its sampler through `KGF_MODEL_LAB`, instead of naming a private repository. Comments only.
- 2026-10-25 — corpus-comment-sweep: CorpusKit source comments in both ports now state current chunking, ingest-queue, reindex, fusion tie-break and stored-chunk decoding behaviour instead of past missions and incidents; no behaviour changes.
- 2026-10-25 — corpus-comment-k655 (K-655): the CorpusKit Rust stored-chunk decoder comment now says what each of its readers does with a row it cannot decode: list reads drop it and a single-chunk read reports it as absent. Comment only.
- 2026-10-25 — filed-at-ms (S-101): SynapseKit's Rust filing timestamp is now named for the unit it always held: `VectorPayloadInput.filed_at_unix_secs` and the matching parameters become `filed_at_ms`, epoch milliseconds, with tests in both ports confirming millisecond precision survives storage (SYNAPSEKIT SPEC and INTERFACE 5.0.0, breaking rename); CorpusKit's Rust vector writes record the exact millisecond the caller supplied instead of rounding to whole seconds, using the renamed field (CORPUSKIT SPEC and INTERFACE 4.0.5).
- 2026-10-25 — corpus-killed-peers-seam: The test showing that a crashed peer's claimed work is recovered now waits for the drainer to actually take the lease back, instead of sleeping a fixed seven seconds. Tests only.
- 2026-10-25 — corpus-k665-open-routing (K-665): CorpusKit timestamp test reads route through the approved SQLite opener.
- 2026-10-25 — corpus-test-gaps: CorpusKit's tests in both ports now check that looking up references for a list containing repeated IDs queries each ID only once; test-only, no change to product behaviour.
- 2026-10-25 — corpus-killed-peers-swift-twin (K-667): CorpusKit's Swift test of reclaiming a killed peer's in-flight work now runs on the content engine and waits on observed lease events rather than a fixed sleep, matching the Rust test; the engine gains a debug-only observer for it. No release behaviour changed.
- 2026-10-25 — corpus-v3-vocab-delete-removal (K-703): CorpusKit's counts persist no longer deletes rows from the legacy v3 vocabulary table in either port; only the current term tables and the counts blob are written. No contract change.
- 2026-10-26 — corpus-counts-legacy-classifier (S-150, S-155): CorpusKit gains owner operations in both ports to inspect and delete retired random-indexing and LSA counts rows; a row is deleted only when no reference row still names its generation, checked and deleted in one serializable transaction, and referenced rows are reported as mixed without failing the upgrade; CorpusKit SPEC and INTERFACE 4.1.1.
- 2026-10-28 — corpus-hlc-shared-generator (S-167, CorpusKit 5.0.0): CorpusKit stamps chunks and queue jobs from one clock of each kind per estate storage, so two ingest paths on one estate never mint the same chunk stamp; Swift chunking takes the caller's instant (a breaking change: `Chunker.chunk` gains a required `now`). CorpusKit SPEC and INTERFACE 5.0.0.
- 2026-10-28 — corpus-test-lock-single (K-724): CorpusKit's two Swift test targets now share one test lock, so their tests cannot run over each other's telemetry counts; no product code changes.


## Earlier entries, moved from CORPUSKIT_INTERFACE.md on 2026-11-11

### 9.1.1 -- 2026-11-10

agent-a5cd014e1df8c34f1 (CorpusKit)

### 9.1.0 -- 2026-11-09

MINOR. No interface change; the version follows the SPEC under VERSIONING.md § 5 rule 6. The SPEC's B-22 guard 6 states the corpus-path sentinel rule: a sentinel holds the ID's indexed revision and digest when it has an index checkpoint, else 0 and `""` (S-448, S-422(c)).

### 9.0.0 -- 2026-11-05

MAJOR (VERSIONING.md § 1.1: consumers must change code). Rust `CorpusContentEngine::bm25_top_k_by_source` and `bm25_top_k_by_source_within` return `CorpusKitResult<Vec<(String, f32)>>`. Rust `InvertedIndexStore::build_index`, `top_k`, `top_k_within` and `document_count` return `StorageResult` and cache nothing on a failed load. `try_top_k_within` is removed, merged into `top_k_within`. Rust `recall`, `bm25_top_k` and `bm25_top_k_within` surface a failed keyword load as `StoreUnavailable`. Swift is unchanged; this matches it (finding F1, S-197 declared reads).

### 8.0.0 -- 2026-11-05

MAJOR. S-303 under R-322: BundleStore's `chunks` declaration is schema version 5 in both ports, with a base hop `0 -> 5` and no 3->4 hop; version 4 stays GeniusLocusKit's retired layout. A stored `"CorpusKit"` 1-4, empty or populated, is refused at open by PersistenceKit's ladder-hole `migrationFailed(version: stored)`, converting nothing (R-287 item 1); Rust kit entry points surface it as `StoreUnavailable`. A populated version-3 store reaches 5 only through `mootx01 upgrade`. Adds the pure backfill derivation `BundleStore.deriveChunkHLC(packed:createdAt:now:)` / `BundleStore::derive_chunk_hlc` and the vectors `chunk_hlc_backfill_vectors_v1.json`. Replaces the 6.0.0 statement that the full-width columns needed no migration step and that an earlier version-3 store must be rebuilt. MAJOR: a schema change consumers must migrate (VERSIONING.md § 1) that redefines an existing requirement.

### 7.0.4 -- 2026-11-05

PATCH. Clarifies that the legacy Corpus drain fires its callback before terminal replies in both ports; no signature change.

### 7.0.3 -- 2026-11-05

PATCH. The three B-22 findings recorded at 6.0.0 are fixed in Rust: the fold-safe guard rejects a non-empty pending delta only when folding is unsafe, counts-path publication stamps the caller's instant, and publication on either path bumps the basis generation. Twin tests: `forcedRiZeroPendingRecordsCountsRestore` / `forced_ri_zero_pending_records_counts_restore`, `countsPathPublicationStampsTrainedAtNow` / `counts_path_publication_stamps_trained_at_now`, and `countsPathPublicationBumpsBasisGeneration` / `counts_path_publication_bumps_basis_generation`. No API, schema or Swift production change.

### 7.0.2 -- 2026-11-04

PATCH. Rust sync lifecycle refusal is `StorageError::BackendUnavailable`, as in Swift (S-295). The unreadable or miskeyed erasure-fact outcome per port is an R-315 caller contract, not a waiver in SPEC § 13.10. Twin test citations follow R-14. No API change.

### 7.0.1 -- 2026-11-04

PATCH. Version follows the SPEC (R-319 disposition in SPEC § 13); no interface change.

### 7.0.0 -- 2026-11-04

6.0.0 is published and 6.1.0 is accepted; S-211 is breaking because expunge requires the caller instant and the one-argument erasure key is removed without a shim. This MAJOR version follows 6.1.0 under VERSIONING § 1.1, § 3.3 and § 5.6.

- Standalone erasure fact (S-211, S-217, S-218, S-248 to S-259; SPEC § 13, B-15, I-1, C-1). Breaking: `Corpus.expunge` takes the caller's instant (Swift `expunge(sourceID:now:)`, Rust `expunge(source_id, now_millis)`, no default, no shim). The erasure row is immutable, one per expunge (S-250); the one-argument key `erasureUUID(for:)` / `erasure_uuid(source_id)` is replaced by `erasureUUID(for:stamp:)` / `erasure_uuid(source_id, stamp)`, and the one-argument form is removed with no shim. New or changed public surface, both ports, all implemented in both ports: `Chunk.deriveID(sourceID:startOffset:text:erasureFrontier:)` (the default `nil` keeps the three-field name) and Rust `Chunk::derive_id_with_erasure_frontier` (the three-argument `derive_id` is retained); the composition state `CorpusSyncEngineStateStore` with `CorpusSyncEngineKind` and `CorpusSyncEngineInitializationState`; `CorpusKitSync.enable`, `CorpusKitSync.pull` and `Corpus.reconcileErasureDerivedState` (`reconcile_erasure_derived_state`). The inbound seam refuses an erasure row whose id is not the derived id for its own stamp, and treats a held id as a no-op. `CorpusKitSync.manifest` adds `corpus_erasures` as a second append-only synced table and advances schemaVersion from 1 to 2. Expunge fences the covered keys of each recorded initialised engine through ConvergenceKit's fence surface (`OutboundFenceStore.fenceEntries` / `fed_outbound_fence_entries`); the composition does not duplicate that fence. The shared vector file `corpus_erasure_identity_vectors.json` is the cross-port identity gate. Open items and unresolved parity findings are listed in the § 7 block and SPEC § 13.10, not accepted as waivers. R-315 documents the direct-helper parity difference: unqualified helpers must not be used to write a source back after held erasure; estate writes use frontier-aware Corpus ingest, a caller contract not enforced by types.

### 6.1.0 -- 2026-11-03

MINOR. Adds the accounting bootstrap foundation in both ports, the typed guard
`ingestAccountingMaintenanceRequired`, and the pending contract of the attached
bootstrap entries (SPEC 6.1.0; S-277, S-278, S-281, S-283; R-312, R-313). SPEC and
INTERFACE move together.

- § 4: `CorpusKitError` gains `ingestAccountingMaintenanceRequired` (Swift, no
  associated value) and `IngestAccountingMaintenanceRequired` (Rust, Display
  "ingest accounting maintenance required"), so the enum has fourteen cases. It is
  not busy, not permanent, and distinct from `counterExhausted`. A consumer that
  switches exhaustively over `CorpusKitError` must handle the new case. The § 9
  concordance row is updated.
- New section "Accounting bootstrap: foundation and pending entries": the internal
  foundation (the `CorpusKitIngestWork` v1 declaration, the structural marker reader,
  the checkpoint and snapshot readers, the `CIMV` and `CIAT` frames, the checked epoch
  successor, and the counts and basis seams that take the caller's row store) is
  implemented with no public signature. The public bootstrap entries, the writer,
  the token advance, the epoch allocator, the READY publisher and the resident
  acknowledgment are pending, and no signature is approved.
- § 1.1 declared reads: the accounting declaration is the caller's to register, and
  the readers never register it.
- Owned building shadows: the late-stale attached bootstrap exception is recorded as
  pending. Every other exit is unchanged.
- Public verbs keep their signatures and behaviour.

### 6.0.0 -- 2026-11-01

Documentation clarification: § 7 states the Swift `InvertedIndexStore`
transaction boundaries alongside the Rust equivalents. A nil `into` on `index`,
`remove(itemID:)` and `deleteAll()` each use an own transaction; passing a
transaction's row store to `index` joins that transaction. Own-transaction
callers must not already be in a transaction on the same storage, because SQLite
refuses nesting. The § 9 concordance points to both surfaces. No API or code
change; the unpublished pair remains at the held 6.0.0 version.

MAJOR. S-187 as scoped by S-188: the chunk clock's full-width ordering key (SPEC
I-26). SPEC and INTERFACE move together. S-194 and S-202 (the record's filed date, the vector filing rule, the enqueue's write instant) and S-200 (SPEC I-2, docs only) ride the same MAJOR. Public signature changes, with no shim:

- Swift `Chunker.chunk(text:sourceID:configuration:now:hlcGenerator:)` throws;
  Rust `chunk`, `chunk_with_default_hlc` return `CorpusKitResult<Vec<Chunk>>`
  (the documented trap is removed). Crate-internal `stamp_chunks` returns
  `CorpusKitResult<()>`.
- Swift `BundleStore.insert(_:now:into:)` replaces `insert(_:into:)`; Rust
  `BundleStore::insert(chunks, now_millis)` replaces `insert(chunks)` and
  `insert_into(chunks, now_millis, rows)` replaces `insert_into(chunks, rows)`.
- `CorpusKitError` gains `counterExhausted` / `CounterExhausted` (§ 4); the
  `storeUnavailable` / `StoreUnavailable` chunk-clock messages are withdrawn.
- `CorpusContentEngine.ingestRefusedContent()` (Rust `ingest_refused_content`) and
  `Corpus.ingestRefusedContent()` are added (§ 1.1, § 7).
- The `chunks` declaration (BundleStore v3, version unchanged) gains
  `physical_time`, `logical_count` and `node_id` (NOT NULL), and
  `idx_chunks_hlc` moves to `(physical_time, logical_count, node_id, id)`. No
  migration step, and no migration code in any port: a store created by an earlier
  build of the v3 declaration, without those columns, is not supported and must be
  rebuilt (no field store exists; R-112, S-188).
- The chunk clock seed is the largest full-width stamp (`selectChunkSeed` /
  `select_chunk_seed`); it installs the generator as stored, never fails, and has no
  lift, epoch or window. The only chunk-clock refusal is the true top
  (`counterExhausted`), permanent and never retried. The seam is `sendPackedHLC` /
  `send_packed_hlc`.
- A permanent refusal of a queued write is replied `.blocked` once, with no retry,
  and recorded as refused content with the structured error (SPEC § 11).
- `CorpusContentEngine.ingestRefusedContent()` is `async throws`, as
  `ingestBlockedOwed()` is: when the index state cannot be read, the store error
  propagates and the recorded refusals are not returned unhealed. Rust
  `ingest_refused_content` returns `CorpusKitResult`. `Corpus.ingestRefusedContent()`
  does not throw.
- `chunk_clock_vectors.json` moves to schema `chunk_clock_vectors_v2` (the
  `expected_refusal` case). Both ports read it.
- Copy-and-commit is per chunk-clock allocation, not the enclosing batch or
  import (SPEC I-26). Direct batch ingest and serial import retain earlier
  committed bundle and keyword-postings windows; sharded import allocates every
  item's stamps before any bundle or postings write, so a stamping refusal imports
  no bundles or postings, without requiring rollback of earlier successful
  in-memory allocations. Typed errors, no-trap behavior and successful
  serial/sharded stamp determinism are unchanged.

- `CorpusContentRecord` (§ 1.1) gains `filedAt: Date` (Swift, required, after `text`) and
  `filed_at_millis: i64` (Rust, required, after `text`). The Swift init becomes
  `init(id:revision:digest:text:filedAt:denseCompositionText:sscFacts:)`. No default and no
  shim: every constructor sets it.
- `CorpusContentSource` (§ 1.1): the source supplies `filedAt` / `filed_at_millis`. No method
  changes.
- Enqueue signatures (§ 1.1 queue verbs): `enqueueChange(_:cursor:writeInstant:)` and
  `enqueueChangeBatch` items carry `writeInstant`; Rust `enqueue_change(job,
  write_instant_millis)` and `enqueue_change_batch(&[(ContentIndexJob, i64)])`. The labels and
  parameter names change from `capturedAt` / `captured_at_millis`. The instant feeds only the
  submission stamp, and the job payload is unchanged.
- Vector filing (SPEC B-9): every vector the content engine writes is filed at its record's
  `filedAt`. `recomposeDenseVector(id:)` / `recompose_dense_vector(id)` take no instant, because
  no write the call makes is dated.
- Counts row unit (S-202, B-9): Rust `PersistedCounts` and `PersistedCountsReference` carry
  `updated_at_millis` (epoch milliseconds, the caller's `now_millis`), replacing `updated_at_secs`;
  `persist_counts_into` takes `updated_at_millis`, and the value is written to the millisecond
  timestamp column unchanged. Rows an earlier build wrote in seconds are rebuildable derived state,
  not converted, and need no migration. Swift stores the full `Date` and is unchanged.
- Standalone drain passages (trait `StandalonePassages`, no public signature change): the Swift drain
  indexes a token-window passage record through the direct path's per-record indexing, writing its
  passage units, passage-keyed vectors (filed at the record's `filedAt`) and coverage at the batch
  instant, as the Rust drain does. Whole-content records keep the batched drain.
- `CorpusKitSync.manifest` doc comment (both ports, documentation only): chunks are insert-only except
  the expunge scrub (`scrubText` / `scrub_text`), which the `.appendOnly` conflict policy does not model.
- `CorpusDocumentStore` capture time (§ 1.1): `filedAt` comes from `corpus_documents.created_at`.
  No schema change.
- Rust drain clock: the counts commit and settle take the batch instant. No signature change.
  The internal estate clock contract (SPEC I-26) separates per-job checkpoints and derived-state
  clearing from batch training, claims, coverage, counts and settle. Rust registers claims once
  at batch time and stamps every coverage flush at that instant, including one forced by a
  mid-batch remove, matching Swift. Direct-index claims keep the caller's write instant and
  vectors keep the record's filed date. Twin shipping-path tests pin these timestamp choices.
- SPEC I-2 (S-200, docs only): the declaration stays `appendOnly: false`; no BundleStore
  signature changes.
- Counts declarations (§ 4): the `PersistedCountsReference` blocks and the `persistCounts` /
  `persist_counts_into` and transaction-scoped `upsert(_:into:)` / `upsert_into` declarations now
  match the code. `PersistedCountsReference` carries `isSubsumed` / `is_subsumed` and
  `growthTermDigests` / `growth_term_digests`; Swift `persistCounts` has `clearsInvalidation: Bool = false`
  and Rust `persist_counts_into` has the mandatory `clears_invalidation: bool`, which is what the sentinel
  flush guard keys on (the sentinel paragraph is corrected to say so).
- Counts restore miss retrains (S-158; SPEC B-22, B-25). No public signature changes. Behaviour of
  existing verbs changes in both ports: `trainTrainableSlots` / `train_trainable_slots` skip an
  established slot on a non-forced call only when its counts restore does not miss; a miss (no
  counts row, the invalidation sentinel, or a stale counts frame) records `corpus(.noCountsRow)` /
  `Corpus(NoCountsRow)` and retrains from the corpus, forced or not, before the capability probe and
  the fold-safe guard. Rust records `FirstTrain`, not `NoCountsRow`, for an absent basis row.
  `basisRetrainOwed()` / `basis_retrain_owed()` also answer true for a trained slot with no counts
  row under its current key, before the growth gate, so the 2.33.0 note that the owed check's
  behaviour is unchanged no longer describes the current owed check. New internal helpers only:
  Swift `restoreMisses`, `hasCountsRow`; Rust `pub(crate) restore_misses`, `has_counts_row`
  (§ 2 `CorpusProviderCountsStore`, "Restore miss"). The `CorpusPathReason.firstTrain` /
  `noCountsRow` doc comments and the training-decision seam text (§ 2), the stale-frame open-path
  and counts-path seam text (§ 2) and the training and retrain-owed rows of § 1.1 "Engine verbs"
  are updated. The B-25 declarations (`basisRetrainOwed()` / `basis_retrain_owed()` and the two
  growth constants) move out of the § 7 `Corpus` blocks, which never declared them in code, into
  a new § 1.1 "Retrain owed" block on `CorpusContentEngine`; their wording is unchanged. Every
  code anchor in the § 1.1 "Engine verbs" table, and the content engine row of the § 9
  concordance, is re-anchored to the current code in both ports. The Rust fold-safe guard firing with
  zero pending references was recorded as a parity difference and not fixed in 6.0.0; 7.0.3 fixes it.
- Declared reads (S-197, S-205, S-220, CorpusKit's share; no public signature change): a new § 1.1
  "Declared reads" block states who declares each table on a storage instance. A CorpusKit store's
  plain constructor (Swift `init(storage:...)`, Rust `new`) registers nothing and relies on the
  composing open (`Corpus`, the engine, `init(standaloneOn:)` / `standalone_on`), while the Rust
  opening factories `BundleStore::open` and `InvertedIndexStore::open_for_storage` register their
  own declaration; the
  frozen / read-only engine registers its profile, VectorStore and claims declarations through
  `openExisting` / `open_existing` in both ports (Rust `open_readonly` now does, replacing its ledger
  version compare; a mismatch is `StoreUnavailable`); `WingLexiconStore` opens its payload declaration
  on its own instance before its first payload read or write and reports a refusal as `unavailable` /
  `Unavailable` (GLK still creates the table); the legacy import queue opens QueueKit's schema on both
  of its `queue.sqlite` connections. The reindex latch's caller precondition is stated (§ 3: LocusKit's
  `manifest` open on the storage, QueueKit's schema on the caller's queue storage; CorpusKit never
  declares another kit's table), and the Rust latch propagates a failed pending count, as Swift does.
- Physical-removal rebuild teardown order (SPEC § 10, Swift only, R-71). No public signature
  change. `rebuildAfterPhysicalRemoval(now:)` deletes basis state before counts, as every other
  teardown in the kit does, so a failure between the two deletes never leaves a basis without its
  counts; the § 1.1 prose states the order. Not a transaction.

### 5.0.0 -- 2026-10-26

MAJOR. S-167. SPEC and INTERFACE move together (SPEC I-26). Swift
`Chunker.chunk(text:sourceID:configuration:now:hlcGenerator:)` adds required
`now: Date` with no default: consumers must pass their instant (VERSIONING.md
§ 1.1 and § 3.3, the same breaking-change class as K-379 in 4.0.0).

- The signatures, explicit-time example and concordance require the caller instant
  in both main chunk functions, and document the caller-owned generator boundary.
  Rust chunk_with_default_hlc keeps its signature for whole-sequence previews/tests
  only, never estate writes; that contract narrowing is part of this MAJOR.
- One internal Storage-instance chunk clock serves legacy Corpus writers; the
  content engine writes no chunks. Seeding projects only HLCs and runs
  `selectChunkSeed` once per Storage instance at first open: sanitise (drop
  undecodable and negative-physical rows, clamp logical to 16 bits), take the
  lexicographic maximum when any physical exceeds mask40, else the maximum low
  value when the span is under 2^39, else the value before the largest gap on the
  2^40 circle (equal largest gaps resolve to the largest index), so a cluster straddling an epoch
  boundary seeds from its chronologically latest row. First installation wins;
  unseeded stamping raises invalidConfiguration / InvalidConfiguration. The first
  nonempty stamp fixes the nearest-epoch lift. The uniqueness contract across
  sequential Storage-instance lifetimes is bounded: persisted instants spanning
  under 2^39 ms and a first stamp at most 2^39 ms after and strictly less than
  2^39 ms before the latest one; a first stamp far after lifts one epoch ahead and
  stays unique, one far before (historical
  imports passing document dates) can collide, and no packed-domain guarantee
  extends past 2^40 ms. An InMemory typed row at or below mask40 seeds as lossy.
  Chunk-only zero clamping follows the chunk vectors. The packed logical carry
  fires when the logical count is negative or exceeds 65535 (a caller-owned
  generator at Int32.max can wrap its logical count to Int32.min, which carries to
  `(physical + 1, 0)`). An empty estate's chunk clock starts from the default fresh generator, so its first
  stamp at the clamped instant 0 has logical count 1. On the estate path, a seed
  lift outside the physical domain and logical-carry physical exhaustion are both
  typed storeUnavailable / StoreUnavailable errors, distinguished by the messages
  `chunk seed epoch exceeds HLC range` and `chunk clock physical time exhausted`.
  Neither is transient: the lift failure repeats for the same seed and caller
  instant, and exhaustion leaves the clock unchanged (no partial commit, Rust lock
  not poisoned) but is permanent for that clock instance, since a stamp at a
  caller instant of Int64.max ratchets it there. Callers pass real instants;
  archival imports pass the import instant; no bound on the caller instant is
  imposed (a recorded limit). The public caller-owned-generator Chunker.chunk /
  chunk stay non-throwing and trap at exhaustion. A poisoned clock lock is a
  Rust-only StoreUnavailable cause. The § 4 error-case comments name these causes.
- The uniqueness bound (b) is inclusive above and strict below: a first stamp
  exactly 2^39 ms before a latest row in the next epoch lifts one epoch down. An
  upward lift carries physical times up to about 2^39 ms (about 17.4 years) ahead
  of the caller instant. Once a historical stamp far before the stored rows is
  persisted, assumption (a) fails for every later Storage-instance lifetime: later
  chunks can lift about one epoch ahead of present-day instants, and a logical
  carry can reach other historical rows. The pinned vector h1_downward_lift_pinned
  documents the first-lifetime collision; a real fix needs a data-derived epoch
  reference, an operator decision outside S-167.
- The non-class-instance Storage refusal (invalidConfiguration, case unchanged)
  now uses one shared wording for the VectorStore lookup and the estate clocks.
- A separate node-1 queue clock serves both Corpus and CorpusContentEngine on
  encode, and Corpus on import. Plain full-width sends have no explicit clamp at
  0 and no carry at 65535. Storage-instance lifetime survives drop/remount in both ports,
  closing the Rust per-mount divergence (O1). Queue reseeding across Storage-instance
  lifetimes remains unavailable in QueueKit, affecting claim order only; its
  remedy is outside this kit. The engine's work instant is derived from the job's
  submission stamp: for a non-negative captured instant it equals the captured
  instant while no earlier submission on the estate's queue clock carried a later
  instant; otherwise it is the later instant (a fresh clock starts at physical 0,
  so a negative captured instant yields physical 0; one opener's captures 1000
  then 999 both stamp physical 1000; interleaved openers can do the same). The
  queue clock sends the caller instant as given, with no explicit clamp.
- The two clock locks are leaf locks: they acquire nothing while held, may be
  taken under a caller queue-state lock, and are never held together. Splitting
  stays outside them; sharded single-writer stamping follows item order. Concurrent
  Storage instances (including decorators) are not coordinated; a later
  non-overlapping instance reseeds from persisted rows. Two processes live at once
  over one estate hold separate Storage instances, so separate chunk and queue
  clocks; their stamps are outside this sequence's uniqueness guarantee.
  Direct inserts, replica rows, packed paging and the separate node-0 reindex
  sequence have explicit limits. This contract applies SubstrateTypes I-28 and S-167 to these
  sequences per Storage instance (simultaneous instances are not coordinated, and
  processes hold separate clocks; see the recorded limits) and leaves ownership of the estate
  audit-log generator untouched.
- Internal source files and chunk- and queue-clock test/vector files (including
  `QueueClockTests.swift`, `queue_clock_tests.rs` and the in-crate
  `estate_clock::tests`) are listed as internal implementation and test assets,
  not public API. Because § 9 rows are public declarations, the internal estate
  clocks take no concordance row: a note after the § 9 table records their
  cross-port pairing with file:line anchors and test bindings. The § 9 Chunker row
  carries file:line anchors and binds the public Rust `chunk_with_default_hlc` (no
  production caller, no Swift twin) to its named test in `chunker_tests.rs`. No
  public clock type or BundleStore ordering/paging change is introduced.
- The § 7 `ingest_batch_import` note now describes the bulk-import path in both
  ports: the Swift twin is the internal `Corpus.ingestBatchImport`, driven by the
  import drain, and both ports write BM25 shards without embedding.

### 4.1.1 -- 2026-10-26

Documentation only, no API or behaviour change (SPEC B-14; settled S-150 and S-155).

- The file split is stated as built. The Swift report types, the Swift store extension methods and the diagnostic inspection are in `Sources/CorpusKit/CorpusCountsUpgrade.swift`. The Rust store methods are in `rust/src/corpus_provider_counts_store.rs` (lines 351-359); the implementation, the frozen validator and the report types are in `rust/src/counts_upgrade.rs`. The inventory, the snippet source labels and the § 9 concordance row say so. The Swift and Rust snippets state their source lines.
- The Rust report and observation derive `Debug`, `Clone`, `PartialEq`, `Eq`; the Rust enums derive `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq` and are `#[non_exhaustive]`. The Swift types are `Sendable` and `Equatable`. The 4.1.0 text omitted `Clone` and `Copy`.
- Isolation: Swift `inspectRetiredLegacyCounts` reads the three tables from the storage row store without a transaction, a diagnostic and not an atomic snapshot. Rust inspection and deletion both run in one Serializable transaction (on SQLite, the writer lock). Neither port writes during inspection, and no inspection result authorizes a deletion.
- A repeated delete reports no observation for the removed key and still reports every other row. The 4.1.0 text said it reported nothing.
- A counts row whose key column is not TEXT, or whose counts column is not a BLOB, is a fatal `storeUnavailable` / `StoreUnavailable`. A malformed frame inside a BLOB is preserved and reported.
- The fixtures' provenance cites the stable v1.0.40 source at `06574f2c377ef384cf814bb99286abd70dc860cd` (annotated tag object `fed073c29c57c9a690a6ef859200dd9f1e20464f`). The earlier receipt SHA was malformed. The proof commit remains supplementary generator provenance. The fixtures are synthetic.

### 4.1.0 -- 2026-10-25

MINOR. Additive public surface, both ports (SPEC B-14; settled S-150 and S-155).

- `CorpusProviderCountsStore.inspectRetiredLegacyCounts() async throws -> CorpusCountsUpgradeReport` and `deleteRetiredLegacyCounts() async throws -> CorpusCountsUpgradeReport` (Swift). `CorpusProviderCountsStore::inspect_retired_legacy_counts(&self) -> CorpusKitResult<CorpusCountsUpgradeReport>` and `delete_retired_legacy_counts(&self) -> CorpusKitResult<CorpusCountsUpgradeReport>` (Rust).
- New report types: `CorpusCountsUpgradeReport` (one `observations` list in key order), `CorpusCountsUpgradeObservation` (model identity, magic hex, format version, classification, reason, action, reference count, retired basis row count), and the enums `CorpusCountsUpgradeClassification`, `CorpusCountsUpgradeReason` and `CorpusCountsUpgradeAction`. Swift values are `Sendable` and `Equatable`; Rust values derive `Debug`, `PartialEq` and `Eq`, and the Rust enums are `#[non_exhaustive]`.
- The retired-key entry deletes only a stock `random-indexing-v1@1.0.0` or `lsa-v1@1.0.0` counts row that it positively owns and that no reference row points at. A retired row with references is classified `mixed` and kept, and does not fail the upgrade. Reference rows are never deleted.
- Documentation narrowed to match: the counts store "never interprets the bytes" and the `BasisBlobFrame` "core never interprets the payload" sentences now name the owner operations as the one exception, which runs on no runtime path, and the sentinel comments say the retired-key entry writes no sentinel. No sentinel, forced retrain, reindex-latch or restore change.
- No existing signature, helper, restore path or reindex latch changes. No production caller invokes the new operations in this version; the upgrade adoption is a later change, and this version does not claim that the migration has run.

### 4.0.5 -- 2026-10-25

Documentation only. No API change.

- Vector `filed_at` instant. The legacy `Corpus` ingest, batch-ingest and reindex paths (`ingest`, `ingestBatch` / `ingest_batch`, `reindex` / `reindex_with_budget`) pass the caller's instant to SynapseKit unchanged in both ports — `now: Date` in Swift and `now_millis` in Rust — so a vector row's `filed_at` is the caller's exact instant. The Rust paths do not divide `now_millis` by 1000. The Rust port fills SynapseKit's `filed_at_ms` field (epoch milliseconds, SynapseKit contracts 5.0.0). The stored `filed_at` column is ISO8601 TEXT with millisecond precision. Training and counts timestamps stay in seconds. No schema change; rows stored before this version are not repaired by an upgrade step (settled S-101).

### 4.0.4 -- 2026-10-24

Documentation only. No API change.

- Known divergence (BUG K-538) closed. The seven Swift engine-invariant tests named in 4.0.2 are restored in `packages/kits/CorpusKit/Tests/CorpusKitTests/CorpusContentEngineTests.swift` under their Rust twins' names (R-14): `derivedKeysAreCanonicalContentIDs`, `staleJobIsRejectedWithoutCheckpointAdvance`, `replayingTheSameRevisionChangesNoDerivedBytes`, `removeClearsDerivedStateAndRecordsCursor`, `attachedEngineOpensWithoutContentTablesAndReturnsDrawerIDs`, `engineClaimsItsRepresentations`, `reindexReindexesEveryActiveContentRow`. The § 9 content-engine row drops the label and names the Swift file beside the Rust tests. The 4.0.1 and 4.0.2 entries are unchanged as history.
- Pair version sync (K-552, R-2). SPEC and INTERFACE carry one version: both are 4.0.4 from here. SPEC 4.0.1 (the engine-clock qualifier, K-551) had left the pair at 4.0.1 / 4.0.3; the SPEC now records 4.0.4 with its own entry.

### 4.0.3 -- 2026-10-24

Documentation and fixture only. No API change.

- Fixture deleted. `Tests/SharedVectors/n_provider_per_signal.json` is removed. The all-five-provider rank-order conformance it pinned appears only in changelog history (SPEC 2.x N-provider entry, this document's 1.4.0 entry); its signals (`ppmi-v1` and the other retired families) are gone from both ports, and the readers `NProviderTests.swift` and `rust/tests/corpus_n_provider_tests.rs` no longer exist. Per-signal reads stay covered by the float-lane tests of both ports (B-16c). The 1.4.0 entry is history and stays as written.

### 4.0.2 -- 2026-10-24

Documentation only. No API change.

- Known divergence (BUG K-538). The Swift port lost seven engine-invariant tests when `CorpusContentEngineTests.swift` was emptied by the dense-lane retirement (stale-job rejection B-19, canonical-ID derived keys I-16, attached-engine open, remove clears derived state, same-revision replay, claims, reindex); their Rust twins in `rust/tests/content_engine_tests.rs` run. The § 9 content-engine row and the 4.0.1 coverage note carry the label. The request `corpus-swift-engine-test-gaps` restores the Swift tests with R-14 twin names and removes the label.

### 4.0.1 -- 2026-10-24

Documentation only. No API change.

- Test files. The 11 zero-byte Swift test files left empty by the dense-lane retirement are removed: `Tests/CorpusKitTests/` TrainableEmbeddingBasisTests, CorpusCountsSentinelContractTests, CorpusContentEngineTests, CountsPathExpungeResidueTests, BasisPersistenceTests, ProvidersTests, ProviderCoverageCrashBoundaryTests, EmbeddingProviderConformanceTests, DensePoolingConformanceTests; `Tests/CorpusKitWholeRecordDenseTests/` NProviderTests, DefaultEnsembleRecallPayoffTests.
- Fixture readers. The test-command note and the § 9 concordance now say that no Swift test reads `Tests/SharedVectors/embedding_provider_vectors.json`. `rust-providers/tests/minilm_conformance_tests.rs` is the only reader, for the `minilm` rows.
- N-provider fixture. No test in either port reads `Tests/SharedVectors/n_provider_per_signal.json` (deleted in 4.0.3). The 1.4.0 entry naming `NProviderTests.swift` and `rust/tests/corpus_n_provider_tests.rs` is history: neither file exists.
- Coverage note. The emptied Swift `CorpusContentEngineTests` carried non-dense engine-invariant tests: stale-job rejection (B-19), canonical-ID derived keys (I-16), attached-engine open, remove clears derived state, same-revision replay, claims, and reindex. Their Rust twins in `rust/tests/content_engine_tests.rs` still run. This is a Swift coverage gap that predates this change and is a Known divergence (BUG K-538, settled by test parity: a behaviour covered in one port only is a gap); 4.0.2 labels it and the request `corpus-swift-engine-test-gaps` restores the Swift tests.
- Evidence rows. The § 9 concordance cites surviving Swift tests: `CorpusContentBoundaryTests.swift` for index-unit policy and operating-mode configuration; `DualTextIndexingTests.swift` and `SSCFactsTests.swift` for canonical recall hits; `ContentDrainBusyStoreTests.swift` for the index-job enqueue/drain JSON round trip and error classification; and `SharedVectorStoreTests.swift` for `invalidConfiguration`. The existing `drainTimeout` clause and all Rust bindings are unchanged. The C-16 dense-pooling contract is unchanged and remains specified and not implemented.

### 4.0.0 -- 2026-10-22

MAJOR. The removal verb takes the caller's clock in both ports (K-379, R-139).

- Content engine removal (§ 1.1 "Engine verbs", § 9 row). Swift `removeContent(id:now:)` (`CorpusContentEngine.swift:4131`) loses its `Date()` default, so `now` is required. Rust `remove_content(id, now_millis)` (`content_engine.rs:981`) takes `now_millis` in place of its `SystemTime::now()` read. The tombstone's `updated_at` is the caller's instant in both ports, and the removal path reads no engine clock.
- Breaking. Removing a default from a public verb, or adding a required parameter, breaks every call that leaves the argument out (VERSIONING.md § 1.1, § 3.3; R-152 item 3). The callers in GeniusLocusKit (the expunge verb and the integrity sweep, both ports) pass the verb's `now` in GeniusLocusKit's share of the same feature (corpus-expunge-now), which pushes straight after this one.
- The § 9 content-engine row drops `remove_content` from its known gaps. The other gaps are unchanged.

### 3.21.3 -- 2026-10-22

PATCH. Documentation only; no code or API change.

- Physical-removal rebuild (§ 9, K-378). The content-engine concordance row moves Swift `rebuildAfterPhysicalRemoval` out of its known gaps into an accepted-difference clause: it is Swift-only by ruling R-71, an accepted difference and not a gap, as § 1.1 states. The row's other gaps (Rust `remove_content` takes no time, Rust `reindex` has no lane scope, Rust `train_trainable_slots` has no budget or bounded-id parameters) are unchanged.
- Description requote. The front-matter `description`'s 3.19.2 clause "ruling R-71 (shared families)" was earlier requoted to single quotes to repair invalid YAML; that requote is recorded here. Cosmetic, no behaviour change.

### 3.21.2 -- 2026-10-22

PATCH. Documentation and tests only; no production code or signature change. Both ports.

- Test determinism (SPEC B-31). The drain-progress tests `progressingBatchSettles` (Swift) and `progressing_batch_settles` (Rust), in `ContentDrainProgressTests.swift` and the Rust engine queue unit tests, no longer depend on wall-clock timing: an injected zero no-progress window, a scripted outstanding count and hand-driven drain passes, with no sleeps. The Swift late-busy test takes its progress mark inside its loop, as the Rust twin does. Test-only.
- Physical-removal rebuild (§ 1.1, K-321). The `rebuildAfterPhysicalRemoval(now:)` row is marked Swift-only and an accepted difference under ruling R-71, not a gap; its Swift cite is refreshed. The paragraph below the table cites R-71 for the missing Rust twin: Rust has no physical-removal entry point, and its expunge (`remove_content`) clears every slot, so it needs no rebuild path. Documentation only.
- Platform embedding providers (§ 7, § 9, K-322). The `EmbeddingModel` / `EmbeddingModelConfig` section, the selector row of the concordance and the **Exempt** legend cite ruling R-241: Apple NaturalLanguage (`nlEmbedding`, `nlContextualEmbedding`) is Swift-only and candle MiniLM (`CandleNL`) is Rust-only, with float values that differ by design. `deterministic`, `randomIndexing` and `lsa` stay paired and agree bit for bit. Documentation only.

### 3.21.1 -- 2026-10-22

PATCH. Corrects the legacy `Corpus` initialiser (`init(storage:models:)` in Swift, `Corpus::open_many` in Rust): an empty model list throws `CorpusKitError.invalidConfiguration` (Rust `CorpusKitError::InvalidConfiguration`) with the message "Corpus requires at least one embedding model", where it threw `storeUnavailable` (K-283, corpus-init-error-category). The precondition on `init(storage:models:)` names the error, and the `invalidConfiguration` case comment lists the empty-model-list cause. No signature change. Both ports.

### 3.21.0 -- 2026-10-22

MINOR. States the kit-wide rule for unclassified lower-kit errors in § 4 (SPEC § 6, R-220): Swift rethrows them unchanged, `CancellationError` included; Rust returns them as `StoreUnavailable` carrying the operation's context and the error's `Debug` text. The SPEC § 6 error table governs every category it names, so `drainTimeout` and the other classified errors never take this path. The § 1.1 engine drain note and the legacy `Corpus.awaitIngestDrain` doc comment cite the rule. Documentation only; no CorpusKit API or code change. Both ports.

### 3.20.0 -- 2026-10-21

MINOR. Adds the `CorpusKitError.drainTimeout(pending:inFlight:)` case in Swift and `CorpusKitError::DrainTimeout { pending, in_flight }` in Rust (§ 4), the drain barrier contract B-31 (SPEC § 9.3), and the Rust engine verb `await_ingest_drain_within(window)` (§ 1.1). The engine's `awaitIngestDrain(timeout:)` / `await_ingest_drain_within(window)` restart their no-progress window on per-job and per-phase progress as well as on a new low in the queue's outstanding count; only counter ticks after the most recent busy-failed pass can re-arm an expired attempt, and only when the counter also moved since that attempt began. Each busy failure records the current counter, invalidating earlier preparation and phase ticks, including those before a late postings flush or checkpoint/counts commit failed busy; non-busy failures are unchanged. A window with no progress throws `drainTimeout` / `DrainTimeout`. Before this, both Rust waiters (the engine and the legacy `Corpus` latch) reported any queue error, a timeout included, as `StoreUnavailable`, and both Swift waiters threw the raw queue error; every other queue error keeps that reporting. The legacy `Corpus.awaitIngestDrain` now throws `drainTimeout` and still re-arms on the outstanding count alone. The § 9 concordance row for `CorpusKitError` lists twelve cases. Both ports.

### 3.19.4 -- 2026-10-20

PATCH. Documentation only; no CorpusKit API or code change. The child-death clear is described as the clear after the `mootai` child dies (every fact-extraction and classifier model runs in that child, R-158), not after a classifier worker child.

### 3.19.3 -- 2026-10-20

PATCH. Documentation only; no CorpusKit API or code change. The compiled-cache text no longer describes an inline host: `CoreAILoadSentinel` guards only the in-process LLMLingua w8a16 load, and `mootx01` and `mootx01-daemon` run the encoders and that load (the product's single `mootai` child runs the hosted models).

### 3.19.2 -- 2026-10-19

PATCH. Documentation only; no CorpusKit API or code change. The citations of the R-71 shared-families ruling (SPEC I-25 and its 3.18.0 changelog entry, INTERFACE 3.18.0 entry) read "ruling R-71 (shared families)"; they no longer say the ruling is unfiled or name the team or a path (R-136).

### 3.19.1 -- 2026-10-18

PATCH. No CorpusKit API or code change (comments only, both ports). PersistenceKit 7.5.0 (PersistenceKit SPEC I-7) creates declared indices after the migration ladder and the version stamp, so the partial index `idx_corpus_index_state_shared_rows_retained` is now built after the v1 to v2 step adds `operational_bitmap`, and a v1 estate opens on PostgreSQL as well as SQLite. This supersedes the PostgreSQL v1 open failure recorded in 3.19.0. PostgreSQL ordering is tested in PersistenceKit (both ports); CorpusKit's own v1 open tests run on SQLite. Index definition, predicate and returned rows unchanged.

### 3.19.0 -- 2026-10-17

Release-sweep partial index (SPEC I-25, 3.19.0, both ports). `sharedRowsRetainedContentIDs()` / `shared_rows_retained_content_ids` queries the single predicate `operational_bitmap & 65537 = 65537` (removed bit 0 and bit 16), and the store declares the partial index `idx_corpus_index_state_shared_rows_retained` on `corpus_index_state(content_id)` with that same predicate. The index is created idempotently on every open with no schema version change and no migration step. It is created before the migration ladder runs: a v1 estate (no `operational_bitmap` yet) opens on SQLite through the double-quoted-name fallback, and fails to open on PostgreSQL with "column does not exist"; neither kit handles the PostgreSQL case. On PostgreSQL the mask is a bound parameter, so the planner can match the partial index only when it plans with the bound values; this has not been measured on PostgreSQL. Results do not depend on whether the index is used. No public signature changes.

### 3.18.0 -- 2026-10-17

Recall tombstone filter (SPEC I-25, both ports), citing ruling R-71 (shared families). `CorpusContentEngine` `recall`, the keyword reads (`bm25TopK`, `bm25TopKBySource`, with and without `within`), the float-lane nearest and farthest reads (with and without a scope) and `queryStoredSignal` exclude a content ID whose index-state row carries the removed bit, in every representation family. Added on `CorpusIndexStateStore` in both ports: `removedContentIDs(among:)` / `removed_content_ids`, `sharedRowsRetainedContentIDs()` / `shared_rows_retained_content_ids`, `clearSharedRowsRetained(contentIDs:)` / `clear_shared_rows_retained`, a `sharedRowsRetained` flag on `softRemove` / `soft_remove`, and `CorpusIndexState.isSharedRowsRetained` / `is_shared_rows_retained()` for bit 16. Also added on the index-state store in both ports: `clearAllExceptRetainedTombstones()` / `clear_all_except_retained_tombstones()`, which `destroyRecallIndex` uses to keep retained tombstones. `clearAll()` / `clear_all()` on the index-state store is unchanged. `InvertedIndexStore::clear_all` and `CorpusProviderCoverageStore.clearAll()` are unchanged.

### 3.17.0 -- 2026-10-17

The Swift-only `rebuildAfterPhysicalRemoval(now:)` (SPEC § 10) now deletes the vector rows of each removed ID under every slot, trainable included, before it clears BM25, counts and basis state. Before this change it left trainable slots' rows to the shadow swap. The § 1.1 table row and its prose describe the new scope. The claim-aware vector-key helper lost its slot filter and stays private. No public signature changes. Rust has no physical-removal rebuild. Its `remove_content` already deletes every slot's rows in every generation (`clear_derived_state` to `delete_derived_rows`, `rust/src/content_engine.rs:967`, `:2549`, `:2492`; SynapseKit `delete_vectors`, `packages/kits/SynapseKit/rust/src/vector_store.rs:3171`, no generation predicate).

### 3.16.0 -- 2026-10-17

The Swift-only `rebuildAfterPhysicalRemoval(now:)` (SPEC § 10) deletes the non-trainable vector rows of each removed ID, clears its coverage and passage rows, and soft-deletes its index-state row, before it clears BM25, counts and basis state. The § 1.1 table row and its prose describe these steps. The claim-aware vector-key helper that the remove, destroy and rebuild paths share is private. No public signature changes.

### 3.15.1 -- 2026-10-17

Version aligned with CORPUSKIT_SPEC 3.15.1 (R-2): the Rust providers crate drops its unused `lattice-lib` and `eidetic-lib` dependencies. No content changes here; the core dependency list is unchanged.

### 3.15.0 -- 2026-10-17

§ 1: the Rust core dependency list drops `substrate-ml`, which the core crate no longer declares (nothing in it used the crate; `corpus-kit-providers` keeps it). Manifest-only, no signature change.

### 3.14.0 -- 2026-10-16

Construction resolves the VectorStore through SynapseKit's shared-per-storage lookup in both ports: the Swift `Corpus` and `CorpusContentEngine` initialisers call `VectorStore.shared(for:sidecarURL:)`, and the Rust `Corpus` and `CorpusContentEngine` constructors call `VectorStore::shared_for`. Openers over one storage instance hold one store (SPEC I-24). A sidecar conflict is refused at open with `CorpusKitError.invalidConfiguration` / `CorpusKitError::InvalidConfiguration`, and a non-class Swift storage is refused with the same case. The § 1 inventory lists the internal `CorpusVectorStoreLookup.swift`. The § 1.1 construction paragraph, the § 4 `invalidConfiguration` comment and the `sharedVectorStore` doc comment are updated. No public signature changes.

### 3.13.0 -- 2026-10-16

Version aligned with CORPUSKIT_SPEC 3.13.0 (R-2: a SPEC and its INTERFACE carry one version). No content changes.

### 3.12.1 -- 2026-10-16

`engine_refusal::refusal_since` notes its answer where there is no unified log (not unix): always a refusal, the log unreadable (SPEC 3.13.0, § The Neural Engine rule). No signature changes.

### 3.12.0 -- 2026-10-16

Added the "Owned building shadows" section (SPEC B-30, R-62). The engine reindex entries, `buildWingLSA` / `build_wing_lsa`, `reclaimEstateLSA` / `reclaim_estate_lsa` and `RoomTopicStore.build` list SynapseKit's building shadows when they start. They resume the shadow of an owned model when they publish, and abandon it otherwise, in both ports. No signature changes.

### 3.11.1 -- 2026-10-15

Rust `IngestPostingsShard` is built on `persistence_kit::SqliteShard`: `create(path, &EstateConfiguration)` keys the shard with the estate configuration's key, the key `Storage::merge_shard` attaches it under (it was keyed from the install `db.key`, so an estate opened with another explicit key could not merge); errors are `StorageError`. `rusqlite` leaves the core crate's runtime dependencies. The § 1 dependency note and the § 7 Rust surface subsection are updated.

### 3.11.0 -- 2026-10-15

Rust `InvertedIndexStore` persists through the estate storage instead of a private `rusqlite` connection on the estate database. Added: `new(storage)`, `open_for_storage`, `open_readonly_for_storage`, `index_into`, `index_batch`, `durable_commit_count`; `index`, `merge_shard`, `remove`, `clear_all`, `top_k`, `top_k_within`, `build_index` and `document_count` stay, with `StorageError` replacing `rusqlite::Error`; `fold_postings` returns `()`. Removed: `open(Connection)`, `begin_batch`, `commit_batch`, `rollback_batch`, `set_wal_autocheckpoint`. The concordance row is re-anchored, the `rusqlite` dependency note is narrowed to the import shard files, and § 7 gains the "`InvertedIndexStore` Rust surface" subsection listing the surface and the slice write order.

### 3.10.0 -- 2026-10-14

`CoreAICompiledCache.productProcessNames` is now `["mootai", "mootx01", "mootx01-daemon"]`, so the default `processNames` of both `clear` overloads also clear `mootai` entries. The Rust port has no Core AI cache and is unchanged.

### 3.9.0 -- 2026-10-14

Brought into line with the code, every claim re-checked against both ports
(Swift `Sources/`, Rust `rust/` and `rust-providers/`). Additions: § 1.1 now
documents the content engine's whole public surface, paired: `CorpusContentConfiguration`
/ `CorpusOperatingMode`, the `init(storage:configuration:source:models:frozen:)`,
`init(standaloneOn:models:)` and passage-gated `init(standaloneOn:indexUnit:models:)`
constructors with Rust `open`, `open_readonly`, `standalone_on` and
`standalone_on_with_policy`, and an engine-verb table (ingest, index, structural
index, apply change, process job, feed cursor, coverage, keyword top-k, reindex,
training, backfill, counts, removal, teardown, sub-span rerank, blocked records)
plus the queue verbs. The Swift-only, SPI-gated `rebuildAfterPhysicalRemoval(now:)`
is listed with its missing Rust twin. Corrections of the same capability under a
wrong name or shape: the engine construction (`vectorStorage:mode:indexUnitPolicy:embeddingModels:`
was not the signature), the push verbs `applyChange(_:cursor:now:)` /
`apply_change` documented beside the engine-side feed pull, `rebuildFromSource` →
`reindex(now:laneScope:)`, `CorpusHit` → `CorpusContentHit` (and the recall that
returns it is `CorpusContentEngine.recall`, not `Corpus.recall`), the content
values (`revision` is `Int64` / `i64`, `digest` is a hex `String`, the change cursor
is an opaque `String` with no separate type, the record carries
`denseCompositionText` and `sscFacts`), the source and store protocols
(`record(for:)`, `records(for:)`, `changes(since:limit:)`, `activeContentIDs`;
`put` returns the record, removal is `remove(id:now:)`), the error enum (eleven cases
in both ports; the mode-violation case is `attachedModeViolation`), the
`EmbeddingModel` / `EmbeddingModelConfig` case lists, `BM25Parameters`' file and
derives. § 1 lists three library products and the two traits; the
`CorpusKitWholeRecordDense` float lane is a product, not a trait, and the Rust
float lane is always compiled. § 6 test commands go through `make`. § 9 rows carry
current file:line anchors, implemented § 1.1 rows move from Accepted target to
Confirmed, new rows cover the configuration, the engine and the index job, and a
**Not present in code** status replaces **Confirmed** where neither port declares
the type. Surface this document describes that no code has is kept, marked as not
present where a status or shipped-state claim said otherwise: the
`miniLM`/`mpNet`/`embeddingGemma` model cases, `MPNetTextProvider`,
`EmbeddingGemmaProvider`, `FDCProvider`, `PpmiProvider`, `NmfProvider`, the
`contentUnavailable` and `migrationIncomplete` errors, and the Swift embedding
conformance test. The 1.26.0 entry no longer names a repository tool path.
§ 7.1 cites SPEC B-16d, the independent stored RI read's number since SPEC 2.49.0 (it was the second B-16b).
The engine-side feed pull `applySourceChanges(now:)` / `apply_source_changes` is
kept as described surface beside `applyChange` / `processJob`, marked
**Not present in code** (both ports); the caller-driven feed sentence now states
current code with that gap named. § 2's Rust training-path seam is
`training_path_decisions() -> BTreeMap<String, TrainingPathDecision>` (on the
engine and on `Corpus`), not a per-model `_training_path_decision`; the Swift
`_trainingPathDecision(for:)` is on the engine and on `Corpus`. The § 1 file
inventory marks `FdcProvider.swift`, `MPNetTextProvider.swift`,
`EmbeddingGemmaProvider.swift`, `PpmiProvider.swift`, `NmfProvider.swift`, the
Rust core `embedding_provider.rs` and the MPNet/EmbeddingGemma entries of
`text_providers.rs` as **Not present in code**; the providers section carries a
section-level marker (MiniLM present, MPNet and EmbeddingGemma not), the
`FdcProvider` paragraph no longer says the crate ships it, and the
`APPLE_ENCODERS` retention sentence is repaired.

### 3.8.1 -- 2026-10-13

Changelog wording: process references removed. No contract change.

### 3.8.0 -- 2026-10-13
`ModelProcessPolicy` (Swift) and `process_policy` (Rust) move to ModelRuntimeKit, which
CorpusKitProviders now depends on (ModelRuntimeKit depends only on libs); new `CorpusKitHosting` / `hosting`, the
encoder's and the scorer's loaders for ModelRuntimeKit's `ModelHost`.

### 3.7.0 -- 2026-10-13
Swift `ModelProcessPolicy` (the engine refusal rule) and Rust `process_policy` (the rule
and the ONNX Runtime intra-op thread count): CORPUSKIT_SPEC 2.47.0.

### 3.6.2 -- 2026-10-12

Combines the entries of two development lines (one to 3.6.1, the other to 2.43.0). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, newest date first. Reconciled: the wing lexicon keeps the first line's foldBatch / foldMutations(changes:) and WingLexiconChange; ComputePlacement keeps the requested-unit ladder (on / fallback(unit, reason:)); reattemptEngine gains the second line's CPU-to-GPU step and MOOTX01_ENCODER_UNIT=gpu.

### 2.43.0 -- 2026-10-09

Additive, both ports (SPEC 2.45.0, B-16c, the scoped dense reads): Swift `CorpusContentEngine.floatNearestPerSignalWithDiscrimination(query:queryVectors:limit:metric:within:)` and `floatFarthestPerSignal(query:limit:metric:within:)`; Rust `CorpusContentEngine::float_nearest_per_signal_with_discrimination_within(query, query_vectors, limit, metric, scope)` and `float_farthest_per_signal_within(query, limit, metric, scope)`. Package-internal (Swift): `CorpusContentEngine.indexesWholeContent`. No existing signature or result changes; the dense back-fill (`floatSimilarityPerSignal(queryVectors:contentIDs:metric:)` / `float_similarity_per_signal_embedded`) now shares its read-and-score step with the scoped reads, with the same values.

### 2.42.0 -- 2026-10-09

Additive, both ports (SPEC 2.44.0, B-27): Swift `CorpusContentRecord.lexicalIndexText`, `CorpusContentEngine.KeywordReindexReport` and `CorpusContentEngine.reindexKeywords(now:)`; Rust `lexical_index_text`, `KeywordReindexReport` and `CorpusContentEngine::reindex_keywords`, re-exported from the crate root. Behaviour change without a signature change: the Swift encode drain and bulk reindex and the Rust bulk reindex now tokenise `lexicalIndexText`, as the § 1.1 composition sentence already promised.

### 2.41.0 -- 2026-10-09

`content_engine::WRITE_TRANSACTION_RECORDS` (Rust, `pub const`, 2,000) and `CorpusContentEngine.writeTransactionRecords` (Swift, module-internal static): the records one durable write of a whole-content batch commits together (SPEC 2.43.0, B-26 amended). `DEFAULT_REEMBED_CHUNK_SIZE` / `defaultReembedChunkSize` and `set_reembed_chunk_size` / `setReembedChunkSize` now name the records embedded at once, not the records per transaction. No signature change.

### 2.40.0 -- 2026-10-09

`CorpusContentEngine.ingestQueueDepth() async throws -> (pending: Int, inFlight: Int)` is now `public` (Swift); Rust `CorpusContentEngine::ingest_queue_depth()` unchanged. See SPEC 2.42.0.

### 2.39.0 -- 2026-10-09

`CorpusContentDigest.digest(_ bytes: [UInt8])`, additive (Swift; the Rust twin `content_digest_bytes(&[u8])` already took a slice). Both ports now write the 64 hex characters from a table instead of formatting each byte; the text is unchanged, pinned against the per-byte formatter in each port's tests.

### 2.38.0 -- 2026-10-08

`IncrementalCentroid` (both ports) drops `sources`, `replace`, `releaseSourceAddend` / `release_source_addend`, `replace_versioned` and `remove_known`; it gains `members: SourceSetDigest`, `sourceCount` / `source_count()`, `revision`, `add(sourceID:spaceID:revision:vectors:valueRevision:) throws -> Contribution?` / `add(&str, &str, String, &[Vec<f32>], String) -> Result<Option<CentroidContribution>, ContainerCentroidError>` and `remove(sourceID:contribution:knownSum:knownCount:knownRevision:)` / `remove(&str, &CentroidContribution, Option<(&[f32], usize, &str)>)`. New `SourceSetDigest` (`count`, `words`, `insert`, `remove`, `hex`, `revision(label:)`; JSON `{"count", "sum"}`). Rust re-exports `IncrementalCentroid`, `CentroidContribution` and `SourceSetDigest` at the crate root. The only caller is GeniusLocusKit's container-centroid fold.

### 2.37.0 -- 2026-10-08

`CorpusProviderCoverageStore.markCovered(_:now:into:)` / `mark_covered_into(entries, now_millis, rows)`: transaction-scoped coverage write (additive, both ports). The re-embed reports `re-embedding` once per CHUNK (default 20,000 records, SPEC B-26) instead of once per 500; the `RetrainingPhase` and `CorpusRetrainingProgress` shapes are unchanged.

### 2.36.0 -- 2026-10-07

`CorpusContentEngine.liveEncodeContentIDs()` / `live_encode_content_ids()`: the content IDs holding a pending or claimed upsert job on the encode stream, so a producer does not queue an item that already has a job. Both ports.

### 2.35.0 -- 2026-10-07

`CorpusContentEngine` gains `ingestBlockedOwed()` / `ingest_blocked_owed()`: the count of content records the encode drain replied `.blocked` that still lack their index. The drain no longer replies `.blocked` for a busy or locked store: such a job is returned to pending and the worker backs off (50 ms doubling to 2 s). Rust `ContentIngestFailureHook` now returns `Result<(), CorpusKitError>`.

### 2.34.0 -- 2026-10-07

Swift `ComputePlacement.Unit` gains `cpu` and `ComputePlacement.cpuFallback(reason:)`: the CPU is the last rung of the Core AI load ladder after the GPU (SPEC 2.36.0 § 12.2). `reattemptEngine()` lifts a model on the CPU to the engine, else the GPU.

### 2.33.0 -- 2026-10-06

`BasisStore.trainedChunkCount(modelID:modelVersion:)` / `BasisStore::trained_chunk_count` return only the persisted basis's trained count (first part row, metadata columns, no payload). `CorpusIndexStateStore.activeIndexedCount()` (Swift) and `CorpusIndexStateStore::count_excluding(excluded_content_id)` (Rust) count indexed rows with one `COUNT(*)`. `basisRetrainOwed` / `basis_retrain_owed` use them; behaviour and schema are unchanged.

### 2.32.0 -- 2026-10-06

`WingLexiconStore.foldMutations(wingID:mutations:now:into:)` / `fold_mutations` and the `WingLexiconMutation` value replace `foldMutation` / `fold_mutation`; `foldBatch` / `fold_batch` is removed (it had no caller). `ScopedLSAIndex.maxCells` (Swift) names the 2,000,000-cell wing LSA budget the Rust `SCOPED_LSA_MAX_CELLS` already names.

### 3.6.1 -- 2026-10-05

§7.5 wording: the installed-share resolver is the one the encoders and the fact extractor share, not every model lookup. No signature change.

### 3.6.0 -- 2026-10-05

§7.5: the installed-share slot resolves through `MootProductIdentity.InstalledShare` / `moot_product_identity::installed_share`; an executable inside an app bundle belongs to the directory holding the bundle, never a path inside it. Rust's private test seam is `model_dir_for_executable` (an injected executable, not an executable directory). Slot 1 is named the configured directory.

### 3.5.0 -- 2026-10-05

PERSISTENCEKIT_SPEC B-2a: every block writes through its own handle. `BundleStore.insert(_:into:)` / `insert_into` and
`RemovedSourceStore.clearRemoved(_:into:)` / `clear_removed_into` write through
a given row store; the ingest windows pass their block's. The `insert`
signatures now state their real return (the newly inserted chunks). Rust ingest
windows fold the source map and maintained counts after the window commits, as
Swift does.

### 3.4.1 -- 2026-10-05

The decode seams are
test-only: Swift `WingLexiconDecodeProbe` is SPI `Testing`, Rust
`counts_decodes_on_this_thread` exists only with the `test-seams` feature.

### 3.4.0 -- 2026-10-05

Both ports. `WingLexiconStore.foldMutations` /
`fold_mutations` and `WingLexiconChange` added; the single-change
`foldMutation` / `fold_mutation` is removed (a single change is a batch of one).
Test seams, not published surface: `WingLexiconDecodeProbe` (Swift SPI
`Testing`) and `WingLexiconStore::counts_decodes_on_this_thread` (Rust
`test-seams` feature).

### 3.3.0 -- 2026-10-05

`CoreAIEngineGuard.LogUnavailable`, `loggingSwitchedOff`; Rust `LOG_READ_SECONDS`, `REATTEMPT_SECONDS`;
`with_log_reader` is test-only.

### 3.2.0 -- 2026-10-05

§ The Neural Engine rule: `CoreAIEngineGuard`, `CoreAIEngineRefusal`, `CoreAICompiledCache` (moved
from the app), `EncoderError.engineRefused` / `EngineRefused`, Rust `engine_refusal`; both ports.

### 3.1.0 -- 2026-10-04

§ 10.1: `CrossEncoderEffort`, the recall effort level table, both ports; additive.

### 3.0.0 -- 2026-10-03

Compute-unit preferences, both ports. Breaking:
`ComputePlacement.gpuFallback(reason:)` is removed; `.fallback(.gpu,
reason:)` builds the same value. Swift: `ComputePlacement.Unit` gains `cpu`
and `fallbackOrder`; `ComputePlacement` gains `on(_:)` and
`fallback(_:reason:)`; `SpanEncoderFactory.make` and
`PairScorerFactory.make` take `runtimeAccounting:` and
`computeUnit: ComputePlacement.Unit = .neuralEngine`; `CoreAISpanInference`
and `CoreAIPairInference` take `computeUnit:` with no default. Rust: the
`PlacementUnit` / `ComputePlacement` types and `compute_placement()` on the
span traits are listed; the factories' batch and accounting variants take
`unit: PlacementUnit`; `OnnxGraphSet::open`, `OnnxSpanInference::load` and
`OnnxPairInference::load` take the unit; `candle_placement::{span_on_cpu,
pair_on_cpu}` report a candle seam's CPU fallback.

### 2.32.0 -- 2026-10-02

Combines the entries of two development lines (one to 2.26.0, the other to 2.31.0). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, the first-named line's first.

### 2.26.0 -- 2026-10-01

Combines the entries of two development lines (one to 2.25.0, the other to 2.25.0). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, the first-named line's first.

### 2.25.0 -- 2026-10-01

Combines the entries of two development lines (one to 2.24.0, the other to 2.23.2). The two lines numbered some versions independently, so a version number can appear twice below.

### 2.24.0 (2026-09-30)

Rust providers (feature `candle`) add `candle_provider::span_tokenizer(model_dir, max_tokens)`, the span encoder's tokenizer loader, which `CandleNLProvider` uses. It and `pair_tokenizer` load `tokenizer.json` with `encode_special_tokens` on, so literal special-token text is ordinary text as in Swift `WordPieceTokenizer`; the exception 2.23.2 recorded is gone.

### 2.23.2 (2026-09-29)

`WordPieceTokenizer` names its parity contract with the Rust `tokenizers` BERT pipeline, its one exception (literal special-token text), and the shared reference vector. No signature changes.


### 2.31.0 -- 2026-10-02

Rust: `corpus_kit::encoder` gains `ComputePlacement { unit: PlacementUnit,
fallback_reason: Option<String>, provider: String }` with `on`, `fallback`
and `Display` (`neural-engine`, `cpu (fallback: <reason>)`),
`PlacementUnit::{NeuralEngine, Gpu, Cpu}::as_str`, `EncoderRuntime::{Onnx,
Candle}` (`parse`, `as_str`, `Default` = `Onnx`),
`configured_encoder_runtime()` and `ENCODER_RUNTIME_ENVIRONMENT_KEY`
(`MOOTX01_ENCODER_RUNTIME`); `SpanInference`, `SpanEncoder`, `PairInference`
and `PairScorer` gain `fn compute_placement(&self) -> Option<ComputePlacement>`
(default `None`; the provider-backed encoder and scorer and the accounting
wrappers forward it). `corpus_kit_providers` gains `InferenceShape {rows,
length}` (`entrypoint_name`, `cells`, `from_entrypoint_name`,
`from_graph_file_name`), `ShapeLadder::{new, from_entrypoint_names,
from_graph_file_names, shapes, smallest, max_rows, max_length,
shape_holding, capacity_for_length, plan, run_planned}` and `Chunk {indices,
shape}` (always compiled); under feature `onnx`: `OnnxSpanInference::{load,
artifact_name, shapes}` and `OnnxPairInference::{load, shapes, encode_pair}`
(the `SpanInference` / `PairInference` seams, `backend` `"onnx"`),
`onnx_tokenizer::OnnxTokenizer::{from_vocabulary, encode, encode_pair,
pad_id, max_tokens}` and `PairTokens {ids, type_ids}`,
`onnx_span_inference::{pad_chunk, artifact_name_for}`,
`onnx_pair_inference::pad_pairs`; `SpanEncoderFactory::make_with_runtime(spec,
model_dir, batch_size, threads, runtime)` and
`PairScorerFactory::make_with_runtime(profile, model_dir, batch_size,
runtime)`; every other `make*` reads `configured_encoder_runtime()`. Swift
unchanged.

### 2.30.0 -- 2026-10-02

The Core AI seams (`CoreAISpanInference`, `CoreAIPairInference`) read their
shape set from the loaded asset (`ShapeLadder`, internal) and plan a batch
onto the smallest shape that holds each chunk; `CoreAIPairInference.fixedLength`
reports the ladder's longest shape instead of nil. No public signature
changes. Swift only.

### 2.29.0 -- 2026-10-02

§ 9 inverted index row (SPEC 2.31.0, B-16b): the query path
works on dense item ordinals in item-id order, both ports. No public
signature changes: `ImpactPosting`, `SparseHit`, `topK` / `top_k`,
`exhaustiveScan` / `exhaustive_scan` and `scopedTopK` / `scoped_top_k` keep
their item-id strings. Results unchanged.

### 2.28.0 -- 2026-10-02

§ 9 inverted index row (SPEC 2.30.0, B-16b): WAND and BMW keep the cursor
order incrementally instead of re-sorting every step, both ports. No public
signature changes; results unchanged.

### 2.27.0 -- 2026-10-02

§ 9: the inverted index rows (SPEC 2.29.0, B-16b). No public
signature changes. The internal posting cursor is logarithmic per step in
both ports, result-identical. The concordance rows now give the current
declaration lines and state that both ports expose the `Algorithm` selector
(Swift `InvertedIndex.Algorithm`, default `.blockMaxWand`).

### 2.26.0 -- 2026-10-01

Swift only (SPEC 2.28.0): `ComputePlacement`; `computePlacement()` and
`reattemptEngine()` on `SpanEncoder`, `SpanInference`, `PairScorer` and
`PairInference` (defaults `nil` and a no-op; `ProviderSpanEncoder`,
`ProviderPairScorer` and the Core AI seams implement them). The Core AI
seams' inputs are Int16 ids and segments and a Float16 mask on the asset's
static entrypoint per padded shape, the output fp16 read as `Float`.

### 2.25.0 -- 2026-10-01

Additive, both ports (SPEC 2.27.0): `CorpusContentEngine.embedQueryPerSignal(_:)` / `embed_query_per_signal(query)`; `floatSimilarityPerSignal(queryVectors:contentIDs:metric:)` / `float_similarity_per_signal_embedded(query_vectors, content_ids, metric)`, one batched payload read per signal; `floatNearestPerSignalWithDiscrimination(query:queryVectors:limit:metric:)` / `float_nearest_per_signal_with_discrimination_embedded(query, query_vectors, limit, metric)`. `floatSimilarityPerSignal(query:contentIDs:metric:)` keeps its signature and result and now embeds once then calls the embedded form.

### 2.24.0 -- 2026-09-29

`CorpusContentEngine.floatSimilarityPerSignal(query:contentIDs:metric:)` / `float_similarity_per_signal(query, content_ids, metric)` (`CorpusKitWholeRecordDense` / `float_lane`): per-signal similarity of the stored whole-record vectors of named content ids to the query, read by id, on the lane's own similarity convention; the dense back-fill of the recall rows (GENIUSLOCUSKIT_SPEC 4.28.0).

### 2.23.2 -- 2026-09-28

Combines the entries of two development lines (one to 2.19.0, the other to 2.23.1). The two lines numbered some versions independently, so a version number can appear twice below.

### 2.19.0 (2026-09-26)


### 2.23.1 (2026-09-28)

Removed links to private lab records and lab/test commentary; the contract text is unchanged.

### 2.23.0 (2026-09-26)

The Core AI seams (`CoreAISpanInference`, `CoreAIPairInference`) pad onto the
`InferenceShape` ladder (rows 1/16/64, length 32/64/128/256/512) and drop the
padded rows. Core AI specialises and keeps a program per input shape; padding
to the chunk's own longest text exhausted the Neural Engine's program pool
(ADR-028 E3 amended). No public signature changes.

### 2.22.0: 2026-09-26

Combine the selected/scoped signal, lexicon and room-topic interfaces with retrain progress and owed-basis discovery.

### 2.18.0 (2026-09-25)

`basisRetrainOwed` / `basis_retrain_owed` and the two growth constants
(CORPUSKIT_SPEC B-25).

### 2.17.0: parallel branch records

This version number was used independently on the two branches.

**One line (2026-09-22):**

Add the selected attached-engine read and generation-change contract; retain all-provider float APIs.

**Other line (2026-09-25):**

`reindex(now:budget:laneScope:progress:)` / `reindex_with_budget_reporting`,
`RetrainingPhase`, `CorpusRetrainingProgress` (CORPUSKIT_SPEC B-24).

### 2.16.0 (2026-09-22)


Scope-first lexical read (B-16a), both ports: `InvertedIndex.scopedTopK` /
`scoped_top_k`, `InvertedIndexStore.topK(queryTerms:k:parameters:isAllowed:)` /
`top_k_within`, `CorpusContentEngine.bm25TopK(query:limit:within:)` /
`bm25_top_k_within`, `bm25TopKBySource(query:limit:within:)` /
`bm25_top_k_by_source_within`.

### 2.15.0 (2026-09-20)

Rust: `ProviderSpanEncoder.with_threads` / `threads`,
`ENCODE_THREADS_ENVIRONMENT_KEY`, `configured_encode_threads`;
`SpanEncoderFactory.make_with_batch` takes `threads`. Swift:
`SpanEncoderThreads` (read for the activation log line, not applied).
ADR-030 D6.

### 2.14.0 (2026-09-18)

ADR-029: `CoreMLSpanInference` removed; `CoreAISpanInference` is unconditional
(no availability annotation, no asset selector). `CoreAIPairInference` added:
the cross encoder's batched pair seam over its `.aimodel`. The package declares
macOS 27 / iOS 27. Swift only.

### 2.13.0 (2026-09-18)

ADR-028 E3/E4: `CoreAISpanInference` added (CorpusKitProviders, macOS 27 /
iOS 27, behind `canImport(CoreAI)`): the batched seam over an `.aimodel`
with dynamic batch and sequence and a CLS-pooled output. `SpanEncoderFactory.make`
becomes `async` and selects it when the directory holds the asset; the CoreML
seam is unchanged and stays the floor. Swift only.

### 2.12.0 (2026-09-18)

`CoreMLSpanInference` batching and input assembly notes; `CandleNLProvider` runs on every host core (ADR-028 E2–E5). No public signature changes.

### 2.11.0 (2026-09-16)

`reindex(now:budget:laneScope:)` / `reindex_with_budget` are called with the backstop budget only; the `corpus.lsa_retraining` settings keys are gone.

### 2.10.0 (2026-09-16)

`reindex(now:budget:laneScope:)` / `reindex_with_budget` train on a capped sample and embed every document; no document-limit refusal.

### 2.7.0 -- 2026-09-08

Cross-encoder contract (§ 10.1), both ports: profile, pair scorer and seam,
directive, pair tokenization, factories and the resolver entry. Signatures
in `CROSSENCODER_INTERFACE.md`.

### 2.6.0 -- 2026-09-07

Sub-span scoring budget, both ports. New types `SubSpanBudget`
(`maxRecordBytes` / `max_record_bytes`, `maxWindows` / `max_windows`,
`.default` / `DEFAULT` = 16,384 bytes and 1,024 windows) and
`SubSpanScoringOutcome` (`scores`, `truncated`, `unscoredIDs` /
`unscored_ids`, `windowsEmbedded` / `windows_embedded`; `.empty` /
`Default`). `SubSpanScoring.score(query:candidateIDs:source:provider:windowTokens:overlapTokens:budget:)`
/ `sub_span_scoring::score(query, ids, source, provider, window, overlap, budget)`,
`CorpusContentEngine.scoreSubSpans(query:candidateIDs:budget:)` /
`score_sub_spans(query, ids, budget)` and
`Corpus.scoreSubSpans(query:sourceIDs:budget:)` /
`Corpus::score_sub_spans(query, ids, budget)` return the outcome (Swift
defaults the budget to `.default`). `SubSpanScoring.cappedText(_:maxBytes:)`
/ `sub_span_scoring::capped_text` is the shared byte cut. The crate root
re-exports `SubSpanBudget`, `SubSpanScoringOutcome` and `capped_text`.

### 2.5.0 -- 2026-09-07
`CorpusContentEngine.claimedLanes` (Swift, `static let [Int]`) /
`corpus_kit::CLAIMED_LANES` (Rust, `pub const`): `[0]` in the default build,
`[0, 1]` under `WholeRecordDense` / `whole-record-dense`. Every claim,
reconcile, shared-family, remove and destroy path names its lanes through it
(SPEC 2.4.0). Trait `LSA` (define `MOOTX01_LSA`, enables `DenseFamilies`) on
the CorpusKit package and cargo feature `lsa` (`corpus-kit-providers/lsa =
["dense-families"]`, `corpus-kit/lsa = ["corpus-kit-providers/lsa",
"dense-families"]`): `LsaProvider` (Swift `CorpusKitProviders`, Rust
`corpus_kit_providers::lsa` with `LsaProvider`, `LSA_DEFAULT_RANK`,
`LSA_PROJECTION_SEED`) and the LSA member of `defaultEnsemble()` /
`default_ensemble()` exist only under it. The DenseFamilies ensemble is four
members (RI, PPMI, NMF, FDC). Additive (MINOR).

### 2.4.0 -- 2026-09-07
WholeRecordDense sidecar (trait `WholeRecordDense`, define
`MOOTX01_WHOLE_RECORD_DENSE`; cargo feature `whole-record-dense`;
`DenseFamilies` / `dense-families` enables it). New library product
`CorpusKitWholeRecordDense` (target of the same name, every file gated) holds
`FloatLaneOutcome`, `FloatDiscriminationSignal`, `Corpus.floatNearest(query:limit:)`,
`floatNearestPerSignal`, `floatFarthestPerSignal`,
`floatNearestPerSignalWithDiscrimination`, `_testForceFloatStoreError`, and
`CorpusContentEngine.floatNearest`, `floatNearestPerSignal(query:limit:metric:)`,
`floatFarthestPerSignal`, `floatNearestPerSignalWithDiscrimination`,
`recomposeDenseVector(id:now:)`, `_testForceFloatStoreError`. Rust: the same
names in `corpus::float_lane` (re-exported from the crate root under the
feature) and `content_engine::float_lane`. The default build has none of
these and writes no `vectorIndex` 1 rows at ingest. Unchanged in every build:
`embedFloat`, `embedPair`, `scoreSubSpans`, the provider protocol, the
representation claims for `vectorIndex` 0 and 1. Tests of the sidecar live in
`CorpusKitWholeRecordDenseTests` / `tests/float_lane_tests.rs` (the Rust
binary needs `test-seams` as well).

### 2.3.0 -- 2026-09-07
`Corpus.init(storage:models:)` / `Corpus::open` / `open_many` and
`CorpusContentEngine.init` / `CorpusContentEngine::open` call the SynapseKit
ledger preparation (`VectorStore.prepareSchemaLedger(storage:)`, and for the
engine also `VectorRepresentationClaims.prepareSchemaLedger(storage:)`; Rust
`prepare_schema_ledger`) before migrating each SynapseKit declaration (SPEC
B-12, SYNAPSEKIT_SPEC I-10). A conflicted ledger (rows under both ids) is
left in place with one warning and construction continues, so the estate
still opens; only a failed rename call fails construction with
`CorpusKitError.storeUnavailable` / `StoreUnavailable`. No signature changes;
additive (MINOR).

### 2.2.0 -- 2026-09-06
`EncoderModelSeed` consumers recorded: the GeniusLocusKit activation path
seeds the active `encoder_models` row from the constants at every open of an
estate whose manifest names the encoder, and the `mootx01 upgrade` backfill
seeds it over a closed estate; both ports build the row through one
GeniusLocusKit seam (`defaultEncoderModelRow(isActive:)` /
`default_encoder_model_row`). The constants themselves are unchanged.

### 2.1.0 -- 2026-09-06
`CorpusIndexStateStore.schemaDeclaration` / `schema_declaration()` reaches
version 4 (kit-ID `CorpusKitIndexState`): `corpus_index_state` no longer
declares `composition_policy`; the v3→v4 migration is a `dropColumn` of that
column (CORPUSKIT_SPEC 2.1.0). No method changes; `CorpusIndexState` and
`advance` are unchanged. Populated estates reach v4 through the
GeniusLocusKit 1.5→1.6 capsule.

### 2.0.0 -- 2026-09-06

Corrected the default ensemble to random indexing. Removed live platform
adapter declarations and identified optional record-vector APIs.

### 1.36.0 -- 2026-09-05
One index composition (CORPUSKIT_SPEC 1.28.0). Removed from the public
surface, both ports: `IndexCompositionPolicy`, `LexicalIndexSource`,
`DenseIndexSource`; `CorpusContentConfiguration.compositionPolicy` and its
init parameter (Rust `composition_policy()`, `with_composition_policy`);
`CorpusContentEngine.compositionPolicy` (Rust `composition_policy()`);
`CorpusIndexState.compositionPolicyID` and its init parameter (Rust
`composition_policy_id` field); `CorpusIndexStateStore
.mismatchedCompositionPolicy(configuredPolicyID:)` (Rust
`mismatched_composition_policy`); `CorpusKitError.compositionPolicyMismatch`
(Rust `CompositionPolicyMismatch`). `CorpusContentEngine.init` loses
`reindexPending:`; Rust `CorpusContentEngine::open` loses its trailing
`reindex_pending: bool`. The `corpus_index_state.composition_policy` column
stays declared and unread.

### 1.33.0 -- 2026-09-05
Encoder Rerank Program: § 10 added. Core: `EncoderModelSpec` (+ `.floor`),
`EncoderError`, `SpanEncoder`, `SpanInference`, `EmbeddingProviderSpanInference`,
`ProviderSpanEncoder`, `Spanner`; Rust `corpus_kit::encoder` with the same
names plus `DEFAULT_ENCODER_BATCH_SIZE`, and crate-root re-exports of
`EncoderError`, `EncoderModelSpec`, `SpanEncoder`. Providers:
`SpanEncoderFactory` (`make`, `hexDigest`), `WordPieceTokenizer`,
`CoreAISpanInference`, `CoreAIPairInference` (Swift); `SpanEncoderFactory` (`make`,
`make_with_batch`, `hex_digest`), `VOCABULARY_FILE_NAME`,
`CandleNLProvider::load_with_max_tokens` and its `SpanInference` conformance
(Rust, `candle` feature). Shared fixture
`SynapseKit/Tests/Fixtures/encoder/spanner_vectors.json`.

### 1.32.0 -- 2026-09-05
Distributional pooling. `RandomIndexingProvider` gains `finalize()` (the
lifecycle PPMI always had), `documentCount`, `inverseDocumentFrequency(forTerm:)`
and `corpusMeanDirection`; `PpmiProvider` gains the same three reads; `NmfProvider`
gains `corpusMeanDirection`. `embed` / `embedFloat` / `embedPair` on RI, PPMI and
NMF now pool through the fitted IDF table and unit corpus-mean direction (one
function for documents and queries; see "Pooling"). New public support:
`DistributionalPooling` (Swift) / `distributional_pooling` (Rust),
`smoothedInverseDocumentFrequency` / `smoothed_inverse_document_frequency`,
`TermDocumentCounts.addDocumentTerms`, `documentFrequency(of:)`,
`inverseDocumentFrequency(of:)`, `documentFrequencies`,
`init(restoredDocumentFrequencies:documentCount:)` and the Rust twins;
`BasisWriter.writeStringF32Map` / `BasisReader.readStringF32Map` and twins.
`basisFormatVersion` / `BASIS_FORMAT_VERSION` 1 → 2 with the v2 blob layouts
documented above; a v1 blob is refused by every reader. Core gains
`BasisBlobFrame` / `basis_blob_frame`; `CorpusProviderCountsStore.restoreCounts(into:)`
/ `restore_counts_into` return `false` for a stale-frame counts row. The RI
initializer signature is documented as it ships (`modelID`, `modelVersion`,
`projectionSeed`). Shared fixture `dense_pooling_vectors.json` added; the basis
and canonical fixtures were regenerated under the 1.0.0 fixture envelope.

### 1.31.0 -- 2026-09-04
Cross-reference updated: VECTORKIT_SPEC.md and VECTORKIT_INTERFACE.md renamed to SYNAPSEKIT_SPEC.md and SYNAPSEKIT_INTERFACE.md; VectorKit renamed to SynapseKit throughout. No behavioral changes.

### 1.30.0 -- 2026-09-03

Drain workers never own their engine. Swift: the `Corpus` encode and import
workers and the `CorpusContentEngine` content worker resolve `self` weakly for
one pass at a time (`ingestDrainPass` / `importDrainPass` / `contentDrainPass`
over `DrainLoopState`) and hold nothing between passes, so releasing the last
reference of a mounted engine runs `deinit`. Rust: the worker threads hold a
`Weak` and upgrade per pass; `impl Drop for CorpusContentEngine` added (twin
of the existing `impl Drop for Corpus`); `drop_ingest_queue` skips the join
when called from the worker thread itself; the content worker releases its
encode lease on exit as the legacy worker does. A host that released a mounted
engine without `dropIngestQueue` / `drop_ingest_queue` left the worker
indexing under an engine nobody could reach.

### 1.29.0 -- 2026-09-03

Rust `CorpusContentEngine::open` gains a trailing `reindex_pending: bool`
(twin of Swift `reindexPending`); every serving open passes `false`. Rust
`CorpusKitError::CompositionPolicyMismatch(String)` added, detail
`recorded=<id>;configured=<id>` byte-identical to the Swift associated value;
`Display` prefixes `composition policy mismatch: `. Rust
`CorpusIndexStateStore::mismatched_composition_policy(&self, configured_policy_id:
&str) -> CorpusKitResult<Option<String>>` added (twin of
`mismatchedCompositionPolicy(configuredPolicyID:)`: zero rows never mismatch,
the feed-cursor sentinel row is skipped, only lexically-indexed non-removed
rows participate, an empty recorded id reads as `current()`, the first
disagreeing effective id in ascending content-id order is returned).

### 1.28.0 -- 2026-09-03

Swift `CorpusContentEngine.init(storage:configuration:source:models:reindexPending:)`
gains `reindexPending: Bool = false` (skips the open-time composition-policy
mismatch check for a caller that rebuilds every lane before serving). Rust
`CorpusContentConfiguration::with_composition_policy(IndexCompositionPolicy)
-> Self` and `composition_policy() -> IndexCompositionPolicy` added; `new`
starts at `IndexCompositionPolicy::current()`. Rust
`CorpusContentEngine::composition_policy() -> IndexCompositionPolicy` added
(twin of Swift `compositionPolicy`); the engine writes the configured id
into `corpus_index_state.composition_policy` on every row. Rust
`IndexCompositionPolicy`, `LexicalIndexSource`, `DenseIndexSource` now
derive `Copy`. Doc comments on the policy types describe the stored estate
setting; no other signature changed.

### 1.26.1 -- 2026-08-26

Hedging-vocabulary sweep (Bob ruling 2026-08-25): normative prose now states facts as facts. No contract change.

### 1.26.0 -- 2026-08-26

#72: added `NeuralEmbedProvider`, engine-neutral neural embedding provider, the Swift twin of the Rust neural-embed backend (the Rust-side backend was renamed from the engine-leaking `candle-spike`). Model ID `"neural-embed-v1"`, version `"1.0.0"`, projection seed constant `neuralEmbedProjectionSeed: UInt64` = `0x4E45_5545_4D42_4431` (`"NEUEMBD1"`). Shape: `NLTagger` (.tokenType, word unit) tokens mean-pooled over `NLEmbedding.wordEmbedding` vectors; UNNORMALIZED (raw magnitude preserved, same l2/dot rationale as `AppleNLProvider`). Gated `#if canImport(NaturalLanguage)`. OFF by default: wired only when `embedding_provider` is provisioned to `"neural-embed-v1"`. Absent OS model or zero covered tokens returns empty floats / `.zero` engram. Prose referencing the inference engine by name replaced with engine-neutral wording (the engine is an invisible backend detail).

### 1.25.0 -- 2026-08-21

Added `AppleNLProvider`: OS-bundled sentence embedding provider using `NLEmbedding.vector(for:)`. Returns UNNORMALIZED float vectors (raw magnitude preserved); this is the provider that unblocks l2 and dot float-NN metrics (`Float-NN metrics l2/dot` deliberate-gap row in COVERAGE.md). Model ID `"apple-nl-v1"`, version `"1.0.0"`. Projection seed constant `appleNLProviderProjectionSeed: UInt64` = `0x4150_4E4C_5241_5731` (`"APNLRAW1"`). Methods: `embed`, `embedFloat`, `embedPair`, `embedBatch`. Gated `#if canImport(NaturalLanguage)`. Sanctioned Swift-only divergence: no Rust port (NaturalLanguage.framework is Apple-only). Vectors key to storage partitions separate from `NLEmbeddingProvider` (different model_id and projection seed, per I-4). Absent OS model returns empty floats / `.zero` engram (fail-quiet, not a throw).

### 1.24.0 -- 2026-08-20

Added `TrailerGrammar.lexicalSupplement(fromDenseText:) -> String` (Rust: `trailer_lexical_supplement::lexical_supplement`). Returns a space followed by the inner text of the last well-formed trailer block in the dense text, or `""` when no well-formed block is found (fail-quiet). Delimiter constants `TrailerGrammar.open` / `.close` = `"(*["` / `"]*)"`.

### 1.23.0 -- 2026-08-15

Extended the `CorpusProviderCountsStore` sentinel contract to both ports. Added Swift statics `invalidatedCountsSentinel: Data` and `isInvalidatedCounts(_:) -> Bool` to the actor, matching the existing Rust module-level items. Documented the already-shipping `persistCounts(provider:modelID:modelVersion:documentCount:vocabSize:updatedAt:into:)` / `persist_counts_into` and `restoreCounts(into:modelID:modelVersion:) -> Bool` / `restore_counts_into` in both port blocks; the methods are not new, their sentinel behaviour is. The restore methods intercept the sentinel before the v4 term-row branch. The persist methods include a sentinel-preserving flush guard that skips writing when the provider's maintained vocabulary is empty and the stored row already carries the sentinel. Updated the sentinel-description paragraph to cover both ports and removed the Rust-only framing.

### 1.22.0 -- 2026-08-15

Added the counts-invalidation sentinel contract to the `CorpusProviderCountsStore` section. New module-level items in `corpus_provider_counts_store` (Rust port only): `INVALIDATED_COUNTS_SENTINEL` (an empty byte slice the upgrade migration writes to invalidate stale provider counts while preserving the `doc_count` and `vocab_size` growth anchors) and `is_invalidated_counts(bytes: &[u8]) -> bool` (the shared predicate). Callers must check the predicate before passing bytes to any provider decoder. `restore_counts_into` performs this check internally and returns `Ok(false)` for a sentinel blob. A non-empty but undecodable blob still propagates `DecodingFailure`. The Swift port does not yet carry this contract; the gap is recorded as an open finding.

### 1.21.1 -- 2026-08-15

Corrective amendment: added `foldOrderProvenanceUnknown`
/ `FoldOrderProvenanceUnknown` to `CorpusPathReason` in both Swift and Rust. Doc
comment: "the provider's accumulation is order-sensitive and the maintained counts'
fold-order provenance cannot be proven equal to the canonical training order
(standalone RI: live counts fold in ingest-arrival order; from-scratch trains in
active-chunk order)." Added a standalone-vs-attached RI callout block after the Rust
seam declaration clarifying when each reason fires. `deltaNotFoldSafe` is unchanged
and remains the correct reason for attached RI with a non-empty pending delta.
ADDITIVE: no existing signature removed or changed.

### 1.21.0 -- 2026-08-15

Retrain counts path: added `finalizeFromCounts()` /
`finalize_from_counts()` and `countsDeltaFoldSafe` / `counts_delta_fold_safe()`
to the `TrainableEmbeddingBasis` protocol/trait on both ports (SPEC B-22). Added
a new `TrainingPathDecision` / `CorpusPathReason` subsection documenting the six
guard-chain corpus-path reasons and the `.countsRestore` / `.countsDeltaFold`
counts-path outcomes, plus the `_trainingPathDecision(for:)` test seam accessor
on `CorpusContentEngine` (SPEC C-15). ADDITIVE: no existing signature removed
or changed.

### 1.20.0 -- 2026-08-13

- `CorpusContentEngine.onEncoded` callback signature extended from
  `([String]) async -> Void` to `([String], String) async -> Void`
  (Rust `ContentOnEncoded`: `Fn(&[String], &str)`): the second parameter
  is the queue session id that tagged the drain unit's batch claim,
  brackets the unit end-to-end, and feeds the A2 encode-completion audit
  marker written by the GLK orchestrator. Fired once per drain unit from
  `drainContentQueueOnce` (Rust `content_engine_queue.rs`).

### 1.19.0 -- 2026-07-30

`BasisStore` split/reassemble contract. Blobs are stored as N
rows per logical basis entry (`part_index` 0…N−1, max part size 256 MiB),
written atomically, and reassembled in ascending `part_index` order on
load. The public `save`, `load`, `delete`, and `deleteAll` signatures are
unchanged; callers receive the same `Data` blob regardless of how many
parts it was split into. Both Swift and Rust ports conform.

### 1.18.0 -- 2026-07-22

- Attached maintained counts now use a published provider base plus
  reference-only canonical-content deltas. Queue commits no longer serialize
  the complete RI/PPMI counts blobs; provider publication compacts deltas
  atomically. The delta table stores no Drawer text. Document and vocabulary
  anchors commit transactionally with each admitted reference, remain
  nondecreasing across revision/reopen cycles, and drive identical governor
  decisions before and after restart.
- Full `CorpusContentEngine.reindex` operations defer resident-index
  publication across the corpus rewrite and publish once at completion.
- Recorded the FDC cross-port tokenizer and macOS writable-artifact contract.
- Historical shared basis fixtures remain pinned to their 1.0 envelope while
  production trainable-provider defaults remain 1.1.

### 1.17.0 -- 2026-07-20

- Added the shared `CorpusContentSource`/`CorpusContentStore` engine boundary,
  operating modes, canonical `CorpusHit`, and whole-content/range-only passage
  policies for the accepted 1.1 target.
- Limited `Chunk`, `ScoredChunk`, `Chunker`, and `BundleStore` to standalone
  1.0 compatibility; GLK uses no passage content table or chunk identity.
- Added source-change queue payloads, attached/standalone schema profiles, and
  Corpus-owned selective teardown/migration contracts.

### 1.15.0 -- 2026-07-16
Surface audit: documented the full public API of both ports.

**Factual correction:** `Corpus.setOnEncoded(_:)` (method) corrected to
`Corpus.onEncoded` (Swift `var`): the property form is what the Swift source
ships. Rust retains `set_on_encoded<F>(&self, callback: F)` (a method), which is
noted alongside the Swift var.

**Added § 1 layout entries** for source files missing from the layout table:
`BasisStore.swift`, `CorpusProviderCountsStore.swift`, `RemovedSourceStore.swift`,
`CorpusIngestQueue.swift`, `TrainableEmbeddingBasis.swift`, `Engine/`, and all
distributional-provider source files.

**Added `RemovedSourceStore`**: the public actor (Swift) / struct (Rust) that
persists the set of recall-suppressed source IDs. Schema kit-ID
"CorpusKitRemovedSources" v1 (`removed_sources(source_id TEXT PK, removed_at TEXT
ISO8601)`). Four operations: `markRemoved`, `clearRemoved`, `removedIDs`,
`deleteAll`. Both ports at parity.

**Added `FDCProvider`**: the fifth default-ensemble signal, a deterministic
256-dim provider conforming to `EmbeddingProvider` (no training, no inference
closure). Public constants `fdcDimension`, `fdcProjectionSeed`, `fdcNodeVector`.

**Added distributional providers** (`RandomIndexingProvider`, `PpmiProvider`,
`LsaProvider`, `NmfProvider`): individually documented with init params, train /
finalize, diagnostics, `releaseBasis`, and `TrainableEmbeddingBasis` surface
references. Public constants per provider (dimension, nonzeros, window, seed, rank).

**Added missing `Corpus` methods to § 7 (both ports):**
- `expunge(sourceID:)` / `expunge(source_id)`: scrub chunk text then remove from recall (SPEC B-15)
- `bm25TopKBySource(query:limit:)` / `bm25_top_k_by_source`: source-aggregated BM25 recall (Hunter BM25 prefilter lane)
- `bm25TopKBySource(query:limit:within:)` / `bm25_top_k_by_source_within`: the same recall ranked only on the sources in `within` (scope-first lexical read, B-16a); engine seams `InvertedIndex.scopedTopK` / `scoped_top_k`, `InvertedIndexStore.topK(queryTerms:k:parameters:isAllowed:)` / `top_k_within`
- `indexedSourceIDs()` / `indexed_source_ids()`: all source IDs in BundleStore
- `corpusMerkleRoot(for:)` / `corpus_merkle_root`: delegation to BundleStore (Swift doc previously only listed this on BundleStore)
- `globalCorpusMerkleRoot()` / `global_corpus_merkle_root`: same
- `sharedVectorStore` / `shared_vector_store()`: the shared VectorStore accessor for GLK composition
- `embed(_:)` / `embed`: query embed via default provider
- `embedFloat(_:)` / `embed_float`: float-lane embed
- `supportsFloat` / `supports_float()`: float-lane capability flag
- `modelID` / `model_id()`: default provider model ID

**Added Rust-only bulk-import note:** `Corpus::ingest_batch_import` (sharded
phase-P/phase-S pipeline) and associated queue variants (`enqueue_ingest_batch_import`,
`import_queue_depth`). No Swift counterpart.

### 1.14.0 -- 2026-07-12
Additive (contradiction hunter corpus lane): `Corpus.sourceIDs(forChunkIDs:)`
(Swift) / `Corpus::source_ids_for_chunks(&[Uuid])` (Rust): resolve chunk IDs
to their owning source (drawer) IDs from the warm in-memory chunkSourceMap.
No table scan; unmapped IDs are absent from the result. Consumer:
`GeniusLocusKit.huntContradictions` / `EstateCoordinator::hunt_contradictions`
maps the encode pipeline's chunk-keyed vector rows back to drawer pairs so the
hunter's kNN mining works on production estates (which register
`corpus.sharedVectorStore` and hold no drawer-keyed vectors). Both ports at
parity.

### 1.13.0 -- 2026-06-25
T1 (encode mode + QoS throttle): new `EncodeSpeed` enum (`foreground` /
`background`) + `Corpus.setEncodeSpeed(_:)` (Rust `set_encode_speed`). The embed
fan-out in `ingest` / `ingestBatch` is now CONCURRENCY-THROTTLED by the speed:
foreground uses all logical cores, background caps to `cores / 4` (x=4, floor 1)
so a large background import leaves ~75% of the machine free. Uniform across
platforms (`activeProcessorCount` / `available_parallelism`) and identical
Swift↔Rust (a chunked-batch fan-out replaces the prior unbounded task-per-item
spawn). Output is byte-identical regardless of speed: only scheduling changes.

### 1.12.0 -- 2026-06-25
Additive (T6, drain status): `Corpus.ingestQueueDepth() -> (pending, inFlight)`
(Swift) / `ingest_queue_depth(&self) -> (usize, usize)` (Rust), a read-only
probe of the ingest drain's outstanding work. OBSERVES the queue's `new/` +
`cur/` frontiers (via the new `QueueKit.pendingCount` + existing `inFlight`),
never claiming or draining; returns `(0, 0)` when no queue is mounted. Feeds the
GLK `drainStatuses` aggregation and the `moot_drain_status` MCP tool. No change
to the drain pipeline or byte-identity.

### 1.11.0 -- 2026-06-24
Documented the incremental provider-counts table (both ports). New
`CorpusProviderCountsStore` (sibling of `BasisStore`, `corpus_provider_counts`
table, one row per `(model_id, model_version)`, `PersistedCounts` /
`CountsGrowthAnchor`, `upsert` / `load` / `growthAnchor` / `deleteAll`).
`TrainableEmbeddingBasis` gains the maintained-counts seam (`addToCounts`,
`serializeCounts`, `restoreCounts`, `countsVocabularySize`); the Rust trait also
documents `reconstruct_trainable_basis`. `Corpus.maintainedVocabAnchor()` exposes
the vocab-growth anchor the autonomic governor's retrain trigger reads. The
governor's auto-reindex gate moved from a +25-chunk delta to a vocabulary-growth
trigger (NeuronKit). ADDITIVE: no existing surface changed; the counts table is
maintained on write, restored on open, persisted at batch boundaries.

### 1.10.0 -- 2026-06-24
Added two Apple NaturalLanguage embedding providers (the Apple embedding-provider contract), Swift-only
(`#if canImport(NaturalLanguage)`), no Rust counterpart (sanctioned divergence):
`NLEmbeddingProvider` (model_id "apple-nlembedding-v1", seed "APNLEMB1"
`0x4150_4E4C_454D_4231`) and `NLContextualEmbeddingProvider` (model_id
"apple-nlcontextual-v1", seed "APNLCTX1" `0x4150_4E4C_4354_5831`). Both are
item-local (stateless, no TrainableEmbeddingBasis), opt-in (not in the default
ensemble), and gracefully absent when the OS model/asset is unavailable
(embedFloat → [], never throw/crash). Added two EmbeddingModel cases
`.nlEmbedding(provider:)` / `.nlContextualEmbedding(provider:)` behind the same
`#if canImport(NaturalLanguage)` gate. Updated § 1 package layout. ADDITIVE:
no existing provider, EmbeddingModel case, or default changed.

### 1.9.0 -- 2026-06-23
Added the Corpus-owned **ingest pipeline** to § 7: `ingestBatch`,
`mountIngestQueue`, `dropIngestQueue`, `enqueueIngest`, `awaitIngestDrain`,
`drainIngestQueueOnce`, `setOnEncoded` (+ the `onEncoded` callback). A Corpus
now owns its encode queue + drain worker pool and drains itself with no
orchestrator: relocated from GeniusLocusKit's `EncodeIntake`. Rust mount/enqueue
take `&Arc<Self>`; the job payload is the internal `IngestJob` (not public).
Behaviorally specified in CORPUSKIT_SPEC § 11. Additive; no existing signature
removed.

### 1.8.0 -- 2026-06-21
BundleStore schema v2 → v3 (the node-integrity contract §19): all six query methods (`get`, `getMany`, `chunksForSource`, `count`, `allChunks`) now accept an `AsOfCoordinate` parameter for temporal reads (I-12); `count` accepts it for API parity but does not forward it. New `content_hash` BLOB nullable column on `chunks` (hash-on-write via HashingRowStore, I-11). New `corpus_metadata` table (source_id TEXT PK, merkle_root BLOB nullable). New public methods: `corpusMerkleRoot(for:)` / `corpus_merkle_root` returns per-corpus Merkle root (I-13), `globalCorpusMerkleRoot()` / `global_corpus_merkle_root` returns interior hash over all per-corpus roots. Updated schemaDeclaration comment from v2 to v3. Additive; no existing signature removed.

### 1.7.0 -- 2026-06-17
Schema bumps (the forward-compatible ext-slot contract): `chunks` (BundleStore, kit-ID "CorpusKit") v1 → v2 and `corpus_provider_basis` (BasisStore, kit-ID "CorpusKitBasis") v1 → v2, each gaining a nullable `.json` `ext` forward-compat slot. Both ports; inert in 1.0 (NULL / omitted on insert, never read). `chunks.ext` is distinct from the existing per-chunk `metadata` column. Updated the BundleStore / BasisStore schema concordance.

### 1.6.0 -- 2026-06-17
Added `Corpus.floatFarthestPerSignal` / `Corpus::float_farthest_per_signal`:
the per-signal dense float FARTHEST
(anti-similarity) recall. Each held signal surfaces the most DISSIMILAR sources
("find things UNLIKE this"), via `VectorStore.findFarthestFloat`, inverting the
per-source aggregation (max→min cosine) and ranking least-similar first.
floatNearestPerSignal is byte-identical and unchanged. ADDITIVE (MINOR).

### 1.5.0 -- 2026-06-17
Added the public default-ensemble factory: the single definition
of the 1.0 default recall ensemble (RI/PPMI/LSA/NMF/FDC). Swift
`CorpusEnsemble.defaultEnsemble() -> [EmbeddingModel]` in `CorpusKitProviders`;
Rust `corpus_kit_providers::default_ensemble() -> Vec<EmbeddingModelConfig>`.
Constructed fresh per call (per-estate trained state; Rust config not `Clone`).
Threaded by every production provision/open site so the five distributional signals are
the live recall default. ADDITIVE: no existing CorpusKit signature changed.

### 1.4.0 -- 2026-06-17
Added the Corpus N-provider capability + per-signal nearest API ADDITIVE
and back-compatible. New public `Corpus.init(storage:
models:)` (Swift) / `Corpus::open_many` (Rust) builds an ordered collection of
provider slots, one per held model keyed by modelID; the existing
`init(storage:model:)` / `Corpus::open` are PRESERVED and delegate to the N path
with a one-element set (N=1 is byte-identical to the prior single-provider
behaviour). Every fan-out operation (ingest embed, reindex train, remove,
destroy) runs across all held slots, each under its own modelID; the
VectorStore/BasisStore, already keyed by (modelID, modelVersion), hold the N
providers' rows side by side with NO schema change. New public
`Corpus.floatNearestPerSignal(query:limit:)` (Swift) /
`Corpus::float_nearest_per_signal` (Rust) returns one ranked `FloatLaneOutcome`
per held signal tagged by its modelID (the 6b RRF-fusion seam; NO fusion here).
The single-signal entry points (`recall`, `floatNearest`, `embed`, `embedFloat`,
`modelID`, `supportsFloat`) delegate to the default signal (models[0]): every
existing call site compiles unchanged. The production default remains SINGLE
provider; flipping to all-five is a later change, sequenced with the
RRF consumer. Cross-port conformance: an all-five corpus over a fixed corpus yields
per-signal ranked lists with IDENTICAL rank order Swift↔Rust (the float lane is
reproducible-within-config, not four-way bit-identical: raw cosine bits are not
asserted), pinned by `Tests/SharedVectors/n_provider_per_signal.json`
(`NProviderTests.swift` canonical; `rust/tests/corpus_n_provider_tests.rs`
asserts). The single-provider fixture passes unchanged (N=1 proof).
SynapseKit's float lane (Lane D) was made per-modelID so an N-provider corpus's
float rows of differing dimension are queried in isolation (no shared-stride
corruption): see SYNAPSEKIT changelog.

### 1.3.0 -- 2026-06-17
Added the basis-persistence table + Corpus training lifecycle (single
provider). New `BasisStore` actor (Swift) / `BasisStore` struct (Rust) in
CorpusKit core persisting a trained distributional provider's serialized basis
blob in the additive `corpus_provider_basis` table: columns model_id TEXT,
model_version TEXT, basis BLOB, trained_at TIMESTAMP (TEXT ISO8601, never REAL),
trained_chunk_count INTEGER, PK (model_id, model_version); no Bool columns. New
public `Corpus.reindex(now:)` / `Corpus::reindex(now_millis:)` retrains a FRESH
basis on the full corpus and re-embeds every chunk. `Corpus.init`/`open` now
LOAD-ON-OPEN (reconstructs a trained provider from a persisted basis so the dense
lane is trained-ready after restart); `ingest` FIRST-INGEST auto-trains a fresh
basis when a trainable provider has no basis yet (later ingests fold in, no
retrain); `destroyRecallIndex`/`destroy_recall_index` now also wipe basis rows
(no orphans). The Rust `TrainableEmbeddingBasis` trait gains an additive
`reconstruct_trainable_basis` (trainable-returning reconstruct the Corpus needs
to rebuild a fresh provider: train_on_corpus is additive; Swift gets this via
its runtime `as?` cast). Cross-port conformance: ingest → reindex → reopen →
embed reproduces the α canonical RI basis blob byte-for-byte and the canonical
embedding bit patterns on both ports. Additive; no existing API changed.

### 1.2.0 -- 2026-06-16
Added the `TrainableEmbeddingBasis` seam: a new
protocol/trait declared in CorpusKit core that surfaces `trainOnCorpus(texts:)`,
`serializeBasis()`, and a reconstruct path for type-erased providers. The four
distributional providers (`RandomIndexingProvider`, `PpmiProvider`,
`LsaProvider`, `NmfProvider`) conform in `CorpusKitProviders` /
`corpus-kit-providers`; FDC and the deterministic/named-model cases do not.
Added `EmbeddingModel.reconstruct(from:)` + `isTrainable` (Swift) and
`EmbeddingModelConfig::reconstruct` + `is_trainable()` (Rust), and the
`CorpusKitError.notTrainable` / `CorpusKitError::NotTrainable` case for the
non-trainable models. The Rust `TrainableEmbeddingBasis` has `EmbeddingProvider`
as a supertrait, so the trainable `EmbeddingModelConfig` cases now carry
`Box<dyn TrainableEmbeddingBasis>` (upcasting to `Box<dyn EmbeddingProvider>`).
`trainOnCorpus → serializeBasis` reproduces the canonical basis blobs
byte-for-byte on both ports: the seam conformance gate. No persistence,
no Corpus lifecycle change, no runtime behaviour change; additive.

### 1.1.0 -- 2026-06-16
Added the distributional-provider basis serialization API:
`serializeBasis()` / `init(deserializing:)` (Swift) and `serialize_basis()` /
`from_serialized_basis()` (Rust) on `RandomIndexingProvider`, `PpmiProvider`,
`LsaProvider`, and `NmfProvider`, plus the shared little-endian `BasisCodec`
(Swift) / `basis_codec` (Rust) and the `BasisCodecError` Rust enum. Documented
the versioned byte format (magic + format version + little-endian payload), the
round-trip law, and the cross-port byte-identity contract. Purely additive; no
existing API changed.

### 1.0.0 -- 2026-06-14
Established under VERSIONING.md: version number removed from the filename; front matter normalized; baselined at 1.0.0.

### 1.35.0 -- 2026-09-05
Distributional-provider section updated: PPMI, LSA, and NMF
provider headers now note they are dark behind `MOOTX01_DENSE_FAMILIES` /
`dense-families`; RI remains live. Apple NL provider section (NLEmbeddingProvider,
NLContextualEmbeddingProvider, AppleNLProvider) updated: dark behind `APPLE_ENCODERS`
in current production builds. `CorpusEnsemble.defaultEnsemble()` slot description
updated accordingly.

### 1.34.0 -- 2026-09-05
`ModelDirectoryResolver` (Swift) and `model_dir_for` (Rust) added to
`CorpusKitProviders`. `EncoderModelSeed` constants added for the bundled
`minilm-l6-v2-w60` model. Both APIs are purely additive; no existing API changed.

### 1.27.0 -- 2026-09-02
`IndexCompositionPolicy`, `LexicalIndexSource`, `DenseIndexSource` added to
CorpusKit public surface (Swift and Rust). `CorpusContentConfiguration.compositionPolicy`
field added (default `.current`). `CorpusContentEngine.compositionPolicy` read-only
accessor added. `CorpusKitError.compositionPolicyMismatch(String)` added. Schema v3
adds `composition_policy TEXT NOT NULL DEFAULT ""` to `corpus_index_state`; v2→v3
migration via `addColumn`. `mismatchedCompositionPolicy(configuredPolicyID:)` method
added to `CorpusIndexStateStore`.

### 2.18.0 — 2026-09-22

Add representation and scope values with Swift/Rust symbols.

### 2.19.0 — 2026-09-22

Add scoped LSA build/read values, signatures and composition resource seam. Retain defaults.

### 2.20.0 — 2026-09-22

Add PPMI and revision-aware wing-lexicon APIs. The current recall default remains unchanged.

### 2.21.0 — 2026-09-23

Publish concrete room-topic build/read values and operations; retain generalized scope and import proposals separately.

## Earlier entries, moved from CORPUSKIT_SPEC.md on 2026-11-11

### 9.1.0 -- 2026-11-09

MINOR (additive text, no API change). B-22 guard 6 and the skipped-ID paragraph state the corpus path's sequence: it deletes every reference for the provider generation, republishes the basis from the active IDs that resolve (writing subsumed markers for published IDs with no index checkpoint or whose checkpoint differs in revision, digest or index version), and writes one non-subsumed sentinel for each ID still listed that still resolves to `nil` (S-422(c)). A sentinel holds the ID's indexed revision and digest when it has an index checkpoint, else revision 0 and digest `""`; because admission compares digests, a later readmission at the same digest is an idempotent no-op (B-14; S-448). Rust writes the indexed revision and digest, matching Swift; twin test `indexed_unresolved_sentinel_keeps_indexed_revision_and_digest` (Rust).

### 9.0.0 -- 2026-11-05

MAJOR (VERSIONING.md § 1.1: consumers must change code). Rust `CorpusContentEngine::bm25_top_k_by_source` and `bm25_top_k_by_source_within` return `CorpusKitResult<Vec<(String, f32)>>`. Rust `InvertedIndexStore::build_index`, `top_k`, `top_k_within` and `document_count` return `StorageResult` and cache nothing on a failed load. `try_top_k_within` is removed, merged into `top_k_within`. Rust `recall`, `bm25_top_k` and `bm25_top_k_within` surface a failed keyword load as `StoreUnavailable`. Swift is unchanged; this matches it (finding F1, S-197 declared reads). § 13.8 states that Rust keyword reads, attached engine included, return a failed load instead of serving an empty index. The version follows the INTERFACE under VERSIONING.md § 5 rule 6.

### 8.0.0 -- 2026-11-05

MAJOR. S-303 under R-322: BundleStore's `chunks` declaration is schema version 5 in both ports, with a base hop `0 -> 5` and no 3->4 hop; version 4 stays GeniusLocusKit's retired layout. A stored `"CorpusKit"` 1-4, empty or populated, is refused at open by PersistenceKit's ladder-hole `migrationFailed(version: stored)`, converting nothing (R-287 item 1); Rust kit entry points surface it as `StoreUnavailable`. A populated version-3 store reaches 5 only through `mootx01 upgrade`. Adds the pure backfill derivation `BundleStore.deriveChunkHLC(packed:createdAt:now:)` / `BundleStore::derive_chunk_hlc` and the vectors `chunk_hlc_backfill_vectors_v1.json`. Replaces the 6.0.0 statement that the full-width columns needed no migration step and that an earlier version-3 store must be rebuilt. MAJOR: a schema change consumers must migrate (VERSIONING.md § 1) that redefines an existing requirement.

### 7.0.4 -- 2026-11-05

PATCH. No behaviour text change. The version follows the INTERFACE under VERSIONING.md § 5 rule 6.

### 7.0.3 -- 2026-11-05

PATCH. The three B-22 findings recorded at 6.0.0 are fixed in Rust: the fold-safe guard rejects a non-empty pending delta only when folding is unsafe, counts-path publication stamps the caller's instant, and publication on either path bumps the basis generation. Twin tests: `forcedRiZeroPendingRecordsCountsRestore` / `forced_ri_zero_pending_records_counts_restore`, `countsPathPublicationStampsTrainedAtNow` / `counts_path_publication_stamps_trained_at_now`, and `countsPathPublicationBumpsBasisGeneration` / `counts_path_publication_bumps_basis_generation`. No API, schema or Swift production change.

### 7.0.2 -- 2026-11-04

PATCH. Rust sync lifecycle refusal is `StorageError::BackendUnavailable`, as in Swift (S-295). The unreadable or miskeyed erasure-fact outcome per port is an R-315 caller contract, not a waiver in SPEC § 13.10. Twin test citations follow R-14. No API change.

### 7.0.1 -- 2026-11-04

PATCH. Records R-319: a peer's terminal erasure stamp keeps the S-248 refusal in 1.1, and the inbound clock-stamp admission bound is deferred to the 1.2 federation gate (§ 13.1 S-248 paragraph); no behaviour or surface change.

### 7.0.0 -- 2026-11-04

6.0.0 is published and 6.1.0 is accepted; S-211 is breaking because expunge requires the caller instant and the one-argument erasure key is removed without a shim. This MAJOR version follows 6.1.0 under VERSIONING § 1.1, § 3.3 and § 5.6.

- Standalone erasure fact (S-211, S-217, S-218, S-248 to S-259; new § 13; I-1, I-2, I-3, I-11, I-13, I-15, B-15, C-1, C-7). An expunge replicates as an immutable row of `corpus_erasures` (kit-ID `"CorpusKitErasures"` v1, no migration step), whose id is a UUIDv5 over the erasure namespace and `sourceID US physicalTime US logicalCount US nodeID`; the source's erasure frontier is the maximum stamp over its rows, folded on read, and an inbound row under a held id is a no-op. Chunk identity gains a fourth field under a held frontier (S-249; I-1, C-1, § 13.7); a source with no held erasure derives today's id. Coverage, the chunk-clock raise and every ranking surface use the folded frontier; ranking drops covered chunks before the limit and derived cleanup runs for the exact covered chunk IDs (S-251; § 13.8). A valid inbound terminal stamp is kept and scrubs, and a later allocation for another source refuses with counterExhausted, which persists across reopen (S-248). A durable composition state records each engine whose side schema was initialised, enabled or disabled (S-259; § 13.9). Expunge fences the exact covered keys of every recorded initialised engine inside its transaction, through ConvergenceKit's fence surface (S-256; § 13.5). The manifest adds `corpus_erasures` as a second append-only synced table and advances schemaVersion from 1 to 2. The implementation and open items are described in § 13.10; its parity findings remain unresolved, not accepted waivers. R-315 documents the direct-helper parity difference: unqualified helpers must not be used to write a source back after held erasure; estate writes use frontier-aware Corpus ingest, a caller contract not enforced by types.

### 6.1.0 -- 2026-11-03

MINOR. Adds the attached accounting bootstrap contract and the internal accounting
foundation (S-277, S-278, S-281, S-283; R-312, R-313). SPEC and INTERFACE move
together.

- B-14 states the attached bootstrap contract as PENDING: the route by estate kind,
  the place inside the held `mootx01 upgrade` estate phase, the closed cohort, the
  shared-token fence and its exact own-advance chain, the late stale refusal, the
  per-model-ID contributor accounting, and the marker's write order. No entry,
  writer, token advance, epoch allocator, READY publisher or resident
  acknowledgment is implemented in this version.
- B-14 states the foundation, implemented in both ports with no public signature:
  the `CorpusKitIngestWork` v1 declaration (three local, nonreplicated,
  metadata-only tables), the structural marker reader, the checkpoint and snapshot
  readers, the pure accounting frames, the checked epoch successor, and the counts
  and basis restore, load and reset seams that take the caller's row store.
- § 6 and INTERFACE § 4 gain `ingestAccountingMaintenanceRequired` (Swift) /
  `IngestAccountingMaintenanceRequired` (Rust), the typed guard of the foundation.
  It is neither busy nor permanent, and it is distinct from `counterExhausted`. A
  consumer that switches exhaustively over `CorpusKitError` must handle the new case.
- B-30 gains the narrow late-stale exception for the attached bootstrap, pending. An
  ordinary failed reindex still abandons every owned building shadow.
- Public verbs keep their signatures and behaviour. The existing counts and basis
  defaults keep their behaviour.

### 6.0.0 -- 2026-10-28

MAJOR. S-187 as scoped by S-188: the chunk clock's ordering key (I-26, the
standalone passage compatibility surface). S-194 and S-202 (the record's filed date and the
vector filing rule, the enqueue's write instant) and S-200 (I-2, docs only) ride the same
MAJOR. SPEC and INTERFACE move together.
Public contract changes: Swift `Chunker.chunk` throws (Rust `chunk`,
`chunk_with_default_hlc` and the crate-internal `stamp_chunks` return
`CorpusKitResult`), replacing the documented trap; Swift `BundleStore.insert` takes
`now: Date` and Rust `insert` / `insert_into` take `now_millis` (the earlier
signatures are removed, with no shim); `CorpusKitError` gains `counterExhausted` /
`CounterExhausted`; `CorpusContentEngine.ingestRefusedContent()` and
`Corpus.ingestRefusedContent()` (Rust `ingest_refused_content`) are added.

- The standalone `chunks` declaration (BundleStore schema v3, version unchanged,
  no migration step and no migration code) gains `physical_time`, `logical_count`
  and `node_id`, NOT NULL integers written at full width from each chunk's HLC on
  SQLite, PostgreSQL and InMemory alike. A store created by an earlier build of the
  v3 declaration, without those columns, is not supported and must be rebuilt; no
  field store exists (R-112, S-188). The packed `hlc` column stays, filled as
  before, for de-duplication only. The index `idx_chunks_hlc` keeps its name and
  moves to `(physical_time, logical_count, node_id, id)`. Paged reads, sync
  iteration and the clock seed order by the full-width key; no read orders by the
  packed `hlc`.
- The chunk clock seed is the largest full-width stamp (`selectChunkSeed` /
  `select_chunk_seed`: negative physical rows dropped, negative logical clamped to
  0, node ignored). The seed installs the generator exactly as stored. Seeding
  never fails. The epoch lift, the 2^39 window, the epoch-straddle rule, the
  lift-range error `chunk seed epoch exceeds HLC range`, the downward-lift limit and
  the bound on the uniqueness contract are withdrawn.
- The only chunk-clock refusal is the true top: the logical carry needs physical
  time past `Int64.max`. It throws `counterExhausted`, leaves the generator
  unchanged and commits none of the call's stamps. It is permanent for the stored
  data and is never retried. The former `storeUnavailable` chunk-clock messages
  (`chunk clock physical time exhausted`) are withdrawn with the trap.
- `BundleStore.insert` stamps `created_at` with the write's instant and reads no
  clock for it. Every chunk write is stamped at the write's instant, and a
  document's own date never enters `chunks.hlc` (S-184 item 1).
- A permanent refusal of a queued write is not retried. The job is replied
  `.blocked` once at its first failure and recorded as refused content (in memory,
  with the structured error), read through `ingestRefusedContent()`. QueueKit is not
  changed. GeniusLocusKit's shared-content retirement drops `chunks`, so a GLK
  estate has no chunk table to migrate.
- The `chunk_clock_vectors.json` fixture moves to schema
  `chunk_clock_vectors_v2`, which adds the `expected_refusal` case.
- Copy-and-commit is per chunk-clock allocation, not the enclosing batch or
  import (I-26). Direct batch ingest and serial import retain earlier committed
  bundle and keyword-postings windows; sharded import allocates every item's
  stamps before any bundle or postings write, so a stamping refusal imports no
  bundles or postings, without requiring rollback of earlier successful in-memory
  allocations. Typed errors, no-trap behavior and successful serial/sharded stamp
  determinism are unchanged.

- Record filed date (S-202, B-9). `CorpusContentRecord` gains a required `filedAt` (Swift,
  after `text`) and `filed_at_millis` (Rust, after `text`). Every construction site supplies
  it: no default and no shim. The Swift init is
  `init(id:revision:digest:text:filedAt:denseCompositionText:sscFacts:)`.
- Vector filing (S-194, S-202, B-9). Every vector the content engine writes is filed at its
  record's `filedAt`: indexing, the drain, reindex, `backfillProviderCoverage` after a retrain,
  and the dense float recompose. A retrain no longer makes every old record look new, and
  recency reads rank the engine's record vectors by each record's own date.
- Enqueue stamp label (S-202). Swift `enqueueChange(_:cursor:writeInstant:)` and
  `enqueueChangeBatch` items carry `writeInstant: Date`; Rust `enqueue_change(job,
  write_instant_millis)` and `enqueue_change_batch(&[(ContentIndexJob, i64)])`. The labels and
  parameter names change from `capturedAt` / `captured_at_millis`. The instant feeds only the
  submission stamp, and the job payload is unchanged, so a job persisted by an earlier build
  decodes as before. The legacy `Corpus` ingest queue is unchanged.
- Standalone capture time (S-202). `CorpusDocumentStore` fills `filedAt` from
  `corpus_documents.created_at`, set by the first put. A changed-text re-put keeps it, and a
  remove deletes the row, so a later put of the same ID is a new document with its own date.
  No schema change.
- Rust drain clock (S-202). The drain's counts commit and young-basis settle take the batch
  instant (the greatest submission physical time of the claimed batch; 0 for an empty batch),
  as Swift does. The wall clock remains only for the queue claim. I-26 separates per-job
  checkpoints and derived-state clearing from batch training, claims, coverage, counts and
  settle. Rust now registers claims once at batch time and uses that instant for coverage
  flushed before a mid-batch remove as well as the final flush, matching Swift. Direct-index
  claim registration and record-dated vector filing are unchanged. Twin shipping-path tests
  pin the mixed-job coverage, remove-last claims and direct-index control. § 11 (Determinism)
  lists every wall-clock read the engine keeps.
- I-2 (S-200, docs only). I-2 states the rule the store keeps: chunks are append-only except
  the expunge scrub. The `chunks` declaration stays `appendOnly: false`.
- Counts row unit (S-202, B-9). The Rust `PersistedCounts` and `PersistedCountsReference` carry
  `updated_at_millis` (epoch milliseconds, the caller's `now_millis`, written to the millisecond
  timestamp column unchanged), replacing `updated_at_secs`. Rows an earlier build wrote in seconds are
  rebuildable derived state, not converted, and need no migration. Swift stores the full `Date`.
- Dense float recompose (S-202, B-9). `recomposeDenseVector(id:)` / `recompose_dense_vector(id)` take no
  instant: the rewritten row is filed at the record's `filedAt`, and no other write the call makes is
  dated.
- Standalone drain passages (trait `StandalonePassages`). The Swift drain indexes a token-window passage
  record through the per-record indexing path, writing its passage units, passage-keyed vectors (filed
  at the record's `filedAt`) and coverage at the batch instant, as the Rust drain does. Whole-content
  records keep the batched drain. No public signature change.
- Sync manifest comment (documentation only). `CorpusKitSync.manifest` describes the chunks table as
  insert-only except the expunge scrub (`scrubText` / `scrub_text`), which the `.appendOnly` conflict
  policy does not model. The policy is unchanged.
- Counts restore miss retrains (S-158; B-22, B-25, C-15, B-14). A missing counts row on an
  established basis (digest set, basis row present), a row holding the invalidation sentinel, and a
  stale counts codec frame are one restore miss. The attached engine's guard order, both ports,
  forced or not: budget set → `notCountsCapable`; basis row absent or slot untrained → `firstTrain`
  (Rust now records `FirstTrain` where it recorded `NoCountsRow` for an absent basis row); restore
  miss → `noCountsRow`, before the capability probe and the fold-safe guard; the rest unchanged. A
  non-forced train skips an established slot only when its restore does not miss; on a miss it
  retrains from the corpus. `basisRetrainOwed()` / `basis_retrain_owed()` also answers true when a
  trained slot has no counts row under its current key, before the growth gate, from a
  column-projected presence read that never loads the counts payload; the poll does not detect a
  sentinel or a stale frame. No durable marker: the miss is re-detected on every attempt until a
  training publication writes the counts row. The guard and the restore share one internal store
  predicate (Swift `restoreMisses`, Rust `pub(crate) restore_misses`); the presence read is internal
  `hasCountsRow` / `pub(crate) has_counts_row`. No public signature, no schema change, no migration.
  Three counts-path parity findings were recorded in B-22 and not fixed in 6.0.0: the Rust fold-safe guard fires
  with zero pending references, the Rust counts-path publication stamps the stored
  `trained_at_secs`, and it does not bump the basis generation; 7.0.3 fixes all three.
- Declared reads (S-197, S-205, S-220, CorpusKit's share; I-23, the wing PPMI lexicon, the reindex
  latch and the encode queue mechanism). The read-only engine registers its profile, VectorStore and
  claims declarations through `openExisting` / `open_existing` in both ports (Rust `open_readonly`
  replaces its ledger version compare; a mismatch is `StoreUnavailable`); a CorpusKit store's plain
  constructor registers nothing and relies on the composing open, while the Rust opening factories
  `BundleStore::open` and `InvertedIndexStore::open_for_storage` register their own declaration.
  `WingLexiconStore` opens its payload declaration on its own
  instance before its first payload read or write and reports a refusal as `unavailable` (GLK still
  creates the table). The import drain opens QueueKit's schema on its second `queue.sqlite`
  connection. The reindex latch's caller has LocusKit's `manifest` and QueueKit's queue schema open,
  CorpusKit never declares another kit's table, and the Rust latch propagates a failed pending count,
  as Swift does. No public signature, no schema change, no migration.
- Physical-removal rebuild teardown order (§ 10, Swift only, R-71). `rebuildAfterPhysicalRemoval(now:)`
  deletes every persisted basis before every counts row, as every other teardown in the kit does, so
  a failure between the two deletes never leaves a basis without its counts. Not a transaction. No
  public signature change.

### 5.0.0 -- 2026-10-26

MAJOR. S-167, estate HLC sequences (I-26). SPEC and INTERFACE move together.
Swift `Chunker.chunk(text:sourceID:configuration:now:hlcGenerator:)` adds required
`now: Date` with no default, so consumers must pass their instant (VERSIONING.md
§ 1.1 and § 3.3; the same breaking-change class as K-379 in 4.0.0).

- One internal Storage-instance chunk clock serves legacy Corpus writers; the
  content engine writes no chunks. Seeding projects only HLCs and runs
  `selectChunkSeed` once per Storage instance at first open: sanitise (drop
  undecodable and negative-physical rows, clamp logical to 16 bits), take the
  lexicographic maximum when any physical exceeds mask40, else the maximum low
  value when the span is under 2^39, else the value before the largest gap on the
  2^40 circle (equal largest gaps resolve to the largest index), so a cluster straddling an epoch
  boundary seeds from its chronologically latest row. First installation wins;
  unseeded stamping raises invalidConfiguration / InvalidConfiguration. The first
  nonempty stamp fixes the nearest-epoch lift. The uniqueness contract across
  sequential Storage-instance lifetimes is bounded: persisted instants spanning
  under 2^39 ms and a first stamp at most 2^39 ms after and strictly less than
  2^39 ms before the latest one; a first stamp far after lifts one epoch ahead and
  stays unique, one far before (historical
  imports passing document dates) can collide, and no packed-domain guarantee
  extends past 2^40 ms. An InMemory typed row at or below mask40 seeds as lossy.
  Chunk-only zero clamping follows the chunk vectors. The packed logical carry
  fires when the logical count is negative or exceeds 65535 (a caller-owned
  generator at Int32.max can wrap its logical count to Int32.min, which carries to
  `(physical + 1, 0)`). An empty estate's chunk clock starts from the default fresh generator, so its first
  stamp at the clamped instant 0 has logical count 1. On the estate path, a seed
  lift outside the physical domain and logical-carry physical exhaustion are both
  typed storeUnavailable / StoreUnavailable errors, distinguished by the messages
  `chunk seed epoch exceeds HLC range` and `chunk clock physical time exhausted`.
  Neither is transient: the lift failure repeats for the same seed and caller
  instant, and exhaustion leaves the clock unchanged (no partial commit, Rust lock
  not poisoned) but is permanent for that clock instance, since a stamp at a
  caller instant of Int64.max ratchets it there. Callers pass real instants;
  archival imports pass the import instant; no bound on the caller instant is
  imposed (a recorded limit). The public caller-owned-generator Chunker.chunk /
  chunk stay non-throwing and trap at exhaustion. A poisoned clock lock is a
  Rust-only StoreUnavailable cause. § 6 names these causes.
- The uniqueness bound (b) is inclusive above and strict below: a first stamp
  exactly 2^39 ms before a latest row in the next epoch lifts one epoch down. An
  upward lift carries physical times up to about 2^39 ms (about 17.4 years) ahead
  of the caller instant. Once a historical stamp far before the stored rows is
  persisted, assumption (a) fails for every later Storage-instance lifetime: later
  chunks can lift about one epoch ahead of present-day instants, and a logical
  carry can reach other historical rows. The pinned vector h1_downward_lift_pinned
  documents the first-lifetime collision; a real fix needs a data-derived epoch
  reference, an operator decision outside S-167.
- The non-class-instance Storage refusal (invalidConfiguration, case unchanged)
  now uses one shared wording for the VectorStore lookup and the estate clocks.
- A separate node-1 queue clock serves both Corpus and CorpusContentEngine on
  encode, and Corpus on import. Plain full-width sends have no explicit clamp at
  0 and no carry at 65535. Storage-instance lifetime survives drop/remount in both ports,
  closing the Rust per-mount divergence (O1). Queue reseeding across Storage-instance
  lifetimes remains unavailable in QueueKit, affecting claim order only; its
  remedy is outside this kit. The engine's work instant is derived from the job's
  submission stamp: for a non-negative captured instant it equals the captured
  instant while no earlier submission on the estate's queue clock carried a later
  instant; otherwise it is the later instant (a fresh clock starts at physical 0,
  so a negative captured instant yields physical 0; one opener's captures 1000
  then 999 both stamp physical 1000; interleaved openers can do the same). The
  queue clock sends the caller instant as given, with no explicit clamp.
- The two clock locks are leaf locks: they acquire nothing while held, may be
  taken under a caller queue-state lock, and are never held together. Splitting
  stays outside them; sharded single-writer stamping follows item order. Concurrent
  Storage instances (including decorators) are not coordinated; a later
  non-overlapping instance reseeds from persisted rows. Two processes live at once
  over one estate hold separate Storage instances, so separate chunk and queue
  clocks; their stamps are outside this sequence's uniqueness guarantee.
  Direct inserts, replica rows, packed paging and the separate node-0 reindex
  sequence have explicit limits. This contract applies SubstrateTypes I-28 and S-167 to these
  sequences per Storage instance (simultaneous instances are not coordinated, and
  processes hold separate clocks; see the recorded limits) and leaves ownership of the estate
  audit-log generator untouched.
- B-1 requires the public chunker caller to own its supplied generator and not
  mix it with estate Corpus writes. Rust chunk_with_default_hlc retains its
  signature for whole-sequence previews/tests only; the narrower contract is part
  of this MAJOR. B-7 removes the chunker clock-read exception.

### 4.1.1 -- 2026-10-26

Documentation only, no API or behaviour change (SPEC B-14; settled S-150 and S-155).

- B-14 states the isolation difference. Swift `inspectRetiredLegacyCounts` is a non-transactional diagnostic read; Rust inspection and deletion both run in one Serializable transaction. No inspection result authorizes a deletion.
- B-14 states the repeat-delete outcome exactly: a repeated delete reports no observation for the removed key, and every other row is still reported. The 4.1.0 text said the delete reported nothing.
- B-14 narrows "never fails the upgrade". A malformed frame inside a BLOB is preserved. A counts row whose key column is not TEXT, or whose counts column is not a BLOB, is a fatal `storeUnavailable` / `StoreUnavailable`.
- The frozen grammar is validated against the stable v1.0.40 source at `06574f2c377ef384cf814bb99286abd70dc860cd` (annotated tag object `fed073c29c57c9a690a6ef859200dd9f1e20464f`). The earlier receipt SHA `ce06574f2c377ef384cf814bb99286abd70dc860` was malformed and did not resolve; the statement that the stable source was unavailable is withdrawn. The proof commit remains supplementary generator provenance. The fixtures are synthetic, and no historical binary was run.

### 4.1.0 -- 2026-10-25

MINOR. Adds the owner upgrade operations for retired-key counts rows in both ports (settled S-150 and S-155): `CorpusProviderCountsStore.inspectRetiredLegacyCounts()` / `inspect_retired_legacy_counts()` and `deleteRetiredLegacyCounts()` / `delete_retired_legacy_counts()`, each returning a `CorpusCountsUpgradeReport`. The change is additive public surface. No existing signature, helper, restore path, sentinel contract or reindex latch changes.

- B-14 gains the retired-key counts entry: the ownership rule for the stock `random-indexing-v1@1.0.0` and `lsa-v1@1.0.0` rows, the preserved classes, the zero-reference deletion gate, and the mixed outcome for a retired row that a reference row still points at (S-155). Reference rows are never deleted.
- Two B-14 sentences are narrowed to match. The sentinel paragraph says that the retired-key entry writes no sentinel and forces no retrain. The base-retention sentence names the one exception: the owner entry deletes a retired base row it owns when no reference row points at it. The sentinel contract itself is unchanged.
- The reindex-latch paragraph, including its first-retrain-cycle sentence, is unchanged. Latch retirement is a later MAJOR change.
- No production caller invokes the operations in this version. The upgrade adoption is a later change, and this version does not claim that the migration has run.

### 4.0.5 -- 2026-10-25

PATCH. No API, schema or upgrade change. Vector rows record the caller's instant. The legacy 1.0 Corpus ingest, batch-ingest and reindex paths pass the caller's `now_millis` to SynapseKit unchanged, so a vector row's `filed_at` is the instant the caller supplied; they do not divide it by 1000. The Rust port fills SynapseKit's `filed_at_ms` field (epoch milliseconds, SynapseKit contracts 5.0.0), which is stored in the ISO8601 TEXT `filed_at` column with millisecond precision. Swift already passes the caller's `Date`, so both ports store the same instant. Training and counts timestamps stay in seconds. Rows stored before this version are not repaired by an upgrade step (settled S-101).

### 4.0.4 -- 2026-10-24

PATCH. No behaviour or surface change. The pair is brought to one version (Kong K-552, R-2): the SPEC's 4.0.1 (engine-clock qualifier, K-551) had left it beside INTERFACE 4.0.3. SPEC and INTERFACE are both 4.0.4. Versions 4.0.2 and 4.0.3 are INTERFACE-only entries (K-538 label; unread fixture deleted) and have no SPEC entry of their own.

### 4.0.1 -- 2026-10-24

PATCH. Two statements that the engine never reads the wall clock (the Lifecycle bullet and the Determinism bullet) now carry the exemption the code already has (Kong K-551): no wall-clock read reaches estate or index data; metric sample stamps and the drain lease heartbeat's elapsed-time check read the clock and write nothing to either. No behaviour or surface change; INTERFACE is untouched.

### 4.0.0 -- 2026-10-22

MAJOR. The removal verb takes the caller's clock in both ports (K-379, R-139). The kit's SPEC and INTERFACE share one version (VERSIONING.md § 5 rule 6).

- B-7 (determinism) states that the removal verb's tombstone `updated_at` is the caller-supplied instant. Swift `removeContent(id:now:)` takes `now` with no default; Rust `remove_content(id, now_millis)` takes `now_millis` in place of its `SystemTime::now()` read. The removal path reads no engine clock in either port.
- Breaking, as INTERFACE 4.0.0 records: removing a default from a public verb, or adding a required parameter, breaks every call that leaves the argument out (VERSIONING.md § 1.1, § 3.3; R-152 item 3).

### 3.21.3 -- 2026-10-22

PATCH. No body change in this document. The kit's SPEC and INTERFACE share one version (VERSIONING.md § 5 rule 6); INTERFACE 3.21.3 restates its § 9 content-engine row so that the Swift-only `rebuildAfterPhysicalRemoval(now:)` reads as an accepted difference under ruling R-71 (§ 10), not a gap (K-378). Documentation only.

- Description requote. The front-matter `description`'s 3.19.2 clause "ruling R-71 (shared families)" was earlier requoted to single quotes to repair invalid YAML; that requote is recorded here. Cosmetic, no behaviour change.

### 3.21.2 -- 2026-10-22

PATCH. Documentation and tests only; no production code or API change. Both ports.

- Test determinism (B-31). The drain-progress tests `progressingBatchSettles` (Swift) and `progressing_batch_settles` (Rust) no longer depend on wall-clock timing. Each runs on an injected zero no-progress window, a scripted outstanding count and hand-driven drain passes, with no sleeps, so its outcome no longer varies with host load. The Swift late-busy test takes its progress mark inside its loop, as the Rust twin does. Test-only; any seam the tests use is test-only.
- Physical-removal rebuild (§ 10, K-321). The Swift-only `rebuildAfterPhysicalRemoval(now:)` is an accepted difference under ruling R-71, not a defect against I-7. Rust has no physical-removal entry point, and its expunge (`remove_content`) clears every slot, so Rust needs no rebuild path while it has none. The note's closing sentence is restated under R-71. Documentation only.
- Platform embedding providers (§ 9.2, K-322). Apple NaturalLanguage (`nlEmbedding`, `nlContextualEmbedding`, the `AppleNLProvider` type) is Swift-only, and candle MiniLM (`CandleNL`) is Rust-only, under ruling R-241. Their float values differ by design, and neither is a parity defect. `deterministic`, `randomIndexing` and `lsa` stay paired and agree bit for bit. Documentation only.

### 3.21.1 -- 2026-10-22

PATCH. Corrects the legacy `Corpus` initialiser (`init(storage:models:)` in Swift, `Corpus::open_many` in Rust): given an empty model list it throws `invalidConfiguration` / `InvalidConfiguration` with the message "Corpus requires at least one embedding model", as the content engine's openers already do. It threw `storeUnavailable` before (K-283, corpus-init-error-category). § 6 now names the empty-model-list case for `Corpus` and `CorpusContentEngine`. No signature change. The bump is PATCH: the code moves to what § 6 already required, and the § 6 row is a clarification (VERSIONING § 3.3). Both ports.

### 3.21.0 -- 2026-10-22

MINOR. Adds the kit-wide rule for unclassified lower-kit errors in § 6 (R-220): Swift rethrows them unchanged, `CancellationError` included; Rust returns them as `StoreUnavailable` carrying the operation's context and the error's `Debug` text. The error table governs every category it names, so `drainTimeout` and the other classified errors never take this path. The B-31 drain note cites the rule. Documentation only; no CorpusKit API or code change. Both ports.

### 3.20.0 -- 2026-10-21

MINOR. Adds the `drainTimeout` / `DrainTimeout` error (§ 6) and the drain barrier contract B-31 (§ 9.3). The engine's encode drain wait now restarts on per-job and per-phase progress as well as on a new low in the queue's outstanding count, so a long batch whose jobs and phases keep completing no longer times out; one job or phase that alone outlasts the window can still time out if a complete wait attempt observes neither a new queue-depth low nor counter movement. Only counter ticks after the most recent busy-failed pass can re-arm an expired attempt, and only if the counter also moved since that attempt began. A busy failure records the current counter, invalidating earlier preparation and phase ticks even when the busy write is the late postings flush or checkpoint/counts commit; non-busy failures are unchanged. The legacy `Corpus` waiter still re-arms on the outstanding count alone (B-31). A window with no progress throws `drainTimeout` carrying the stream's pending and in-flight counts. Before this, both Rust waiters (the engine and the legacy `Corpus` latch) reported any queue error, a timeout included, as `StoreUnavailable`, and both Swift waiters threw the raw queue error; every other queue error keeps that reporting. Both ports.

### 3.19.4 -- 2026-10-20

PATCH. Documentation only; no CorpusKit API or code change. The child-death clear is described as the clear after the `mootai` child dies (every fact-extraction and classifier model runs in that child, R-158), not after a classifier worker child.

### 3.19.3 -- 2026-10-20

PATCH. Documentation only; no CorpusKit API or code change. The compiled-cache text no longer describes an inline host: `CoreAILoadSentinel` guards only the in-process LLMLingua w8a16 load, and `mootx01` and `mootx01-daemon` run the encoders and that load (the product's single `mootai` child runs the hosted models).

### 3.19.2 -- 2026-10-19

PATCH. Documentation only; no CorpusKit API or code change. The citations of the R-71 shared-families ruling (SPEC I-25 and its 3.18.0 changelog entry, INTERFACE 3.18.0 entry) read "ruling R-71 (shared families)"; they no longer say the ruling is unfiled or name the team or a path (R-136).

### 3.19.1 -- 2026-10-18

PATCH. No CorpusKit API or code change (comments only, both ports). PersistenceKit 7.5.0 (PersistenceKit SPEC I-7) creates declared indices after the migration ladder and the version stamp, so the partial index `idx_corpus_index_state_shared_rows_retained` is now built after the v1 to v2 step adds `operational_bitmap`, and a v1 estate opens on PostgreSQL as well as SQLite. This supersedes the PostgreSQL v1 open failure recorded in 3.19.0. PostgreSQL ordering is tested in PersistenceKit (both ports); CorpusKit's own v1 open tests run on SQLite. Index definition, predicate and returned rows unchanged.

### 3.19.0 -- 2026-10-17

Release sweep through a partial index (I-25, both ports). `sharedRowsRetainedContentIDs()` / `shared_rows_retained_content_ids` queries one predicate, `operational_bitmap & 65537 = 65537` (removed bit 0 and bit 16). The Swift port switched to it from two ANDed terms: a partial index is planned only against WHERE terms that match its own, so the two-term form could not use one. The Rust port already queried the single 65537 mask; it now builds that predicate in the one place the index declaration also reads, so the two cannot drift apart. The index `idx_corpus_index_state_shared_rows_retained` on `corpus_index_state(content_id)` is declared with that same predicate, so the sweep's cost follows the number of tombstones it returns. Declared indices are created idempotently on every open, so there is no schema version change and no migration step. They are created before the migration ladder runs, so on a v1 estate the index is created before `operational_bitmap` exists. On SQLite that succeeds: the unresolved double-quoted name falls back to a string literal, the v1 to v2 step then adds the column, and rows marked afterwards are indexed (a v1 to v4 open test in each port). On PostgreSQL, which has no such fallback, the CREATE INDEX fails with "column does not exist" and the v1 open fails before the ladder runs; neither PersistenceKit nor CorpusKit handles that case. The rows the sweep returns are unchanged. The index is listed in `CORPUSKIT_INTERFACE.md` 3.19.0.

### 3.18.0 -- 2026-10-17

Recall tombstone filter (I-25, both ports), citing ruling R-71 (shared families). A `CorpusContentID` whose index-state row carries the removed bit is no longer returned by `CorpusContentEngine` `recall`, the keyword reads `bm25TopK` and `bm25TopKBySource` (with and without `within`), the float-lane nearest and farthest reads (with and without a scope), or `queryStoredSignal`, in any representation family. Removal keeps a family's vector rows while another consumer claims it and sets the new bit 16, `shared_rows_retained`; the reconcile release sweep deletes those rows once the claim is released; `destroyRecallIndex` keeps retained tombstones. `scoreSubSpans` and `floatSimilarityPerSignal` stay unfiltered because they rank only caller-named IDs. The new store methods and `clearAllExceptRetainedTombstones` are in `CORPUSKIT_INTERFACE.md` 3.18.0; `clearAll` is unchanged. GeniusLocusKit's direct reads of the shared vector store are an open item. No schema change: bit 16 is an unassigned bit of the existing `operational_bitmap` column.

### 3.17.0 -- 2026-10-17

§ 10 physical-removal rebuild (Swift only): the rebuild now deletes the vector rows of each removed ID under every slot, trainable included, in every claimed lane, by exact key and claim-aware. That is the key set the remove verb deletes. Before this change, trainable slots' removed rows were left to the shadow swap, so they stayed in the serving generation until publish and in the superseded generation until the reclaim duty ran. The delete clears every generation at a key and touches no `vector_generations` state, so the shadow swap, publish and reclaim are otherwise unchanged. The claim-aware key helper lost its `includeSlot` filter and is private. No public signature changes. The Rust port has no physical-removal rebuild. Its `remove_content` already deletes every slot's rows in every generation (`clear_derived_state` to `delete_derived_rows`, `rust/src/content_engine.rs:967`, `:2549`, `:2492`; SynapseKit `delete_vectors`, `packages/kits/SynapseKit/rust/src/vector_store.rs:3171`, has no generation predicate), so the Swift rebuild now deletes the same rows the Rust remove path does.

### 3.16.0 -- 2026-10-17

§ 10 physical-removal rebuild (Swift only): the rebuild deletes the vector rows of each removed ID under every non-trainable slot, in every claimed lane, by exact key and claim-aware, before it clears state. It also clears that ID's coverage rows, deletes its passage rows, and soft-deletes its index-state row. Before this change the rebuild deleted no vector row by content ID, so stateless slots' rows for physically removed content kept serving through recall. Trainable slots are unchanged (shadow swap and reclaim). The claim-aware vector-key loop is one helper shared with the remove and destroy paths, whose behaviour is unchanged. No public signature changes.

### 3.15.1 -- 2026-10-17

§ 1 Depends on: the Rust providers crate `corpus-kit-providers` no longer declares `lattice-lib` or `eidetic-lib` (no module of the crate imported either). Manifest-only, no behaviour or signature change.

### 3.15.0 -- 2026-10-17

§ 1 Depends on: the Rust core crate `corpus-kit` no longer declares `substrate-ml` (nothing in it used the crate; the providers crate keeps it), and the Swift `CorpusKitProviders` target and test target no longer declare LatticeLib (no Swift file imported it); `lattice-lib` stays a Rust providers dependency. Manifest-only, no behaviour or signature change.

### 3.14.0 -- 2026-10-16

Added I-24: one VectorStore per storage instance, in both ports. `Corpus` (both initialisers) and `CorpusContentEngine` resolve their VectorStore through SynapseKit's shared-per-storage lookup (Swift `VectorStore.shared(for:sidecarURL:)`, Rust `VectorStore::shared_for`), keyed on the storage instance, so openers over one storage instance share one store. A sidecar conflict is refused at open as `invalidConfiguration` (Rust `InvalidConfiguration`); a non-class Swift storage is refused the same way. The § 6 `invalidConfiguration` row is extended. Each opener passes the default sidecar (Swift `VectorStore.defaultSidecarURL(for:)`, Rust `VectorStore::default_sidecar_path`), except the Swift frozen engine, which passes nil. A vector delete or replace through any holder (span-vector deletes excepted) first publishes an open dirty bracket. No public signature changes.

### 3.13.0 -- 2026-10-16

§ The Neural Engine rule, Rust: the log reader on a platform with no unified log. `syslog(3)` and the `/usr/bin/log` read are unix-only (a Windows link has no `syslog` symbol); elsewhere the canary goes to stderr and the read is an error, so `refusal_since` reports a refusal, never a clean compile. Rust only; the Swift reader is Apple-only already.

### 3.12.0 -- 2026-10-16

Added B-30 (R-62, SYNAPSEKIT_SPEC B-16d). Each owning re-embed job (the engine reindex, the scoped LSA build, the estate LSA reclaim and the room topic build) lists building shadows when it starts. When it goes on to publish, it resumes the building shadow of a model it owns: same generation, every row re-derived. On any exit that does not publish, it abandons every building shadow it owns. Both ports. The room topic and wing LSA summaries point to B-30.

### 3.11.1 -- 2026-10-15

I-23: the import's postings shard is keyed with the estate configuration's whole-file key, the key the shard merge attaches it under (PERSISTENCEKIT_SPEC B-29), in the Rust port as in Swift.

### 3.11.0 -- 2026-10-15

Added I-23: keyword postings are estate tables written only through the estate storage, in both ports, with one storage transaction per 2,000-record slice carrying postings, vectors, coverage and checkpoints in that order. The Rust inverted-index store no longer opens a private connection on the estate database.

### 3.10.0 -- 2026-10-14

The product's Core AI work now runs under three process names: `mootai` (the child that runs the fact-extraction and classifier models), and `mootx01` and `mootx01-daemon` (the encoders, and the in-process LLMLingua w8a16 load). The compiled-cache rule removes an asset's entries under each of them.

### 3.9.0 -- 2026-10-14

The SPEC and the INTERFACE now carry one version, the kit's version, and this
document moves to the INTERFACE's 3.9.0. No content changed.

### 2.49.0 -- 2026-10-14

The specification now matches the code of both ports. Behaviour IDs used twice
are renumbered, the later one in document order taking a free ID: the
independent stored RI read is B-16d (was the second B-16b), distributional
pooling is B-28 (was the second B-23), the basis format-version gate is B-29
(was the second B-24), and dense-pooling conformance is C-16 (was the second
C-15); every in-body reference follows, and entries below keep the IDs they
were written with. The inverted-index ordinal paragraph moves from B-16c into
B-16b, the contract it describes. § 1 names the concrete providers both ports
ship (Random Indexing, LSA, MiniLM; Apple NaturalLanguage in Swift behind
`AppleEncoders`; `CandleNLProvider` in Rust behind `candle`), records that MPNet
and EmbeddingGemma are specified and not implemented, states the Random
Indexing-only default ensemble, and lists the three Swift products
(`CorpusKitWholeRecordDense` is a product, not a trait) with the Swift traits
and Rust features; the § 3 diagram and dependency list follow the manifests.
I-21: both lanes are claimed in every build (`claimedLanes` / `CLAIMED_LANES`
is `[0, 1]` in both ports; no `WholeRecordDense` / `whole-record-dense` switch
exists), and an attached non-default slot claims lane 1 only. § 6 names
`attachedModeViolation` (was `modeViolation`) and adds the
`invalidConfiguration`, `staleRevision`, `notTrainable` and `retrainingSkipped`
cases the enum carries. § 9.2 lists the `EmbeddingModel` /
`EmbeddingModelConfig` cases the code ships and marks the named
host-inference cases as specified and not implemented; C-8b states its status.
B-8 and B-10 name `CorpusContentHit`. C-15 names the Rust seam
`training_path_decisions()`. The reindex latch names the free function
`reindexRequired(queue:storage:now:)` and its constants instead of a line
number. § 12.2 points the pair seam at § 12.5; § 12.4 names the Rust default
runtime (`OnnxSpanInference`) and the candle loader's configurable pooling; § 9.2 states that only the providers crate's optional features link an ML runtime.
I-21 keeps the rule that the default build's reconcile never re-creates the
lane-1 claim the GeniusLocusKit 1.6→1.7 capsule released, and records inline
that the code of both ports re-creates it (the reconcile's desired set comes
from `claimedLanes` / `CLAIMED_LANES` = `[0, 1]`): an open defect, not a
contract change. § 6 marks `contentUnavailable` and `migrationIncomplete`
**Not present in code** (both ports). § 3 states MootProductIdentity per port:
the Swift core target and the Rust providers crate depend on it, the Rust core
crate does not. § 10's physical-removal rebuild also deletes every persisted
basis.
§ 10 documents the Swift-only `rebuildAfterPhysicalRemoval(now:)` and its
missing Rust twin. § 12.5: `RerankDirective` carries `requirement`
(`best_effort` | `strict_transcript`) and the strict-transcript constructor,
as CROSSENCODER_SPEC § 5.8 states.

### 2.48.1 -- 2026-10-13

Changelog wording: process references removed. No contract change.

### 2.48.0 -- 2026-10-13
The process loading rules move to ModelRuntimeKit
(Swift `ModelProcessPolicy`, Rust `model_runtime_kit::process_policy`), which CorpusKitProviders now depends on, and
the encoders' ladders read them there. Under wait an engine refusal (at load, on a later shape, or on a re-attempt) is
noted process-wide and every later GPU rung is refused the same way (`gpuLoadBarredReason`), in both ports. New `CorpusKitHosting` / `hosting`: the span encoder's and the pair
scorer's loaders for ModelRuntimeKit's `ModelHost` (an engine refusal becomes the host's refusal, so it is waiting).

### 2.47.0 -- 2026-10-13
Process-wide loading rules a model-hosting process sets before its first load, defaults
unchanged for mootx01: the engine refusal rule (Swift `ModelProcessPolicy.engineRefusalRule`, Rust
`process_policy::engine_refusal_rule`; `wait` ends an engine-refused load with `engineRefused` and loads nothing on
the GPU in the process), and Rust's ONNX Runtime intra-op thread count (`process_policy::onnx_intra_op_threads`,
default 1; `OnnxGraphSet` sessions and, through the product factory, LLMLingua's).

### 2.46.0 -- 2026-10-13
§ The Neural Engine rule, under Bob's compute ladder: a refused
engine compile of the fact chain is a recorded step down to the GPU, then the CPU, no longer
`RuntimeFailure.engineRefused`; the Rust provider lists are the engine, GPU, CPU ladder (a test pins the
order), and LLMLingua's fp16 ONNX load uses `engine_refusal` as its engine check.

### 2.45.1 -- 2026-10-12

Combines the entries of two development lines (one to 2.40.0, the other to 2.45.0). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, newest date first. Reconciled: the wing lexicon fold keeps the first line's text; the Core AI load policy keeps the requested-unit ladder and its reason (the requested unit's refusal) and gains the second line's CPU-to-GPU re-attempt and MOOTX01_ENCODER_UNIT=gpu override.

### 2.45.0 -- 2026-10-09

B-16c (scoped dense reads), both ports. The per-signal nearest and farthest reads gain a scoped form that ranks only the content ids it is given and cuts at `limit` after that, reading the scope's stored rows in one batched call per signal (the dense back-fill's read, now shared with it through one read-and-score step). Before this the only way to restrict the dense lane to a wing was to filter the estate-wide top `limit` afterwards, and a generic question's estate-wide head lies in other wings. The unscoped reads are unchanged.

### 2.44.0 -- 2026-10-09

B-27 (keyword documents), both ports. The Swift encode drain and bulk reindex (`embedQueueRecords`) and the Rust bulk reindex (`index_whole_content_batch`) tokenised `record.text` alone, so their keyword documents lacked the `ssc_facts` supplement the per-record path and the Rust drain wrote (CORPUSKIT_INTERFACE § ssc_facts); every writer now tokenises `lexicalIndexText` / `lexical_index_text`. Adds the keyword-only reindex (`reindexKeywords` / `reindex_keywords`), the repair for estates indexed without the supplement (GENIUSLOCUSKIT_SPEC § Keyword-only reindex).

### 2.43.0 -- 2026-10-09

B-26 amended (bulk re-embed), both ports. A chunk (`defaultReembedChunkSize` / `DEFAULT_REEMBED_CHUNK_SIZE`, 20,000 records) is still the unit embedded across all cores, but its durable writes commit `writeTransactionRecords` / `WRITE_TRANSACTION_RECORDS` = 2,000 records at a time: each slice is one transaction carrying its BM25 postings, vector rows, coverage rows and index-state checkpoints (Rust: the slice's BM25 postings commit on the sidecar connection just before it). One transaction of a whole chunk put hundreds of MB in the WAL that no checkpoint can fold before it commits; at about 10 KB of WAL per record (measured on a re-embed at 100,000 drawers) a slice is about 20 MB, well under the bulk-write bound the pass runs in. The pass's bulk-write bracket now bounds the log instead of suspending checkpoints (PERSISTENCEKIT_SPEC 1.29.0, B-23 amended), and the Rust BM25 sidecar sets the same bound (`BULK_WRITE_WAL_PAGES`) on its own connection for the pass instead of 0. A record's checkpoint and coverage still commit only together with its vectors, so a crash leaves at most the open slice's records on their old checkpoint, and the next pass redoes them. A batch of at most 2,000 records (every encode-drain batch) commits once, as before. Same vectors, rows and digests.

### 2.42.0 -- 2026-10-09

`CorpusContentEngine.ingestQueueDepth()` is public in Swift (Rust `ingest_queue_depth` already was): a host's `onEncoded` rider reads it to tell the last batch of a burst, with nothing pending behind it, from the batches before it (GENIUSLOCUSKIT_SPEC 4.62.0, coalesced room rollup). Read-only; it claims nothing.

### 2.41.0 -- 2026-10-09

Content digests are written from a hex table in both ports, with a `[UInt8]` overload in Swift (INTERFACE 2.39.0). No digest value changes: every stored digest, revision and lane key reads the same, pinned against the per-byte formatter. A full container-centroid rebuild takes millions of digests, and the per-byte formatter was about a fifth of its time.

### 2.40.0 -- 2026-10-08

Incremental centroid without membership, both ports. `IncrementalCentroid` no longer holds its members: it keeps the running `sum`, span `count`, a member count (`sourceCount` / `source_count()`) and `members`, an order-independent `SourceSetDigest` of `"<sourceID>:<revision>"`. `add` returns the member's `Contribution` (`revision`, `count`, `valueRevision`) for the caller to persist in its own keyed row, and `remove` takes it back; the sum is subtracted only when the caller's live input matches what was added, otherwise `needsRebuild` is set. `revision` is `members.revision(label: spaceID)`. `SourceSetDigest`: each member's SHA-256 is read as four big-endian 64-bit words and added word-wise mod 2^64, removal subtracts, so the digest depends only on which members are present and each change costs O(1); `revision(label:)` is the SHA-256 hex of `"<label>|<count>|<sum hex>"`. Shared vector: `Tests/SharedVectors/source_set_digest_vectors.json`, generated by an independent implementation and read by both ports. The privacy floor (three distinct sources) and span weighting are unchanged.

### 2.39.0 -- 2026-10-08

B-26 (bulk re-embed). A basis retrain followed by a re-embed of the whole estate is a bulk pass, not a per-batch loop. The ids walk in chunks of 20,000 records (`CorpusContentEngine.defaultReembedChunkSize` / `DEFAULT_REEMBED_CHUNK_SIZE`, bounding a chunk's prepared rows to roughly 160 MB). Each chunk is embedded across all cores and then written as ONE transaction (BM25 postings, vector rows, coverage rows, index-state checkpoints), so a pass over N records commits ceil(N / chunk) times. The pass runs inside `Storage.withBulkWrites` (PERSISTENCEKIT_SPEC B-23): automatic WAL checkpoints are suspended and one checkpoint ends the pass (the Rust BM25 sidecar connection suspends its own threshold for the same window). Same vectors, same rows, same coverage digests as the per-batch path; a record's checkpoint and coverage commit only together with its vectors, so a crash leaves unfinished records on their old checkpoint and coverage and the next pass redoes them (the Rust BM25 postings commit on the sidecar connection just before the chunk's transaction; indexing them is idempotent). The estate reports rebuilding for the whole pass and makes no serving promise. The BM25 index-time purge of the RAM mirror (Swift `InvertedIndexStore.index`) now touches only the item's own previous terms instead of scanning the whole vocabulary per document. `re-embedding` progress is reported once per chunk (B-24 amended).

### 2.38.0 -- 2026-10-07

Crash recovery of the encode and import drains is per entry into the holding state, not once per process. Each drain loop reclaims the stream's stale `cur` jobs (`reclaimInFlight(stream:)` / `reclaim_in_flight_for_stream`) every time `DrainLease.tryAcquire` succeeds while the loop was not holding the lease: its first pass, a standby that takes over from a peer, or a hold that lapsed past the lease TTL. A granted `tryAcquire` proves no other drainer holds a fresh lease, so the stream's `cur` rows belong to holders that are gone, and at the start of a pass none of the loop's own claims are in flight. A peer that held the lease while this loop stood by, claimed jobs, and was killed is therefore reclaimed at takeover. Swift `DrainLoopState.enteredHolding`; Rust `entered_holding`. The content engine also gains `liveEncodeContentIDs()` / `live_encode_content_ids()` (CORPUSKIT_INTERFACE 2.36.0).

### 2.37.0 -- 2026-10-07

Content drain: a busy or locked store no longer spends a job's attempts or replies `.blocked`. The job returns to the pending frontier (QueueKit `releaseJobs`) and the worker backs off 50 ms doubling to 2 s. A record replied `.blocked` after the attempt limit is counted by `CorpusContentEngine.ingestBlockedOwed()` and reported by GLK as the `corpus_encode_blocked` lane. The attempt limit in the idempotence contract reads 3 (it read 8; both ports have used 3).

### 2.36.0 -- 2026-10-07

§ 12.2 load policy: the Core AI seams gain the CPU as the last rung after the GPU (`ComputePlacement.Unit.cpu`, `ComputePlacement.cpuFallback(reason:)`; the reason names the engine and GPU refusals), and `reattemptEngine()` lifts a model on the CPU to the engine, else the GPU. `MOOTX01_ENCODER_UNIT=gpu` starts at the GPU rung. Swift.

### 2.35.0 -- 2026-10-06

B-25: the owed check no longer loads the whole persisted basis or every index-state row. Added `BasisStore.trainedChunkCount(modelID:modelVersion:)` / `trained_chunk_count(model_id, model_version)` (first part row, metadata columns only) and the indexed-row aggregates `CorpusIndexStateStore.activeIndexedCount()` (Swift) / `count_excluding(content_id)` (Rust). The answer is unchanged; no schema change, no migration.

### 2.34.0 -- 2026-10-06

Wing lexicon: `foldMutations` / `fold_mutations` folds a run of one wing's source mutations in one call (one read and one write of the counts checkpoint per call, the delta checked before it is applied instead of copying the counts to roll back); it replaces the one-mutation `foldMutation` / `fold_mutation`, and the uncalled `foldBatch` / `fold_batch` is removed. Wing LSA: Swift enforces the 2,000,000-cell matrix budget the Rust port already enforced, with the same `full_vocabulary_matrix_budget` reason, so both ports build or refuse the same wing.

### 2.40.0 -- 2026-10-05

Every ingest window (the chunk window and the
vector window, both ports) writes through its block's own handle
(PERSISTENCEKIT_SPEC B-2a), so a window is one transaction on every backend.
Rust windows fold the source map and maintained counts after the commit, so a
window that rolls back folds nothing (Swift already did).

### 2.39.1 -- 2026-10-05

§ Wing PPMI lexicon: a
document's state is its low six bits in both ports; Rust admission masks
`raw_state & 0x3f` as Swift does, so high state bits no longer refuse a Rust
document.

### 2.39.0 -- 2026-10-05

Both ports. § Wing PPMI lexicon: the
batch fold contract of `foldMutations` / `fold_mutations` (one counts decode, one
save per call, single-change rules applied in order) and the canonical checkpoint
encoding, pinned by the `wing_lexicon_fold_v1.json` shared vector.

### 2.38.0 -- 2026-10-05

§ The Neural Engine rule, review rounds: the log reader proves it is live with a canary in both ports
(Swift under the product subsystem, Rust through `syslog(3)`); `OS_ACTIVITY_MODE` `disable` or `off` is
refused at once; the Rust log read is bounded at 10 s, an unreadable cache entry is skipped and `model.txt`
compared as bytes; the Swift encoder guards only its engine attempt; the Rust set re-attempts the engine
at most once a minute and falls back on a later shape's refused plan.

### 2.37.0 -- 2026-10-05

§ The Neural Engine rule, both ports.

### 2.36.0 -- 2026-10-04

§ 12.5: `CrossEncoderEffort`, the recall effort level table (low 50 / 30 / 3, the MiniLM profile's own; medium 100 / 60 / 3; high 150 / 100 / 3; ultra 512 / 300 / 3), both ports.

### 2.35.0 -- 2026-10-03

Compute-unit preferences, an operator opt-out from the Neural Engine,
both ports. § 12.2: the Core AI seams load on the
requested unit (`neural-engine` by default; `cpu` joins the units), fall
back in the order neural-engine, gpu, cpu with the requested unit's refusal
as the reason, and `reattemptEngine()` re-attempts only for a model that
requested the engine. § 12.4: the factories take the unit (Swift
`computeUnit`, default `.neuralEngine`; Rust `unit: PlacementUnit` on the
batch and accounting variants). § 12.5a: the Rust ONNX provider lists start
at the requested unit (macOS Core ML `CPUAndNeuralEngine`, then
`CPUAndGPU`, then the CPU), with the fallback reasons stated; a candle seam
asked for the engine or the GPU reports its CPU fallback.

### 2.34.0 -- 2026-10-02

Combines the entries of two development lines (one to 2.28.0, the other to 2.33.0). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, the first-named line's first.

### 2.28.0 -- 2026-10-01

Combines the entries of two development lines (one to 2.26.0, the other to 2.27.0). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, the first-named line's first.

### 2.26.0 -- 2026-10-01

Combines the entries of two development lines (one to 2.25.0, the other to 2.24.2). The two lines numbered some versions independently, so a version number can appear twice below.

### 2.25.0 (2026-09-30)

§ 12.4 and § 12.5: literal special-token text is ordinary text in both ports. The Rust span encoder and cross encoder load `tokenizer.json` with `encode_special_tokens` on, so `[SEP]`, `[CLS]`, `[MASK]`, `[PAD]` and `[UNK]` in user text tokenize as `[`, the word, `]`, as Swift reads them, instead of becoming special ids. The exception § 12.4 stated in 2.24.2 is gone; `wordpiece_reference_v1.json` gains six cases that pin it.

### 2.24.2 (2026-09-29)

§ 12.4 states the WordPiece tokenization rule both ports follow (the `tokenizers` BERT pipeline, Unicode 9.0 categories) and names the shared `wordpiece_reference_v1.json` vector that pins it. The Swift tokenizer now treats tab, newline and CR as whitespace, drops Co (private use) scalars, strips accents before lowercasing, isolates CJK over the crate's ranges (the crate's fifth range starts at 0x2B920, not at Extension E's 0x2B820) and reads general categories as of Unicode 9.0. Literal special-token text is the one stated exception.


### 2.33.0 -- 2026-10-02

§ 12.5a (Rust): ONNX Runtime is the Rust build's encoder runtime
(`OnnxSpanInference`, `OnnxPairInference`, feature `onnx`), the
`ShapeLadder` ported from Swift, the `onnx-runtime-lib` initialization
owner, Core ML on the Neural Engine on Apple hardware; selection by
`EncoderRuntime` (`MOOTX01_ENCODER_RUNTIME`, `onnx` default, `candle`
explicit) with no fallback; `ComputePlacement` and `compute_placement()`
in the Rust contracts, the twin of the Swift read.

### 2.32.0 -- 2026-10-02

§ 12.2: the Core AI seams read their shape set from the loaded asset's
entrypoint names (`ShapeLadder`) instead of a fifteen-rung table in the
kit; the product's assets carry six shapes (1×32, 1×64, 16×128, 64×128,
16×256, 1×512); a batch is planned so each chunk runs on the smallest
shape that holds it (shortest length, then fewest rows) and inputs above
256 positions run one at a time on 1×512. The pair seam reports the
ladder's longest shape as `fixedLength`. Swift only (the Rust port's
encoders move to ONNX). Export bar restated at 0.9997.

### 2.31.0 -- 2026-10-02

§ 5 B-16b: item ordinals, both ports. The index numbers every
item 0..n−1 in ascending item-id string order at build. Postings, block
boundaries, cursors, pivots, seek and skip targets and the heap tie-break
compare those integers instead of UUID strings. The ordinal → item-id table
maps the scoped read's admission predicate and the returned hits back to
strings. Public signatures, results, scores and tie order are unchanged.

### 2.30.0 -- 2026-10-02

§ 5 B-16b: WAND and BMW sort the query's cursors once and then keep the
(current item id, term id) order incrementally, both ports. A cursor that moved is re-inserted by binary search before any
equal key (the stable-sort order), an exhausted one is dropped, and a step
no longer re-sorts every cursor. Results, scores and tie order are
unchanged; the Zipf agreement tests and the cross-port fingerprint hold.

### 2.29.0 -- 2026-10-02

§ 5 B-16b: the inverted index cursor is logarithmic per step, both ports.
Block lookup is a binary search over the block last ids from a
forward-moving block index on the cursor (`position / 128`), `seek` gallops
and binary-searches, and the BMW skip target uses the same block search. A
long query on a large estate no longer pays a walk over every block and
posting per step. Results are identical to the linear walk.

### 2.28.0 -- 2026-10-01

§ 12.2, § 12.4, § 12.5: the Neural Engine form of both Core AI seams. The
asset is fp16 with Int16 ids and segments, a Float16 mask, a finite `-1e4`
pad mask and one static entrypoint per `InferenceShape` rung (`r<rows>_l<length>`,
fifteen); the seams feed the entrypoint of each chunk's padded shape, read
the fp16 output as `Float`, and sort their inputs by token count before
chunking with every result returned at its input's index. The load
prefers the engine, retries a transient refusal three times over about
two seconds, then falls back to the GPU and reports it:
`ComputePlacement`, `computePlacement()` and `reattemptEngine()` on
`SpanInference`, `SpanEncoder`, `PairInference` and `PairScorer` (defaults
`nil` and a no-op). The seam rule's byte-identical clause now covers seam
changes only; a precision change of the asset is gated by the export's bar
and the recall@10 comparison. Swift only.

### 2.27.0 -- 2026-10-01

Both ports. `embedQueryPerSignal(_:)` / `embed_query_per_signal` embeds a query once per held signal (model id → the slot's `embedFloat` vector; a slot whose embedding fails or is empty is absent). `floatSimilarityPerSignal(queryVectors:contentIDs:metric:)` / `float_similarity_per_signal_embedded` scores named content ids against those embeddings and reads each signal's stored whole-record rows (vector index 1, serving generation) in ONE `VectorStore.vectors(forItemIDs:modelID:vectorIndex:)` call (SYNAPSEKIT_SPEC B-4a) instead of one point read per id; the similarity convention is unchanged (`1 − round(distance × 10 000) / 10 000`), a slot the map does not name scores nothing, and a store error empties that signal's map. The string form `floatSimilarityPerSignal(query:contentIDs:metric:)` stays and is `embedQueryPerSignal` then the embedded form. `floatNearestPerSignalWithDiscrimination(query:queryVectors:limit:metric:)` / `float_nearest_per_signal_with_discrimination_embedded` probes a slot the map names with that vector instead of embedding the query again; every other slot embeds the query itself, so the outcomes (dark ones included) equal the text form's. One recall therefore embeds its question once per signal for the nearest lane and the back-fill together (GENIUSLOCUSKIT_SPEC 4.38.0).

### 2.26.0 -- 2026-09-29

BasisStore migration v3 → v4 (both ports): the table rebuild copied every source row as part 0. A fielded estate whose ledger still read v3 already held MULTI-PART bases under the 3-column key (the v2 → v3 step adds the column, and a 256 MB chunked random-indexing basis is five rows on a 24k-chunk estate), so the copy collided on the new key and `mootx01 upgrade` failed with a unique-constraint error (2026-09-29, the lme-s-wings and convomem benchmark estates). The SELECT now copies each row's own `part_index`; a single-row basis still copies as part 0. `BasisChunkedPersistenceTests` / `basis_chunked_persistence_tests.rs` gain the multi-part v3 → v4 case.

### 2.25.0 -- 2026-09-29

`floatSimilarityPerSignal` / `float_similarity_per_signal`: the per-signal similarity of named content ids' stored whole-record vectors to a query, read by id through each provider's `RIRepresentation` decode and SynapseKit's `FloatMetric.distance`, mapped to the lane's `1 − round(distance × 10 000) / 10 000`; the dense back-fill of the recall rows (GENIUSLOCUSKIT_SPEC 4.28.0). Both ports.

### 2.24.2 -- 2026-09-28

Combines the entries of two development lines (one to 2.20.0, the other to 2.24.1). The two lines numbered some versions independently, so a version number can appear twice below.

### 2.20.0 (2026-09-26)


### 2.24.1 (2026-09-28)

Removed links to private lab records and lab/test commentary; the contract text is unchanged.

### 2.24.0 (2026-09-26)

§ 12.2 E3 amended: the Core AI seams (span and pair) pad onto the
`InferenceShape` ladder instead of the chunk's own longest text, because Core
AI keeps a Neural Engine program per shape and the pool is finite; padded
rows are dropped. Swift only: the candle seam runs on CPU threads and does
not specialise per shape.

### 2.23.0: 2026-09-26

Combine scoped/selected provider and room-topic contracts with retrain progress and owed-basis behavior. B-23 remains specific to legacy unscoped retraining. Preserve both independently numbered 2.18.0 records below.

### 2.19.0 (2026-09-25)

B-25: `basisRetrainOwed` / `basis_retrain_owed`, the read a caller that asks
uses to decide a retrain, both ports.

### 2.18.0: parallel branch records

This version number was used independently on the two branches.

**One line (2026-09-22):**

Independent RI provider selection and admission/current-basis coverage before top-k (B-16b); existing reads remain unchanged.

**Other line (2026-09-25):**

B-24: a basis retrain reports its progress through a caller-supplied callback
(training once, re-embedding once per batch, publishing once), both ports.

### 2.17.0 (2026-09-22)


B-16a: the scope-first lexical read. `InvertedIndex.scopedTopK` /
`scoped_top_k`, `InvertedIndexStore.topK(…isAllowed:)` / `top_k_within`,
`CorpusContentEngine.bm25TopK(query:limit:within:)`,
`bm25TopKBySource(query:limit:within:)` and their Rust twins rank only the
admitted items, exactly; the unscoped read is unchanged.

### 2.16.0 (2026-09-20)

Rust: the basis row's `trained_at` is written in the row store's
millisecond `Timestamp` unit and decoded back to whole seconds, so the
stored ISO8601 text is the training date; seconds written into the
millisecond slot had stamped every Rust basis row in January 1970 on disk.
Pinned by the round-trip test reading the stored value.

### 2.15.0 (2026-09-20)

Swift: the forced reindex path (`indexWholeContentBatch` under
`reindexImpl`) writes a batch's BM25 rows inside one storage transaction,
the bracket the queue-drain path already carried and the Rust twin's
`index_whole_content_batch` always had. Pinned by test: no inverted-index
upsert reaches the store outside a transaction on a forced reindex.

### 2.14.0 (2026-09-20)

§ 12.6: the Rust `ProviderSpanEncoder` runs its chunks on
`MOOTX01_ENCODE_THREADS` threads at once, vectors unchanged, order kept;
the Swift port reads the key for provenance. ADR-030 D6.

### 2.13.0 (2026-09-18)

ADR-029: Core AI is the one Apple runtime. `CoreMLSpanInference` and the
CoreML selection in `SpanEncoderFactory` are gone; § 12.4 names the Core AI
seam alone. The package declares macOS 27 / iOS 27. No Rust change.

### 2.12.0 (2026-09-18)

ADR-028 E3/E4: `SpanEncoderFactory.make` (Swift) is `async` and selects the
Core AI seam `CoreAISpanInference` on macOS 27 / iOS 27 when the model
directory carries an `.aimodel` (dynamic batch and sequence, CLS pooled,
float32, exported by `tools/encoder-models/export-coreai.py`); the CoreML seam
stays the floor. § 12.4 records the order. No Rust change.

### 2.11.0 (2026-09-18)

§ 12.2 seam throughput (ADR-028): pointer-filled inputs, chunk padding under a flexible length, batched prediction under a flexible batch dimension, all cores for candle; the fixture's byte-identical vectors are the gate.

### 2.10.0 (2026-09-16)

B-23: the retrain covers every document; the budget is a hardcoded backstop (10,000,000 documents, 24 h), never a working limit; no settings key.

### 2.9.0 (2026-09-16)

B-23: the document cap bounds the training sample and never refuses an estate; every active document is re-embedded; a skipped attempt is a kept baseline.

### 2.6.0 -- 2026-09-08

Cross-encoder contract (§ 12.5), both ports: `CrossEncoderProfile`,
`PairScorer` / `PairInference` / `ProviderPairScorer`, `RerankDirective`,
pair tokenization (`tokenizePair`, the `tokenizers` pair encode) and
`PairScorerFactory` over `CoreMLPairInference` / `CandlePairScorer`; the
model directory resolver knows the packaged profile. Contract written up in
`CROSSENCODER_SPEC.md`.

### 2.5.0 -- 2026-09-07

Transient sub-span scoring runs under a work bound, both ports. `SubSpanBudget`
holds a per-record byte cap (16,384 bytes, cut on a scalar boundary) and an
aggregate budget of sub-span embedding calls per scoring call (1,024; the
query embedding is not counted). `SubSpanScoring.score` /
`sub_span_scoring::score`, `CorpusContentEngine.scoreSubSpans` /
`score_sub_spans` and `Corpus.scoreSubSpans(query:sourceIDs:)` /
`Corpus::score_sub_spans` visit the candidates in the caller's order, stop
when the aggregate budget is spent, and return a `SubSpanScoringOutcome`:
the scores, whether the budget truncated, the candidates it left without a
window (they keep their stored signals), and the windows embedded. A
candidate the budget reached only partway is scored over the windows it got.
The per-record cap alone never sets the truncation flag. Without the bound a
call's cost was the sum of every candidate's window count, which a client
able to file large records and issue ordinary searches could raise to
hundreds of thousands of synchronous embedding calls per query. Pinned by
the §7 tests of `SubSpanScoringTests.swift` and `sub_span_scoring_tests.rs`.

### 2.4.0 -- 2026-09-07
The representation claims follow the build (I-21): `claimedLanes` /
`CLAIMED_LANES` is `[0]` in the default build and `[0, 1]` under
`WholeRecordDense` / `whole-record-dense`; `registerClaims`,
`reconcileConfiguredProviders`, the shared-family check and the remove and
destroy paths iterate it. Populated estates lose their lane-1 claim and their
float rows through the GeniusLocusKit 1.6→1.7 capsule run by `mootx01
upgrade` (GENIUSLOCUSKIT_SPEC I-26), which supersedes the 2.3.0 note about a
later reclaim. LSA on a switch of its own: the `LsaProvider`, its basis
training and its tests compile only under trait `LSA` (`MOOTX01_LSA`) / cargo
feature `lsa` (both enable `DenseFamilies` / `dense-families`); `DenseFamilies`
no longer compiles it, so `CorpusEnsemble.defaultEnsemble()` /
`default_ensemble()` under DenseFamilies is RI, PPMI, NMF, FDC and under LSA
is RI, PPMI, LSA, NMF, FDC. `EmbeddingModel.lsa` / `EmbeddingModelConfig::Lsa`
stays in every build as vocabulary, like the other family cases. The family
is dark and unproven since 2026-09-07 (DECISION_RETIRED_TECHNIQUES_LEDGER);
no dark-variant gate row builds it.

### 2.3.0 -- 2026-09-07
The whole-record dense float engine becomes an opt-in sidecar, both ports.
Under the `WholeRecordDense` trait (`MOOTX01_WHOLE_RECORD_DENSE`) / the
`whole-record-dense` cargo feature, which `DenseFamilies` / `dense-families`
enables, ingest writes the float row (`vectorIndex` 1, kind float32) beside
the engram row and the per-signal float query surface (`floatNearest`,
`floatNearestPerSignal`, `floatFarthestPerSignal`,
`floatNearestPerSignalWithDiscrimination`, `floatSimilarityPerSignal` (2.25.0:
the by-id read of the stored whole-record vectors' similarity to a query, on
the lane's similarity convention; the recall rows' dense back-fill),
`recomposeDenseVector`,
`FloatLaneOutcome`, `FloatDiscriminationSignal`) exists in the Swift library
target `CorpusKitWholeRecordDense` / the Rust `float_lane` modules. The default
build writes the engram row only, holds no float query surface and answers
the span stage alone (ruling 2026-09-07: one active dense provider per
machine, the Arctic span shape). The representation claims still cover
`vectorIndex` 1 so float rows already in a populated estate stay in place;
a later `mootx01 upgrade --reclaim` may vacuum them. `embedFloat`, the
provider protocol and transient sub-span scoring (`scoreSubSpans`) are
unchanged. The engine members the sidecar reads are `package` visible.

### 2.2.0 -- 2026-09-07
B-12 extended: the standalone constructors (`Corpus`, `CorpusContentEngine`;
both ports) call the SynapseKit ledger preparation for each SynapseKit
declaration before migrating it, so a populated pre-rename estate (ledger rows
under `VectorKit` / `VectorKitClaims`) opens without replaying the vector
ladder; a conflicted ledger (rows under both ids) is left in place with one
warning and construction continues under the current id, so the estate still
opens; only a failed rename call fails construction with `storeUnavailable`
(SYNAPSEKIT_SPEC I-10). Additive (MINOR).

### 2.1.0 -- 2026-09-06

Checkpoint schema v4 drops `corpus_index_state.composition_policy`, both
ports (Bob's ruling: the dead column goes). The v2→v3 `addColumn` step stays
so a v2 estate walks the same ladder; the v3→v4 step is a `dropColumn`,
which PersistenceKit treats idempotently (PERSISTENCEKIT_SPEC I-7b), so a
fresh estate (created at v4 and replayed from version 0) and a re-run both
pass through it. A populated estate opens CorpusKit only through the
composite estate declarations, which carry no migrations, so the column
reaches populated estates through the GeniusLocusKit 1.5→1.6 capsule
(GENIUSLOCUSKIT_SPEC I-25), which `mootx01 upgrade` runs. Nothing in
CorpusKit reads or writes the column at any version.

### 2.0.0 -- 2026-09-06

Separated deferred provider contracts from the current default ensemble.
Removed the live platform-encoder contract.

### 1.28.0 -- 2026-09-05

One index composition. Since schema 19 the adornment store and the stored
distilled rendering are gone, so every `IndexCompositionPolicy` id composed
the same document: the content plus its `ssc_facts` supplement. The knob
retires in both ports. Removed: `IndexCompositionPolicy`, `LexicalIndexSource`,
`DenseIndexSource` (Swift and Rust); `CorpusContentConfiguration.compositionPolicy`
/ `composition_policy` and `with_composition_policy`; `CorpusContentEngine
.compositionPolicy` / `composition_policy()`; `CorpusIndexState.compositionPolicyID`
/ `composition_policy_id`; `CorpusIndexStateStore.mismatchedCompositionPolicy`
/ `mismatched_composition_policy`; `CorpusKitError.compositionPolicyMismatch`
/ `CompositionPolicyMismatch`; and the `reindexPending` / `reindex_pending`
open parameter, which existed only to skip the policy check. The open-time
check itself is gone: an estate opens under the one composition whatever its
rows once recorded. The `corpus_index_state.composition_policy` column stays
declared at checkpoint schema v3 (populated estates carry it and dropping a
column is a schema reduction) and is neither written nor read; new rows take
its `''` default. No migration rewrites the column or the retired estate
setting `index_composition_policy`: an estate that stored either still opens,
and the values are ignored.

### 1.27.0 -- 2026-09-05
Encoder Rerank Program: § 12 added, `EncoderModelSpec` (registry-row value
type, floor `minilm-l6-v2-w60`), `SpanEncoder` / `SpanInference` /
`ProviderSpanEncoder` (prefixes, batched seam, L2-normalised output, empty
input → zero vector), the Spanner rule with its shared fixture, and the
`SpanEncoderFactory` check order and failure classes. Both ports.

### 1.26.0 -- 2026-09-05
Added **B-23 (distributional pooling)**: random-indexing, PPMI, and NMF embed
documents and queries through one function, IDF-weighted sum of the distinct
terms' vectors (NMF: TF-IDF fold-in), L2-normalise, unit corpus-mean direction
removed, L2-normalise, with the IDF table and mean direction fitted at
`finalize()` and carried in the basis blob. Records the measured collapse the
contract corrects (mean pairwise cosine 0.999 / 0.955 / 0.990 on a 13,817
drawer estate) and the no-signal rule for IDF-0 texts. Added **B-24 (basis
format-version gate and migration)**: format version 1 → 2, readers refuse any
other version, the open path serves a stale-version basis untrained and
restores a stale-version counts row as `false`, and the retrain is the
open-time provider reconcile plus the reported `mootx01 upgrade` dense-pooling
convergence step. Added **C-15 (dense pooling)** conformance over the shared
`dense_pooling_vectors.json` fixture, both ports. B-13's load-on-open now reads
"from the persisted basis when present AND current (B-24)".

### 1.25.0 -- 2026-09-04
Cross-reference updated: VECTORKIT_SPEC.md and VECTORKIT_INTERFACE.md renamed to SYNAPSEKIT_SPEC.md and SYNAPSEKIT_INTERFACE.md; VectorKit renamed to SynapseKit throughout. No behavioral changes.

### 1.24.0 -- 2026-09-03

The open-time composition-policy mismatch check is a both-port contract.
At every open, unless the caller has committed to a full rebuild before
serving, the engine scans `corpus_index_state` once (O(rows)) and refuses
the estate when any active row (lexically indexed, not removed; the
feed-cursor sentinel row skipped; an empty recorded id read as `current`)
was built under a policy other than the configured one. The error is
`CorpusKitError.compositionPolicyMismatch` (Swift) /
`CorpusKitError::CompositionPolicyMismatch` (Rust) with the byte-identical
detail `recorded=<id>;configured=<id>`, where `<id>` is the first
disagreeing effective id in the port's row order. The rebuild-committed
skip is `reindexPending` (Swift) / `reindex_pending` (Rust); every serving
open leaves it false, and `mootx01 db composition --set` sets it in both
ports. Rust `CorpusIndexStateStore::mismatched_composition_policy` is the
twin of the Swift helper. The 1.23.0 note that the Rust engine performed no
open-time check is closed.

### 1.23.0 -- 2026-09-03

The policy an estate indexes under is a stored estate setting (LocusKit
manifest key `index_composition_policy`, GeniusLocusKit spec I-23) that
GeniusLocusKit supplies through `CorpusContentConfiguration` at every open;
`MOOT_INDEX_COMPOSITION` is a creation-time seed, not an open-time selector,
and `IndexCompositionPolicy.fromEnvironmentValue` / `from_environment_value`
is the id parser every reader of that id uses. Swift `CorpusContentEngine
.init` gains `reindexPending: Bool = false`: when true the open-time
`compositionPolicyMismatch` check is skipped, because the caller has
committed to `reindex(now:)` before the engine serves a query (the `mootx01
db composition --set` path; every serving open leaves it false). Rust
`CorpusContentConfiguration` carries `composition_policy`
(`with_composition_policy`, `composition_policy()`), the Rust engine records
the configured id on every `corpus_index_state` row it writes and exposes
`composition_policy()`, and `IndexCompositionPolicy`, `LexicalIndexSource`,
`DenseIndexSource` derive `Copy`. The Rust engine performs no open-time
mismatch check; on that port the stored setting and the rows are kept in
agreement by the rebuild `db composition --set` runs.

### 1.20.0 -- 2026-08-15

Extended the B-14 counts-invalidation sentinel contract to both ports. `invalidatedCountsSentinel` / `isInvalidatedCounts` are now public statics on `CorpusProviderCountsStore` in Swift, matching the Rust module-level `INVALIDATED_COUNTS_SENTINEL` / `is_invalidated_counts`. `restoreCounts(into:)` intercepts the sentinel before the v4 term-row branch and before any provider decode, returning `false` for a sentinel blob. A non-empty but undecodable blob still throws. `persistCounts` / `persist_counts_into` gain a sentinel-preserving flush guard: if the provider's maintained vocabulary is empty and the stored row carries the sentinel, the flush is skipped so the sentinel stays on disk and the caller's reindex-path guard can fire. Corrected the reindex-latch description: the latch writes `corpus_reindex_required` into the manifest and enqueues a marker job; the rebuild itself occurs when the counts path declines and the corpus path retrains.

### 1.19.0 -- 2026-08-15

Added the counts-invalidation sentinel contract to B-14. `INVALIDATED_COUNTS_SENTINEL` is a defined empty byte slice the upgrade migration writes to `corpus_provider_counts.counts` to invalidate stale provider counts. The migration preserves the `doc_count` and `vocab_size` monotone anchors. `restore_counts_into` intercepts the sentinel before any provider decode and returns `Ok(false)` ("nothing stored, start from zero"), letting the reindex latch rebuild counts. A non-empty but undecodable blob still propagates `DecodingFailure`. This contract is implemented in the Rust port only. The Swift port carries the identical gap and a follow-up mission must close it.

### 1.18.2 -- 2026-08-15

Vocabulary disambiguation (Nagatha step-18 finding): "frozen base" was
naming both the persisted counts blob (pre-existing usage, §7/§B-13 area)
and the scalar `PersistedBasis.trainedChunkCount` (new B-22 usage). Each
site now carries its qualifier ("frozen base counts blob" vs "frozen base
document count") so the two persisted quantities cannot be conflated by
name (the F-5 defect class, applied to prose).

### 1.18.1 -- 2026-08-15

Corrective amendment: added `foldOrderProvenanceUnknown`
to the `CorpusPathReason` set in **B-22** to precisely describe the standalone RI
rejection (the maintained accumulator folds in ingest-arrival order; a from-scratch
train uses active-chunk order; the two cannot be proven equal for a
float-order-sensitive provider). Guard 4 and the RI per-provider behavior paragraph
are updated to distinguish attached mode (`deltaNotFoldSafe`: a real pending delta
is the operative reason) from standalone mode (`foldOrderProvenanceUnknown`). **C-15**
updated from six to seven corpus-path reasons with the full list. No behavioral
contract changed; this is a precision correction to reason naming only.

### 1.18.0 -- 2026-08-15

Retrain counts path: added **B-22** specifying the
guard chain that governs when a force retrain uses restored counts instead of
full corpus re-tokenization. The six fallback reasons (firstTrain, noCountsRow,
notCountsCapable, deltaNotFoldSafe, populationMismatch, pendingUnresolvable) and
their semantics are now normative. Per-provider behavior is locked: PPMI
delta-folds non-subsumed pending references (pages only that delta), RI is
restore-only (pages zero when pending is empty; corpus path otherwise), LSA/NMF
always take the corpus path. Publication side-effects (basis + counts in one
serializable transaction, per-reference delete preserving subsumed markers,
generation bump without corpus re-embedding) are normative. The population guard
uses `PersistedBasis.trainedChunkCount` (the frozen base document count) + pending-reference count
vs active-content-ID count. Added **C-15** documenting the
`TrainingPathDecision` / `CorpusPathReason` test seam and its conformance
obligations.

### 1.17.0 -- 2026-08-13

- Drain-unit identity (A2): a drain unit's queue session id is now part
  of the post-encode coordination contract, the engine hands
  `(encodedIDs, unitSessionID)` to the orchestrator, one callback per
  drain unit. The session id is claim-scoped (single-pass batch claim),
  so it brackets the unit end-to-end for audit-marker derivation.

### 1.16.0 -- 2026-07-30

Basis blob limit (issue ee#49): `BasisStore` now persists trained
embedding-provider bases using chunked multi-row storage. Blobs are split
into 256 MiB parts and written in one atomic transaction; reads reassemble
parts in `part_index ASC` order. The single-blob schema used before this
version cannot be written for any basis that exceeds `sqlite3_limit`'s
compile-time `SQLITE_MAX_LENGTH` (1 GB). Both Swift and Rust ports ship
the same chunked layout. Existing single-row bases are transparent at read
time via a fallback path that loads a legacy row if the `part_index`
column is absent or if no chunked rows are found. `BasisStore.deleteAll`
and `BasisStore.delete(provider:)` delete across both old and new layouts.

The v3 → v4 rebuild of the table (the 3-column primary key) copies each
row's own `part_index` (2.26.0): a multi-part basis already stored under the
3-column key survives the upgrade part for part.

This is an additive behavioral change. The invariant that `BasisStore`
blobs survive unbounded vocabulary growth (ee#49 root cause: a 122 k-term
RI/PPMI basis compresses to ≈ 950 MiB single-blob → `sqlite3_bind_blob`
error) is now met.

### 1.15.0 -- 2026-07-22

Changed B-14 attached-count persistence from complete blob replacement per
queue burst to a published base plus reference-only canonical-content deltas.
Added atomic checkpoint/reference/anchor publication, revision-aware admission,
restart-stable governor decisions, and provider-compaction requirements. Added
the B-13 deferred resident-index requirement for full reindex. Historical 1.0
basis fixtures remain immutable while production trainable providers use the
1.1 tokenizer generation. Made standalone passage indexing an explicit Swift
trait/Rust feature that GLK/MOOTx01 does not enable; added token window and
overlap configuration, per-database policy authority, range policy
fingerprints, mismatch/rebuild gating, and negative GLK compile-selection
tests.

### 1.14.0 -- 2026-07-20

Accepted the 1.1 shared-content contract. CorpusKit now has standalone and
attached content-source modes over one indexing/retrieval engine. Standalone
CorpusKit remains a complete RAG database and may opt into token-budgeted
passage indexing using revision-bound ranges without copied passage text.
GeniusLocusKit injects a LocusKit-backed source, uses whole-Drawer indexing,
stores no duplicate CorpusKit content, and returns GLK Drawer IDs directly.
Added canonical-identity, GLK passage-darkness, conformance, and 1.0-to-1.1
derived-state migration requirements. The existing Chunk/Chunker/BundleStore
clauses are scoped to the standalone 1.0 compatibility surface.

### 1.13.0 -- 2026-07-16
Surface audit against both Swift and Rust source trees.

Added **I-15** (removed-source persistence): `RemovedSourceStore` records the
set of recall-suppressed source IDs so every rebuild path (reindex, IIS reload)
can exclude them. Schema kit-ID "CorpusKitRemovedSources" v1. Updated
`destroyRecallIndex` (§ 10 "what is destroyed") to include
`RemovedSourceStore.deleteAll()`: the omission was an oversight; the code
already deletes the rows; the spec now matches.

Added **B-15** (expunge contract): the two-step scrub-then-remove sequence, step
ordering guarantee (scrub durable before recall removal), and the statement that
expunged chunk rows survive with emptied text (append-only invariant holds).

Added **B-16** (source-aggregated BM25): `bm25TopKBySource` scores one result
per source (max chunk BM25 score), the Hunter BM25 prefilter path.

Added **B-17** (indexed source IDs): `indexedSourceIDs()` returns the
append-only universe (includes removed sources); callers who need the active
recall set must subtract `RemovedSourceStore.removedIDs()`.

### 1.12.0 -- 2026-06-25
T4 (the recall-driven dreaming contract Decision 7): the encode queue moved off its own plaintext
`corpus_ingest_queue/` maildir onto the **shared per-estate encrypted queue**,
a PersistenceKit backend over `queue.sqlite` beside the estate (via
`EstateConfiguration.queueSibling`, same encryption key) for SQLite estates,
InMemory for ephemeral. Encode jobs are streamed under `stream_id="encode"` and
drained stream-scoped, so a future dreaming drainer shares the same queue.sqlite
without collision; the drain lease is now QueueKit's stream-keyed `DrainLease`
(keyed `"encode"`), replacing CorpusKit's private lease (deleted). Security: the
plaintext content spill beside an encrypted estate is closed. Perf parity: bulk
enqueue is wrapped in one transaction (`PersistenceKitBackend.writeBatch`, both
ports) and batch completion uses the single-pass session update, so the batched
throughput holds on the DB backend.

### 1.11.0 -- 2026-06-25
T3 (single-drainer lease): the encode drain now holds a heartbeat-TTL lease
(`corpus_ingest_queue/drain.lease`) before draining. New behavioral invariant: at
most one process drains a durable estate's ingest queue at a time, every process
still mounts a drain worker, but a worker drains only while it holds the lease;
others stand by and take over within one TTL (15 s) if the holder dies. Internal
mechanism (no public API): heartbeat-TTL, not PID-liveness, so it is portable
(Windows/Linux) and dep/FFI-free. In-memory estates (single-process) take no
lease. Safety net: a rare brief two-drainer overlap during takeover is harmless
because ingest is idempotent (content-addressed chunk ids). Wall-clock here is
infrastructure (same exception as the drain telemetry clock).

### 1.10.0 -- 2026-06-25
T1 (encode QoS throttle): the embed fan-out is now bounded by an `EncodeSpeed`
(`foreground` = all logical cores; `background` = `cores / 4`, floor 1) set via
`Corpus.setEncodeSpeed`. New invariant: the embed throttle changes ONLY
scheduling/concurrency, stored chunks and vectors remain byte-identical to the
prior unbounded fan-out (rows are reassembled in input order). The cap is uniform
across platforms (`available_parallelism`/`activeProcessorCount`) and identical
Swift↔Rust (chunked-batch fan-out). Write strategy remains size-gated, separate
from speed.

### 1.9.0 -- 2026-06-25
Additive (T6, drain status): exposed `Corpus.ingestQueueDepth`, a read-only
`(pending, inFlight)` probe of the ingest drain's frontiers. OBSERVES only;
never claims or drains, so it adds no invariant and does not alter the drain
contract or byte-identity. Returns `(0, 0)` when no queue is mounted.

### 1.8.0 -- 2026-06-24
Added B-14 (incremental maintained counts): the `corpus_provider_counts` table
(`CorpusProviderCountsStore`) keeps each trainable provider's raw additive
statistics current: restored on open, folded per written chunk (`addToCounts`),
persisted at batch boundaries (never per chunk). LSA/NMF persist the lightweight
vocab+doc anchor (TF re-tokenized at refactor); RI/PPMI persist full state. The
`TrainableEmbeddingBasis` counts seam (`addToCounts` / `serializeCounts` /
`restoreCounts` / `countsVocabularySize`) is the byte-identical cross-port codec.
Updated B-13: the empty-basis factory is now retained for every trainable slot,
so `reindex` retrains after restart (frozen-after-restart fix; Rust uses
`reconstruct_trainable_basis`). The autonomic governor's auto-reindex trigger
(NeuronKit) moved from a +25-chunk delta to a vocab-growth trigger
(`max(floor 25, ceil(0.10 × lastReindexVocab))`) reading
`Corpus.maintainedVocabAnchor()`. `destroyRecallIndex` now also deletes counts
rows. ADDITIVE: no existing surface changed.

### 1.6.0 -- 2026-06-23
Added § 11: the Corpus-owned ingest pipeline (queue + drain + bounded worker
pool + `onEncoded` callback + `ingestBatch` parallel compute), relocated from
GeniusLocusKit's `EncodeIntake`. Added QueueKit to the § 3 dependency list
(downstream→upstream, no inversion; the in-memory PersistenceKit backend backs
the queue). No change to the existing recall / embedding / lifecycle contracts.

### 1.5.0 -- 2026-06-21
BundleStore schema v2 → v3 (the node-integrity contract §19): added nullable `content_hash` BLOB column to `chunks` table (hash-on-write via `HashingRowStore`); added `corpus_metadata` table (source_id TEXT PK, merkle_root BLOB nullable) for per-corpus Merkle roots; added `AsOfCoordinate` parameter to all six BundleStore query methods for temporal reads. New invariants: I-11 (hash-on-write), I-12 (as-of temporal reads), I-13 (per-corpus Merkle root). Updated I-10 reference from v2 to v3.

### 1.4.0 -- 2026-06-17
Added invariant I-10 (the `ext` forward-compat slot, the forward-compatible ext-slot contract): `chunks` (BundleStore v2) and `corpus_provider_basis` (BasisStore v2) each carry a nullable `.json` `ext` column, inert in 1.0; on `chunks` it is distinct from `metadata`. Pre-ship pre-provisioning during the 1.0.0 free-migration window.

### 1.3.0 -- 2026-06-17
Added the per-signal dense float FARTHEST (anti-similarity) contract,
ADDITIVE and back-compatible. `floatFarthestPerSignal` /
`float_farthest_per_signal` runs the dense lane in the FARTHEST direction for
every held signal: surfacing the most DISSIMILAR sources ("find things UNLIKE
this") via SynapseKit `findFarthestFloat`. The per-source aggregation inverts
nearest's max-cosine to MIN-cosine (a source is unlike the query only if even
its closest chunk is far) and ranks least-similar first, sourceID ascending on
tie. Same outcome shape, dark-lane observability, telemetry, and slot ordering
as the nearest seam; floatNearestPerSignal is byte-identical and unchanged.
Cross-port conformance is RANK IDENTITY on shared fixtures (the float lane is
reproducible-within-config, not four-way bit-identical: arch spec §6). This is
the seam GLK's RecallShape `antiSimilarLanes` consumes.

### 1.2.0 -- 2026-06-17
Added the N-provider capability + per-signal nearest contract,
ADDITIVE and back-compatible. A Corpus MAY hold an ORDERED
collection of embedding providers (one slot per model, keyed by modelID);
`models[0]` is the DEFAULT signal that every single-signal operation (recall,
floatNearest, embed, embedFloat, modelID, supportsFloat) delegates to. Every
fan-out operation (ingest embed, reindex train, remove, destroy) runs across all
held slots, each under its own modelID: the VectorStore/BasisStore are already
keyed by (modelID, modelVersion), so N providers' rows coexist with NO schema
change. The single-provider corpus is the N=1 special case and remains
byte-identical to the 1.1.0 behaviour (the single-provider basis fixture passes
unchanged). New per-signal nearest behavior: `floatNearestPerSignal` returns one
ranked `FloatLaneOutcome` per held signal tagged by modelID, in slot order, the
6b RRF-fusion seam (no fusion in this contract). Cross-port conformance is RANK
IDENTITY: with all five distributional/co-classification models over a fixed
corpus, the per-signal ranked itemID order is identical Swift↔Rust; raw cosine
similarity is NOT asserted bit-identical (the float lane Lane D is
reproducible-within-config, not four-way bit-identical: arch spec §6). SynapseKit
Lane D became per-modelID so float rows of differing dimension across models are
queried in isolation. The production default stays SINGLE provider; the
default-flip to all-five is a later mission. No existing contract
changed.

### 1.7.0 -- 2026-06-24
Added invariant I-14 (Apple NL embedding providers: the Apple embedding-provider contract): `NLEmbeddingProvider`
and `NLContextualEmbeddingProvider` are Swift-only, opt-in, item-local providers
gated `#if canImport(NaturalLanguage)`. No Rust counterpart (sanctioned divergence).
Absent asset → `[]` / `.zero` (graceful opt-out; never crash, never throw). Projection
seeds "APNLEMB1" and "APNLCTX1" isolate their `model_id` partitions. Neither joins the
default ensemble. Updated `relates_to` to include the Apple embedding-provider contract.

### 1.1.0 -- 2026-06-17
Added the basis-persistence + training lifecycle contract (single
provider): invariant I-9 (one basis row per `(model_id, model_version)`,
core-owned `corpus_provider_basis` table, TEXT-ISO8601 dates, no Bool columns,
primitive-tolerant decode) and behavior B-13 (load-on-open, first-ingest
auto-train, `reindex` fresh-basis retrain + re-embed, lifecycle basis wipe; all
deterministic, byte-identical cross-port). Updated B-12 to note the third
(BasisStore) schema applied at init. Additive; no existing contract changed.

### 1.0.0 -- 2026-06-14
Established under VERSIONING.md: version number removed from the filename; front matter normalized; baselined at 1.0.0.- **v1.21.0 (2026-08-20)**, Trailer lexical supplement (DECISION_DENSE_LANE_ENRICHMENT Wave-2 delivery ruling): whole-content index units tokenize the verbatim canonical text PLUS the grammar-v1 enrichment-trailer tokens scanned (never regex) from the dense-composition text, the LAST well-formed `(*[ … ]*)` block. The canonical text itself is never modified and remains the payload; the supplement participates in BM25 keyword scoring only (measured basis: the anarrow oracle arm, temporal MRR 0.4154→0.4487, 3/11 never-rescued misses recovered; storage cost <1%). Supersedes the "text is always the lexical text" note. Passage-mode sub-spans remain verbatim-only.

### 1.22.0 -- 2026-09-02
Index Composition Policy: added `IndexCompositionPolicy`, `LexicalIndexSource`,
and `DenseIndexSource` types that record as a named, versioned policy what text each index
lane consumes. The policy id (e.g. `"lex=original;dense=distilled"`) is stored in
`corpus_index_state.composition_policy` (schema v2→v3) and validated at engine open time
against the configured policy: a mismatch raises `CorpusKitError.compositionPolicyMismatch`.
Named policies: `.current` (cell A, production default), `.lexicalAdornments` (B),
`.denseAdornments` (C), `.bothAdornments` (D), `.lexicalBaseline` (E). Policy selected
at estate open via `MOOT_INDEX_COMPOSITION` env var; absent/unrecognised → `.current`.
`CorpusContentConfiguration` gains a `compositionPolicy` field (default `.current`).
`CorpusContentEngine` exposes `compositionPolicy: IndexCompositionPolicy`. Swift and Rust
twins are conformant.

### 2.19.0 — 2026-09-22

RI profiles and stored-space identity contracts.

### 2.20.0 — 2026-09-22

Wing LSA generations, cohort revalidation and revision-aware selected reads. Retain defaults. Additive contract.

### 2.21.0 — 2026-09-22

Sparse directed PPMI kernel, revision-aware wing lexicon and bounded opt-in consumer contract. Additive contract.

### 2.22.0 — 2026-09-23

Promote the implemented room-local NMF publication, invalidation and authorized query contract.

## 9.2.0 -- 2026-11-11

- 2026-11-11 — agent-aed6584e6e67da192 (R-71 limit honesty, the widening loop this hardens; no new K or R id): CorpusKit candidate counts saturate at the port's integer maximum instead of overflowing (both ports: the initial max(limit x 4, floor) and every doubling), a doubling that would overflow is refused with storeUnavailable ("candidate window exceeds the representable bound"), and a float-lane read reports it as that signal's storeError; the top-k heap reserves at most the index's population. SPEC and INTERFACE state the saturation and the refusal in both twins.

## 10.0.0 -- 2026-11-11

- 2026-11-11 — doc-level-restate-2 (R-205, R-351, R-352, R-353, S-462): The rulings register restates the dropped document levels and lands R-351 (Doc-Level lines), R-352 (ARIA_LEXICON trust values) and R-353 (first-promote figures, counted over the first promotion's range: 2,336 first-parent commits of which 813 merges in total and 30 on the first-parent line; 1,186 reached only through second parents); R-205 item 3 names which ruling item removes each source scan. No code change.
- 2026-11-11 — agent-a78038bd371d8ecdd (corpus-drop-contract; S-478): CorpusKit's release-the-last-reference teardown stops the drain workers but no longer promises their exit; only drop_ingest_queue / dropIngestQueue awaits it. Rust drain workers hold the queue weakly and release it before the engine or corpus; docs (SPEC and INTERFACE, Doc-Level major) and comments in both ports state the narrowed guarantee.

## 10.0.1 -- 2026-11-12

- 2026-11-12 — agent-a8cbbf1d0e4c6d0e2 (R-348): CorpusKit test comment corrected. The comment in content_engine_tests.rs engine_claims_its_representations now says the whole-record float lane (vector_index 1) is claimed for every slot, and lane 0 only in standalone mode or for the default slot, as register_claims does. Comment only; no code or assertion change. No public surface change.

## 10.1.0 -- 2026-11-12

- 2026-11-12 — agent-a3cecc398aece340d (no K or R id cited): the two mid-pass-release drain tests move to the CorpusKit Rust integration group and reach the ingest queue through the test-seams weak_ingest_queue accessors on CorpusContentEngine and Corpus; CORPUSKIT_INTERFACE (both twins) documents those accessors as an additive Rust test seam; the zone AGENTS D1a row drops its test-file count. Test placement and documentation only; the accessors compile only under test-seams.
- 2026-11-12 — agent-ae62ff2731d6acc4c (R-322 item 3): CorpusKit's `deriveChunkHLC` floors a fractional `now`, so a backfilled stamp is never later than the upgrade instant; a whole-millisecond `now` reads exactly, and `createdAt` keeps the nearest millisecond. Swift only; the shared backfill vectors gain V2_fractional_now_floors, and CORPUSKIT_INTERFACE states the now rule.
- 2026-11-12 — agent-adb722e2ca7aef4de (R-1, S-493): CorpusKit adds `Spanner.wordRanges` / `spanner::word_ranges`, the UTF-8 byte range of each `words()` token in the original content, built on one scan shared with `defaultKeywordTokens`; pinned by the 14-case `word_range_vectors.json` read by both ports; SPEC 12.3 and INTERFACE document it, with the published twins identical to their sources.
- 2026-11-12 — agent-abe8c787b8509c0a3 (no K or R id cited): CorpusKit's wing-lexicon tests move to their groups in both ports: the fold-cost tests to validation, the rollback and long-capture tests to integration, and the Swift batch test's storage to in-memory. The rollback-record counter is now a test-seams feature, and the interface and AGENTS lines follow.
- 2026-11-12 — agent-a152ca08ab1201dd8 (S-243, S-499 item 4): CorpusInboundSyncStorage forwards the no-tables fact (Swift hasNoTables, Rust has_no_tables) to its base in both ports, not the protocol default's featureGated refusal; CORPUSKIT_INTERFACE says so (source and _public twin); a forwarding test in each port.

## 10.1.1 -- 2026-11-12

- 2026-11-12 — agent-a2941111040d3f030 (no K or R id cited; SPEC I-21): CorpusKit reconcile keeps a released lane-1 claim released in both ports; the I-21 note records that the indexing writers still re-claim lane 1 on a released estate's next ingest, an open defect against GENIUSLOCUSKIT I-26; AGENTS.md's anchors and D28 row point at I-21's current lines.

## 11.0.0 -- 2026-11-12

- 2026-11-12 — agent-ac54055a28044f004 (no K or R id): the CorpusKit list-bind, shared-vector-byte, reference-fold and reindex tests run on an on-disk SQLite store beside their InMemory unit forms, the Rust integration program names the engine-refusal test seam, and the interface and lane guide describe the on-disk copies; test layout and documentation only, no source change.
- 2026-11-12 — agent-abeee9cc2b546eb0e (S-500): CorpusKit keyword-only reindex and the inverted index take no instant in either port: reindexKeywords() and InvertedIndexStore index drop the unused now, with the SPEC and INTERFACE rows that name them.

## 11.1.0 -- 2026-11-13

- 2026-11-13 — agent-a411f87e101ffac56 (S-505 item 2, SPEC I-21): the released-estate writers (ingest, batch index, queue-job prepare, drain, backfill, recompose) take no lane-1 claim and write no vector_index 1 row, pinned by twin tests in both ports; the I-21 writer rule is declared a minor change.

## 11.2.0 -- 2026-11-14

- agent-aae660bb7ffac0381: fix(CorpusKit): passage young-basis settle re-covers through the reindex passage pass (Swift)
- corpus-passage-drain-docs: docs(orc): CORPUSKIT_SPEC: the passage drain (CorpusKit passage-drain SPEC text)
- 2026-11-14 — corpus-spec-external-marker (no K or R id named; no settled item): CORPUSKIT_SPEC marks the candle file-set line in its model_dir_for resolution with the external marker, since those files are not in the repo; SPEC text only, and the published twin is identical to its source.

## 11.3.0 -- 2026-11-14

- 2026-11-13 — agent-a54f1aa515fad93bf (no K or R id named): the CorpusKit ONNX model resolver accepts an ONNX-only model folder (vocab.txt plus the graph directory) for the arctic and cross models, beside the candle set; INTERFACE required-files text; code and INTERFACE only.
- 2026-11-13 — corpus-onnx-files-docs (no K or R id named): CORPUSKIT_SPEC section 12.5a and the model-directory text state the ONNX-only model folder that the resolver accepts for the arctic and cross models, and that the resolver does not read MOOTX01_ENCODER_RUNTIME; SPEC text only.

## 12.0.0 -- 2026-11-14

- 2026-11-14 — agent-acab98446114963fd (S-500 item 2, S-521; R-139, R-149): CorpusKit's drain owns an injectable clock, real by default in both ports, and passes each drain unit's encode-end instant, read once after its batch commits, to the onEncoded callback (Swift Date, Rust epoch milliseconds); the batch instant still stamps every other drain write. CORPUSKIT_SPEC § 11 (Drain clock) and CORPUSKIT_INTERFACE (onEncoded, setDrainClock, with_drain_clock) carry the change.
- 2026-11-14 — corpus-encoded-instant-docs (no K or R id named; settled S-521, S-500): CORPUSKIT_SPEC states the encode-end instant the on-encoded callback carries, read once per drain unit after the batch commits and only when the callback fires, and the drain clock as the one sanctioned clock seam; SPEC text only, and the published twin is identical to its source.

## 12.0.1 -- 2026-11-14

- 2026-11-14 — agent-a824677230125f52e (no K or R id named): the drain-timestamp test helpers in Swift and Rust state that their two ports share the instants and not the texts; the nine new CorpusKit source files each name the integration test that covers them in a header, or have a sibling test file; no SPEC or INTERFACE section changes.

## 12.0.2 -- 2026-11-15

- 2026-11-15 — agent-a6f7c09b700c75e98 (no K or R id named): the Rust young-basis passage settle twins move from the in-file tests to rust/tests/integration on the public surface, gated on standalone-passages; they assert the completed job and its encode, and the Rust twin is named passage_drain_settles_young_basis, its reply count not asserted (the mounted worker drains); no SPEC or INTERFACE section changes.

## 12.1.0 -- 2026-11-16

- agent-ad15c2d8e61d3d484: feat(corpus-engine-mode-read): Swift CorpusContentEngine.engineMode reports mode and index unit; configuration stays private (S-589) (Added: var engineMode (packages/kits/CorpusKit/Sources/CorpusKit/CorpusContentEngine.swift), struct CorpusContentEngineMode (packages/kits/CorpusKit/Sources/CorpusKit/CorpusContentEngineMode.swift), fn engine_mode (packages/kits/CorpusKit/rust/src/content_engine/engine_mode.rs), struct CorpusContentEngineMode (packages/kits/CorpusKit/rust/src/corpus_content_engine_mode.rs), mod corpus_content_engine_mode (packages/kits/CorpusKit/rust/src/lib.rs))

## 12.1.1 -- 2026-11-16

- 2026-11-16 — corpus-b27-spec (no K or R id; B-27, S-596): CORPUSKIT_SPEC says the binary and float vector lanes embed effectiveDenseText on every path, never the ssc_facts supplement; stored vectors heal on a retrain, a new revision or a full reindex, with no index-version bump (option A).

## 12.2.0 -- 2026-11-17

- 2026-11-16 — agent-aa174c03b2c803d30 (no K or R id): whole-content vectors embed the record's effective dense text (the verbatim text when no dense text is supplied), never the ssc_facts supplement, in both ports; the keyword document keeps the supplement. CORPUSKIT_INTERFACE and the field comments say so. Tests added in the unit group in both ports.

## 12.3.0 -- 2026-11-17

- 2026-11-17 — corpus-coreai-deadline-spec (R-369): the CorpusKit SPEC 12.2 sets call bounds for the Core AI seams (a load 180 s per unit attempt, an entrypoint lookup and a prediction 30 s), states that a load overrun stops the load, and adds the dead mark for a model whose prediction or lookup overruns or throws; Swift only, with the Rust parity note. Doc-Level minor.

## 12.4.0 -- 2026-11-18

- 2026-11-18 — agent-ae8ce9adfa961e657 (S-617, S-633): CorpusKit's Core AI calls are bounded (load 180 s, lookup 30 s, prediction 30 s); an overrun or a prediction's runtime error marks the model dead for good; only the caller's own cancellation passes through as CancellationError; the next operation tries the accelerator again through a new seam or after a transient refusal.
- 2026-11-18 — corpus-dead-mark-s633 (S-633): CORPUSKIT_SPEC 12.2 says how the next operation may try the accelerator again after a dead mark: through a new seam, or after a transient engine refusal, never by re-loading beside a stuck call.

## 12.5.0 -- 2026-11-18

- 2026-11-18 — corpus-onnx-deadline-spec (R-369, S-633): CORPUSKIT_SPEC §12.2 gains the Rust ONNX deadline rule, with the same bounds, errors, texts and dead mark as Swift (OnnxCallBounds: load 180 s, lookup 30 s, run 30 s; DeadlineExceeded, ModelDead, dead final). The Rust code lands in corpus-onnx-deadline (agent-a9d795892f7e7caec); this SPEC text lands from an orc tree per R-369.

## 12.6.0 -- 2026-11-20

- 2026-11-20 — agent-a569ee1be1d6232df (no K or R id): the wing LSA matrix budget has a test seam in both ports (Swift `ScopedLSAIndex.maxCellsForTests`, a task-local; Rust `with_scoped_lsa_max_cells_on_this_thread`, behind test-seams), so a three-document cohort reaches the full-vocabulary refusal; production budget and refusal are unchanged; the live OS log reads (Swift process-log test, Rust engine-refusal live read) move from integration to validation in both ports, and the switched-off values get a pure unit test; the INTERFACE documents the seam.

## 13.0.0 -- 2026-11-21

- 2026-11-20 — agent-a9d795892f7e7caec (CorpusKit Rust; Kong agent-a9d795892f7e7caec #1–#4 and #9; S-617, S-633, S-641, S-650, S-658, S-659): every ONNX Runtime call of a graph set (first load, shape session lookup, run, engine re-attempt, fall-back) runs on a helper thread under a bound (180 s per load attempt, 30 s lookup, 30 s run); an overrun ends the call with DeadlineExceeded and the call is left running. An overrun or a runtime error marks the set dead, and every later call is ModelDead with no ONNX call. A dead set's re-attempt starts no load and sets no clock, and a re-attempt load that finishes after a death installs nothing. A fall-back lookup waits at most its own bound while a fall-back moves the set. EncoderError gains DeadlineExceeded and ModelDead; OnnxGraphSet::open takes the model id; INTERFACE states the bounds and the errors in both ports. Tests: unit tests of the classifiers, the due rule, the walk and the reattempt lists; integration tests of the gate, the fall-back watch and the Neural Engine rule through a fake timer on real threads.
- 2026-11-20 — corpus-reattempt-dead-spec (D574): CORPUSKIT_SPEC §12.2 says a Swift re-attempt installs nothing once its end check sees a death, and that a death recorded after that check is kept by the gate; the Rust parity sentence for a dead set's re-attempt is unchanged and matches the code.
- 2026-11-21 — agent-a487307c461a45f34 (CorpusKit, feature corpus-basis-publish-with-generation): a reindex now writes its trained basis rows in the same shadow mutation transaction that flips each trainable model's generation to serving, and refuses the publish when a model's shadow is no longer building. Training still commits counts and references when it runs, so a killed reindex can leave the counts ahead of the persisted basis. An interrupted reindex leaves the old basis and generation serving and its shadow building; the open-time reconcile no longer ends building shadows. Both ports, with integration tests in both and the INTERFACE text for the publish; the SPEC text is a draft in the hand-back.

## 13.1.0 -- 2026-11-21

- agent-ae547686ad24f0dd8: feat(CorpusKit): Swift task-local test seam for the content drain claim limit, so a caller's test can bound each drain claim (Added: fn with_content_drain_claim_limit_on_this_thread (packages/kits/CorpusKit/rust/src/with_content_drain_claim_limit_on_this_thread.rs))

## 14.0.0 -- 2026-11-22

- 2026-11-21 — agent-aee5e080580db8a49 (no K or R id recorded): the counts store carries a subsumed reference flag in its bitmap, in both ports, with its bytes and decode paths tested.

## 15.0.0 -- 2026-11-28

- wpkvlvnrtrlmolvvuuzwvpyxrmqwqnzy: CorpusKit: HLC stamps pass the generator's counterExhausted refusal up (R-295)
- nmzormxzsyrtmvwlpovzlsvtyzrtvvxn: CorpusKit: young-basis settle publishes through reindex's staged publication with one reindex pass per engine; erasure, inbound sync, ingest accounting and sync engine state in one-symbol files; erasure refusal tests assert their kinds; busy refusal recognised by SynapseKit's predicate; Core AI gate proven with the cooperative pool held
- luxvuxnqxuqrvwnzpqqxwpuxwoztvnty: CorpusKit: Swift CorpusKitError text equals Rust Display; direct train waits on the reindex pass gate (both ports); Swift Core AI re-attempt tries the engine only and resumes off the cooperative pool; Rust StoreUnavailable helpers in the R-220 form; busy publish refusal text parity; drop-promptly test without a clock; SPEC/INTERFACE lines (lane-owned, Orc #43341; re-attempt per Orc #42594)
- okpvnvklvpytukzulwlmtnomumokynot: CorpusKit: young-basis settle retrains young grown slots only, first ingest waits on the pass gate; erasure checks read every generation; R-295 queue clock and latch refusals in the SPEC
- kouxxtnlorwsxyqzxnpnkyopvpvwxyrr: CorpusKit: the inbound sync seam forwards every Storage call with a default (bulk-write durability options, index-drop window, audit-table probe) to its base, both ports; engine methods added since v54 move to sibling files and over-limit test files split by subject, with shared fixtures in one place and two real-SQLite erasure checks in the integration group; the erasure-generation check reads its planted superseded row from the raw vectors table; anchors re-pinned. Doc-Level: CORPUSKIT_INTERFACE minor (the index-drop window and the audit probe now forward).
- nmsqmqylwqtyvtzplusxnuqloxtnmutx: CorpusKit: Core AI engine loads recover from a purged specialization: CoreAIEngineGuard.compile clears the asset's compiled entry and loads once more when the load fails with the purge signature (public isPurgedSpecialization; Swift only, Rust's ONNX Runtime CoreML plans are a different cache); the AppleEncoders NL provider tests now run in the zone's Swift test run as an extra trait set; the inbound sync seam's forwarding tests move to the unit group in both ports, with a test through the wrapper for every remaining forwarded Storage default; over-limit test files carry the reason they stay whole (one split); test headers drop their history clauses; INTERFACE section 7 names the index-drop window and the audit probe; comments and anchors made true.
- kquyvqpsmznuutxznkqrvyrxkyxylwmu: CorpusKit: stale-shadow refusal text parity; doc anchors and wording sweep
- uorupvvrzvprtupkzsmqsyxmxxprmupr: CorpusKit: name GeniusLocusKit's reindex sweep in the blocked-record docs. Doc-Level: CORPUSKIT_INTERFACE patch
- qslkwqllzsuzxzvnzlvnsqzuustmownr: docs(orc): land AriaMcpKit, GeniusLocusKit and CorpusKit SPEC drafts, regenerate six twins

## 15.1.0 -- 2026-11-29

- lvmrwlxvlkzkouulszsonwpqqmllwptu: CorpusKit: inbound sync storage forwards the WAL checkpoint to the wrapped storage, both ports; cross-encoder artifact_name doc names the .aimodel artifact

## 16.0.0 -- 2026-12-09

- mxzzsvmrtrxtnllxxmzvstvomnuxtovw: land mxzzsvmrtrxtnllxxmzvstvomnuxtovw (zone/CorpusKit)
- skspkoqonmpxnoypsszquxstntolxxql: land skspkoqonmpxnoypsszquxstntolxxql (zone/orc)
- tllmtlqospxsrmwwkpluqqwruoptvuuk: land tllmtlqospxsrmwwkpluqqwruoptvuuk (zone/orc)

## 17.0.0 -- 2026-12-10

- tnpmrtzwqtsvqwxmqrprtqlpvqorpkqr: CorpusKit: the cross encoder runs the two-asset fp16 Core AI form

## 17.0.1 -- 2026-12-10

- tnkwsxtvtovkqulntknmnzotutzlpmvq: docs: CORPUSKIT_SPEC and CROSSENCODER_SPEC describe the cross encoder's two-asset fp16 Core AI form (ADR 0026) apart from the one-asset span encoder, and what a directory missing one asset does; LOCUSKIT_INTERFACE labels insertRecallTraces(_:now:) as on DrawerStore and Estate. Doc-Level: major

## 18.0.0 -- 2026-12-14

- xqwlxwwrmrwyvzwyuwqkwnmmqqslkotz: orc: designer spec lines for the ONNX and Core AI model loads. CORPUSKIT_SPEC 12.2: the Swift span encoder takes the two-asset fp16 hi/lo Core AI form when both assets are present. ONNXRUNTIMELIB_SPEC 7 follows what tooling-ort-in-release shipped: lib/ holds only the runtime's shared libraries, notices ship in lib/, the writer is mootx01 models ort-library run as the installing user. MODELRUNTIMEKIT_SPEC names the LLMLingua window boundary ids (mBERT 101/102/0, XLM-R 3/3/3). FACTEXTRACTIONKIT_SPEC: the Rust ONNX GLiClass finder member (runtime gliclass-onnx, Float16 base-64 id planes, attention_mask, host-built label_pool, first label-count logits columns) and the GLiClass parity line (own_reference gated at 0.01, lab probabilities reported). Doc-Level: minor
- rqrkklnnrmmolntzzzysroslkyzlymrn: CorpusKit: Arctic embed (VEA-arctic-s) loads in aimodel's handed fp16 forms on Core AI and ONNX.
- klkwlvsqxnqurxzxpomltxkzqkyupqvo: land klkwlvsqxnqurxzxpomltxkzqkyupqvo (orc)
- ryuvmlwlwystvsovokkqxxmlvtlqplxy: CorpusKit: Rust ONNX pair seam reads the three-plane fp16 CEM graph; live span and pair graph tests
- zvwtzvrznxxvuzsvzqvumokltlzpptyr: Specs: a Core AI rung's load is the model open plus the functions the loader takes before it returns; the engine guard covers all of it (a purge at either is cleared and loaded once more), and a function load that throws fails its rung like a failed open (MODELRUNTIMEKIT_SPEC The compute ladder, CORPUSKIT_SPEC The Neural Engine rule, FACTEXTRACTIONKIT_SPEC The compute ladder). jin.toml: corpus-kit-providers-integration passes MOOT_CEM_ONNX_DIR and MOOT_CEM_VOCAB through to CorpusKit's CEM three-plane live test. Doc-Level: minor
- zmvtvroqllkuqnzzwszxqrnxvlypzouy: land zmvtvroqllkuqnzzwszxqrnxvlypzouy (orc)
- uxtkkklnsmumwlrwtoxuytxxqntwmvlo: land uxtkkklnsmumwlrwtoxuytxxqntwmvlo (CorpusKit)
- zpmymxlouunpzwqzszsvxoyytmrrvvqk: squash zone/orc
- pwqwqvnvxptpqqkvtzowonxwwnxtsyys: orc: Core AI compile signs read in the child's own process (ADR 0060) and the GLK serve line names its unit and provider (ADR 0061); a missing or purged compiled entry is compiled ahead, never loaded again in a request, and the purge clear goes through AIModelCache.deleteEntries (ADR 0062, 0063); Windows installs over an earlier LOCALAPPDATA Programs install move PATH, keep the old files and print one line, and upgrade re-points tasks, client entries and ort_library (ADR 0064); ONNXRUNTIMELIB 7/8 carry the Windows ML catalog provider choices (ADR 0065). Root install.ps1 refuses an archive missing mootx01.exe, mootai.exe or DirectML.dll before placing anything and checks mootai.exe's signature up front (fixes yspmktls#1), and takes an earlier LOCALAPPDATA Programs mootx01 off the user and session PATH with the removable-folders line. install.ps1 not run here (no pwsh); its PowerShell 5.1 parse and install cases go to gammaAI through creator (rule 18).
- unsqqrxxlsoyuuqvnkrpmyxnnpxuzxxw: land unsqqrxxlsoyuuqvnkrpmyxnnpxuzxxw (CorpusKit)
- upvypwnttlstzswrnvkmoumzurstusoy: land upvypwnttlstzswrnvkmoumzurstusoy (orc)

## 19.0.0 -- 2026-12-15

- yrvmvmuuxtnkxkqkunqlozrpsuuwwqvt: land yrvmvmuuxtnkxkqkunqlozrpsuuwwqvt (CorpusKit)
- tqsslunkrmxwvyqoywpklovxyvkvuxpo: land tqsslunkrmxwvyqoywpklovxyvkvuxpo (orc)

## 19.0.1 -- 2026-12-15

- kupxxvnypqstppmztsowkvlmyovkonzw: orc: spec text for sets walk-norung and onnx-provider-lists follow-ups (ADR 0092-0097), install.sh records and removes what it places in a custom layout, the estate tree home rule, and jin.toml MOOT_NUEXTRACT_ONNX_TINY

## 20.0.0 -- 2026-12-15

- lyppqyonqxlmzknnprkxzrkvltmtnnxp: CorpusKit: model loads and entrypoint lookups have no time bound (only a prediction keeps its 30 s bound, Swift and Rust); a no-rung ONNX walk ends ModelUnavailable with the model id and the walk's reasons; the missing-entry test covers the GPU entry check; a refused compile on a one-asset package counts one purged asset; INTERFACE and AGENTS brought to the code. Requests: ck-docs-onnx-ladder, ck-load-bounds-out, ck-ff-purge-one-asset, ck-ff-norung-reasons, ck-docs-load-bounds. Alone, no set (Orc 74144). Doc-Level: docs/reference/CORPUSKIT_INTERFACE.md major

## 20.0.1 -- 2026-12-15

- svxskqykpwwtqpsywtuuzxunwsysrrky: land svxskqykpwwtqpsywtuuzxunwsysrrky (CorpusKit)

## 20.0.2 -- 2026-12-15

- suvlnzqlxkmwvvpurrxqoltsnkzyvnzt: orc: spec and root installers for sets tiny-serve-compile and walk-entry-at-use (ADR 0100-0109), install.ps1 Path kind rule, estate-tree spec, docs pass

## 21.0.0 -- 2026-12-16

- xurrqvtkwwlxrlsxnmpzsukpzznyxkyt: CorpusKit for set minilm-onnx-asset: candle leaves corpus-kit-providers, EmbeddingModelConfig::CandleNL is renamed Pretrained, and OnnxMiniLMProvider (feature onnx) is the all-MiniLM-L6-v2 EmbeddingProvider over the packaged ONNX graph, checking vocab.txt against the floor spec's tokenizer hash before it loads; env-gated live tests drive it and SpanEncoderFactory on the floor spec over ONNX. Also: the macOS engine-refusal check runs when the Neural Engine list is a gap; svxskqyk test and convention fix-forwards (shared fixtures, named syslog priority, canary and no-unified-log rows that run on every target, LoadFailed walk row, Swift helper and stand-in in the fixtures file).
- mxzntoosyprqylvllxskkzlvuwnwqzzk: land mxzntoosyprqylvllxskkzlvuwnwqzzk (orc)

## 22.0.0 -- 2026-12-16

- nqmylupyqnuptoormutvykuwztnnpuzz: land nqmylupyqnuptoormutvykuwztnnpuzz (CorpusKit)

## 23.0.0 -- 2026-12-16

- pnqquqwywsllntutsrykzlyonnpxppml: land pnqquqwywsllntutsrykzlyonnpxppml (CorpusKit)

## 23.0.1 -- 2026-12-16

- vuxzvzoywlnmyvknlqopskorowqyrnpv: land vuxzvzoywlnmyvknlqopskorowqyrnpv (orc)

## 23.0.2 -- 2026-12-16

- qozqskmnmmwsmnxznxmtwkktowmzwmmq: docs: designer specs for set walk-entry-at-use. MODELRUNTIMEKIT_SPEC: CoreAIModelLoad throws Swift ModelComputeLadder.NoRung through, so the model host records the model off with its reason (ADR 0139). CORPUSKIT_SPEC 12.2: a Swift walk that opens no rung, captured or not, ends modelUnavailable with the walk reasons, and one that skipped a missing entry then failed a lower rung ends loadFailed, in both ports, no new case; Status for Swift raw Waiting until ck-load-at-use lands (ADR 0140). Doc-Level: minor

## 23.0.3 -- 2026-12-16

- owmvuwqvylmklnnpvlouqlxmszmzskvo: docs: designer specs for set walk-entry-at-use. CORPUSKIT_SPEC 12.2: outside a capture a Swift walk that opens no rung ends modelUnavailable and a skip then failed lower rung ends loadFailed, as Rust; inside a capture Swift passes ModelCompileAhead.Waiting through, its reason "compiled entry missing; compiling ahead" when no rung was tried and each unit reason in walk order when a lower rung failed (ADR 0141). FACTEXTRACTIONKIT_SPEC and MODELRUNTIMEKIT_SPEC: the Rust Tiny serving-child load runs inside compile_ahead::load_at_use under nuextract on the shared queue, Rust compiles its Tiny by model name through that closure, and Rust mootai bench loads uncaptured; Status lines until built (ADR 0142). Doc-Level: minor

## 23.0.4 -- 2026-12-17

- xltnkvxuwksxxwytrxlxttoxmmwuynqw: docs: designer specs after set walk-entry-at-use and mootx01 wwpnxmzv. INSTALLER_INTERFACE matches the harness-memory enable, disable, uninstall and backups (ADR 0143, 0144); harness restore treats a slug or name as one path segment on every OS, skipping backslash and colon names in both ports, and a failed estate listing prints its reason (ADR 0146, 0148). CORPUSKIT_SPEC and CORPUSKIT_INTERFACE skip and no-rung wording; MODELRUNTIMEKIT_SPEC and FACTEXTRACTIONKIT_SPEC ADR 0142 Status out; the Rust Tiny no-rung walk and an ONNX Runtime that does not initialize answer the host Failed with their reasons through one ModelRuntimeKit mapping (ADR 0145, 0147). Doc-Level: major

## 23.0.5 -- 2026-12-17

- qqyoxlvmoyyuxxnlznuqllukvokptlpp: docs: no product process loads LLMLingua; both Core AI exports load and compile in the mootai child, and Swift mootai hosts w8a16 as Rust does (MODELRUNTIMEKIT_SPEC § The mootai child, INSTALLER_INTERFACE Model packages, MOOTX01_CLI_SPEC § 1, MOOTX01_CLI_INTERFACE; ADR 0155, Status lines for today). mootai compile names what the loader gives its host, so the Rust Tiny line carries ONNX Runtime status while finders and judges keep unavailableBackend (ADR 0154). Core AI cache-folder wording: the engine guard clears the folder cacheFolderName() names, clear(entryNames:) takes cache folder names (ADR 0153). Doc-Level: minor

## 23.1.0 -- 2026-12-21

- mwpxsmqsvskxquopossmkyqozwsmnltr: land mwpxsmqsvskxquopossmkyqozwsmnltr (CorpusKit)
- olvuxsmltpkrxmyrxmwxnmvynykttkvt: land olvuxsmltpkrxmyrxmwxnmvynykttkvt (orc)

## 23.2.0 -- 2026-12-21

- yxuzkqzynqrsuvtunoztqlknlzvxrzun: land yxuzkqzynqrsuvtunoztqlknlzvxrzun (CorpusKit)

## 23.2.1 -- 2026-12-23

- qqryvuskrlvxwxwmvyvpupkzsrvmwtmt: land qqryvuskrlvxwxwmvyvpupkzsrvmwtmt (orc)

## 23.2.2 -- 2026-12-23

- nxntrknwklklosqqylopuonzzkpnlrrt: docs(orc): reapply the designer's spec work held back for the recovery batch: ADRs 0206-0230 with their spec and interface lines, public twins and jin.toml (the reverse of the recovery back-out; ConvergenceKit spec lines already on develop)

## 24.0.0 -- 2026-12-24

- oypswmzywlrwzpwkqylqysvuomlrnkys: land oypswmzywlrwzpwkqylqysvuomlrnkys (CorpusKit)

## 24.0.1 -- 2026-12-24

- umtwwknpqvmvztwzvuvwsmwlrtomtlpw: land umtwwknpqvmvztwzvuvwsmwlrtomtlpw (orc)

## 24.0.2 -- 2026-12-24

- xxupyrykvuyuwottzzxopoptosztnxzr: orc: kit docs homes, spec rulings and public twins since 13d41671cb

## 24.1.0 -- 2026-12-24

- quokmqkopooumkzlvlrxqmpklrqrozzw: CorpusKit: oypswmzy fix-forwards (room topics, drain-once busy, load pins, drain test waits) and their docs

## 24.1.1 -- 2026-12-24

- uzouqnspwnzqtzsontrnkrmomktoytrs: land uzouqnspwnzqtzsontrnkrmomktoytrs (CorpusKit)

## 25.0.0 -- 2026-12-28

- rozmvqrxvytmvurtruzvvoquszxzwlmm: land rozmvqrxvytmvurtruzvvoquszxzwlmm (CorpusKit)
- konzouuzqwpklwwottvzzvqmnszxokoy: land konzouuzqwpklwwottvzzvqmnszxokoy (orc)

## 25.1.0 -- 2026-12-28

- lksonvwssotpupokkzpvwunnzrlsuwrk: land lksonvwssotpupokkzpvwunnzrlsuwrk (CorpusKit)
- nmznspsmvtmyumrnxwytrlqrwrzxpwmt: land nmznspsmvtmyumrnxwytrlqrwrzxpwmt (orc)
