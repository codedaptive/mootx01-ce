---
title: CorpusKit Specification
version: 25.1.0
status: accepted-1.1-target
date: 2026-12-28
description: "Behavior and invariants for CORPUSKIT. 9.1.0: MINOR. B-22 guard 6 states the corpus path's sequence (delete every reference, republish, one non-subsumed sentinel per listed-but-unresolved ID; S-422(c)) and the sentinel rule: it holds the ID's indexed revision and digest when it has an index checkpoint, else 0 and empty, so a same-digest readmission is a no-op (S-448); Rust matches Swift; no API change. 9.0.0: MAJOR. Rust BM25 and inverted-index reads report failed loads, as Swift throws: `bm25_top_k_by_source{,_within}` return `CorpusKitResult`; `InvertedIndexStore` `build_index`/`top_k`/`top_k_within`/`document_count` return `StorageResult`; `try_top_k_within` removed. 8.0.0: MAJOR. BundleStore chunks schema version 5 (S-303 under R-322); stored CorpusKit 1-4 refused at open; backfill derivation added. 7.0.4: PATCH. No behaviour text change; version follows the INTERFACE under VERSIONING.md § 5 rule 6. 7.0.3: PATCH. Rust counts path matches Swift on the three B-22 findings; no API change. 7.0.2: PATCH. Aligns the lifecycle refusal, records the R-315 erasure-fact caller contract, and updates twin test citations; no API change. 7.0.1: PATCH. R-319 retains the terminal erasure stamp refusal in 1.1 and defers the inbound clock-stamp admission bound to the 1.2 federation gate. 7.0.0: MAJOR. S-211 defines immutable erasure facts, frontier-qualified chunk identity, bounded scrubbing, and transactional sync retirement; expunge requires the caller instant and the one-argument erasure key is removed. 6.1.0: MINOR. B-14 states the attached accounting bootstrap contract for GeniusLocusKit estates (its entries are pending, not implemented) and the internal accounting foundation that exists in both ports: the single local, nonreplicated CorpusKitIngestWork declaration, the structural marker reader, the checked epoch successor and the typed ingestAccountingMaintenanceRequired guard. B-30 records the narrow late-stale attached bootstrap exception. The typed guard adds a public enum case; existing verb signatures and behaviour are unchanged. 6.0.0: MAJOR, S-187 as scoped by S-188. The chunk clock orders, pages and seeds on the full-width physical_time, logical_count and node_id columns of the standalone BundleStore chunks table (CorpusKit v3 declaration, no migration step; a store created by an earlier build of that declaration is not supported and must be rebuilt); the packed chunks.hlc is kept for de-duplication only. The seed is the largest full-width stamp, and seeding never fails. The only chunk-clock refusal is the true top, CorpusKitError.counterExhausted, passed up and never retried; Chunker.chunk and chunk throw it instead of trapping. BundleStore.insert takes now and stamps created_at with it; a document's own date never enters chunks.hlc. A permanent refusal of a queued write is replied blocked once and recorded as refused content, read through ingestRefusedContent(). Copy-and-commit is per chunk-clock allocation, not whole-batch: direct batch ingest and serial import keep earlier committed bundle and keyword-postings windows, and sharded import allocates every item's stamps before any bundle or postings write, so a stamping refusal imports nothing. S-194, S-202 and S-200 ride the same MAJOR: `CorpusContentRecord` gains a required `filedAt` (Rust `filed_at_millis`, after `text`), filled by its content source, and every vector the content engine writes (indexing, the drain, reindex, the retrain backfill and the dense float recompose) is filed at its record's date, never at a write instant; a source that cannot supply a date supplies the content's capture time, never the write instant of a reindex. The stamp takes the write instant: the content engine's enqueue label changes from `capturedAt` / `captured_at_millis` to `writeInstant` / `write_instant_millis` (the legacy Corpus queue is unchanged), and the work instant stamps write timestamps only (I-26, B-9). A standalone `CorpusDocumentStore` files a document at its `created_at` capture time (set by the first put; no schema change). The Rust drain's counts commit and young-basis settle take the batch instant, not the wall clock, with the empty-batch fallback at 0 as in Swift. The Rust counts row's `updated_at` is epoch milliseconds (`updated_at_millis`; rows in the old seconds unit are rebuildable derived state, not converted), and `recomposeDenseVector(id:)` / `recompose_dense_vector(id)` take no instant. I-2 is reworded to what the store does: chunks are append-only except the expunge scrub, which zeroes a source's chunk text (S-200). S-158: a counts restore miss on an established basis (no counts row, the invalidation sentinel, or a stale counts frame) records noCountsRow and retrains from the corpus, forced or not, before the capability probe and the fold-safe guard, and the owed check answers true for a trained slot with no counts row, before the growth gate. S-197, S-205 and S-220 (declared reads): the read-only engine registers its declarations through openExisting / open_existing in both ports, WingLexiconStore opens its own payload declaration, the import drain opens QueueKit's schema on its second connection, and the reindex latch's caller declares LocusKit's manifest and QueueKit's queue schema. The Swift physical-removal rebuild deletes bases before counts, so a failure between the two deletes never leaves a basis without its counts. 5.0.0: MAJOR, S-167. Chunker.chunk requires caller now with no default, and the public Rust chunk_with_default_hlc contract narrows to whole-sequence previews/tests in the same MAJOR. Separate internal storage-instance chunk and queue clocks apply SubstrateTypes I-28 to chunks.hlc and encode/import submissions, not the estate audit log. I-26 states chunk-only packed carry and zero clamp, plain full-width queue sends, leaf-lock discipline, deterministic serial/sharded stamps and the direct-insert, replica, simultaneous-instance and queue-reopen limits. An empty estate's chunk clock starts from the default fresh generator, so its first stamp at the clamped instant 0 has logical count 1. The engine work instant is derived from the job's submission stamp: for a non-negative captured instant it equals the captured instant while no earlier submission on the estate's queue clock carried a later instant; otherwise it is the later instant (a fresh clock starts at physical 0, so a negative captured instant yields physical 0; one opener's captures 1000 then 999 both stamp physical 1000; interleaved openers can do the same); the queue clock sends the caller instant as given, with no explicit clamp; unseeded stamping is invalidConfiguration / InvalidConfiguration. 4.1.1: documentation only, no API change. B-14 now states the isolation difference between the ports: Swift inspectRetiredLegacyCounts is a non-transactional diagnostic read, while Rust inspection and deletion both run in one Serializable transaction, and no inspection result authorizes a deletion. A repeated delete reports no observation for the removed key and still reports every other row. A malformed frame inside a BLOB is preserved, while a counts row whose key column is not TEXT or whose counts column is not a BLOB is a fatal storeUnavailable. The frozen grammar is validated against the stable v1.0.40 source at 06574f2c377ef384cf814bb99286abd70dc860cd; the earlier receipt SHA was malformed. 4.1.0: MINOR, additive. B-14 gains the owner upgrade operations for retired-key counts rows in both ports (inspectRetiredLegacyCounts / deleteRetiredLegacyCounts). Inspection writes nothing. Deletion removes only a stock random-indexing or LSA row that it positively owns and that no reference row points at, in one transaction; a retired row that a reference row still points at is reported as mixed and kept (S-150, S-155). No change to the reindex latch, the restore path or the counts codec. 4.0.5: the legacy 1.0 Corpus ingest, batch-ingest and reindex paths pass the caller's now_millis to SynapseKit unchanged, so a vector row's filed_at is the caller's exact instant, not that instant divided by 1000; no API or schema change. 4.0.4: no behaviour change; SPEC and INTERFACE move together to one version (K-552, R-2). 4.0.1: the engine-clock statements in B-7-adjacent text (Lifecycle, Determinism) name the telemetry and lease-heartbeat exemption (K-551, R-139). 4.0.0: the removal verb takes the caller's clock in both ports (K-379, R-139): Swift removeContent(id:now:) loses its Date() default and Rust remove_content(id, now_millis) replaces its SystemTime read, so the tombstone's updated_at is the caller's instant (B-7; MAJOR; R-152 item 3). 3.21.3: no content change; the version follows the INTERFACE, whose § 9 concordance row now states that rebuildAfterPhysicalRemoval is Swift-only by ruling R-71, not a gap (documentation only). 3.21.2: § 10 states that the Swift-only physical-removal rebuild is an accepted difference under R-71, and § 9.2 cites R-241 for the platform embedding providers (documentation only); the drain-progress tests progressingBatchSettles / progressing_batch_settles no longer depend on wall-clock timing, and the Swift late-busy test takes its progress mark per busy pass, as the Rust twin does (test-only, both ports); no production code or API change. 3.21.1: § 6 names the empty-model-list case of invalidConfiguration; the legacy Corpus init throws it for an empty model list where it threw storeUnavailable (K-283, corpus-init-error-category); both ports, no signature change. 3.21.0: § 6 states the kit-wide rule for unclassified lower-kit errors (R-220), with each port's own reporting; the B-31 drain note cites it (documentation only, no code or API change). 3.20.0: the encode drain barrier (awaitIngestDrain / await_ingest_drain_within) restarts its wait on per-job and per-phase progress after the most recent busy-failed pass, not only on a new low in the queue's outstanding count, and reports a window with no progress as drainTimeout (a new error case; B-31); both ports. 3.19.4: the child-death clear names the mootai child (documentation only, no API change). 3.19.3: the compiled-cache text no longer describes an inline host (documentation only, no API change). 3.19.2: the three citations of the R-71 shared-families ruling read 'ruling R-71 (shared families)' (documentation only, no API change). 3.19.1: PersistenceKit 7.5.0 creates the release-sweep partial index idx_corpus_index_state_shared_rows_retained after the migration ladder, so a v1 estate opens on PostgreSQL as well as SQLite (comments only, no API change); both ports. 3.19.0: the reconcile release sweep reads its tombstones through the partial index idx_corpus_index_state_shared_rows_retained, created idempotently on open with no schema version change (I-25); both ports. 3.18.0: a CorpusContentID whose index-state row carries the removed bit is never returned by recall, the keyword reads or the float-lane nearest and farthest reads, in any representation family (I-25); a shared family's rows stay while another consumer claims it, the reconcile release sweep deletes them after the claim is released, and destroy keeps retained tombstones; both ports. 2.8.0: LSA retraining is document- and sweep-bounded, cooperatively cancellable, and publishes only completed replacement bases. 2.26.0: the BasisStore v3 to v4 migration carries each row's part_index, so a fielded estate holding a multi-part basis under the 3-column key upgrades instead of failing on the new key; both ports. 2.27.0: the dense back-fill takes the query embedding the recall already made (embedQueryPerSignal, floatSimilarityPerSignal(queryVectors:contentIDs:metric:)) and reads each signal's stored payloads in one batched SynapseKit call; the nearest lane accepts the same embeddings. 2.29.0: the inverted index cursor is logarithmic per step (binary-searched block lookup from a forward-moving block index, galloping seek), result-identical, both ports. 2.30.0: WAND and BMW keep the cursor order incrementally (a moved cursor is re-inserted by binary search) instead of re-sorting every step. 2.31.0: the index numbers its items by dense ordinals in item-id order and the query path compares ordinals, not item-id strings. 2.35.0: the encoder factories and seams load on a requested compute unit (neural-engine by default) and fall back neural-engine, gpu, cpu with a report; the Rust ONNX providers start at the requested unit and candle reports its CPU fallback. 2.44.0: B-27, every keyword writer (per-record, encode drain, bulk reindex, keyword-only reindex) tokenises the record text plus its ssc_facts supplement, and reindexKeywords / reindex_keywords rebuilds only the keyword documents; both ports. 2.45.0: B-16c, the scoped dense reads (within:) rank only a scope's rows before the top-k cut; both ports. 2.45.1: combines two development lines (both changelogs kept)."
spec_type: kit
authors: MOOTx01 maintainers
relates_to:
  - docs/reference/CORPUSKIT_INTERFACE.md
  - docs/reference/SYNAPSEKIT_SPEC.md
  - docs/reference/PERSISTENCEKIT_SPEC.md
  - docs/reference/CONVERGENCEKIT_SPEC.md
  - docs/reference/ENGRAMLIB_SPEC.md
  - docs/reference/EIDETICLIB_SPEC.md
  - docs/reference/INTELLECTUSLIB_SPEC.md
  - docs/reference/SUBSTRATELIB_SPEC.md
  - docs/reference/GENIUSLOCUS_ARCHITECTURE_SPEC.md
  - docs/engineering/SYSTEM_ENGINEERING_REFERENCE.md#53-embedding-provider-seam
---

# CorpusKit Specification

## Room topic generations

`RoomTopicStore` builds one `nmf-v1/<room UUID>` space per room from the admitted
Normal/Elevated source cohort. It uses the existing NMF kernel and stores its
basis plus room/chest kind-3 vectors in a shadow generation. Publication follows
cohort and cancellation rechecks; failures abandon the shadow, and a build
resumes or abandons the building shadow an unfinished build of the same room
left (B-30). No per-source
NMF vector family is added. Minimum population is three sources; document,
matrix-cell, rank and iteration bounds are explicit.

Reads check every member's chest, source revision, content digest, state and
sensitivity against the current cohort. Any changed or missing member makes the
old basis unavailable. A member removed from the room, a member whose chest,
state or tier changed, and a stored member with no state or tier all count as
changed or missing, so the room's basis rebuilds. A live room member the basis
does not hold yet (an add) is neither: the basis stays readable while the adds
number less than a tenth of its members, and the room rebuilds at a tenth or
more. Authorized member filtering precedes returned chest
evidence. A generation change during a read is an error. Query terms fold into
the room's topic space and rank chests with useful labels and source IDs.
Sibling rooms have independent spaces. These aggregate factors remain local;
this contract does not add a sync manifest or change default recall.

GLK supplies the room duty and opt-in Q06 reader.

## Wing PPMI lexicon

`PPMI` consumes directed source/context pair counts. For positive pair count
`c(i,j)`, source marginal `r(i)`, context marginal `q(j)`, smoothing `alpha`
and `Z = sum_j q(j)^alpha`, the score is
`max(0, log2(c(i,j)) + log2(Z) - log2(r(i)) - alpha * log2(q(j)))`.
Zero-count pairs do not produce neighbors; zero marginals are omitted. The
kernel is sparse, keeps at most 32 neighbors per source, orders ties by term ID,
and spends two work units per distinct directed pair. If the work limit is too
small, it returns an incomplete result with no partial neighbors. Payload scores
are encoded as nonnegative millibits in Int16 using half-away-from-zero rounding
and saturation at 32767.

`WingLexiconStore` uses model ID `ppmi-v1/<lowercase wing UUID>` and the existing
provider count/reference/checkpoint stores, plus the `corpus_wing_lexicon_payload`
table. GeniusLocusKit creates the payload table; each store registers its payload
declaration on its own storage instance through `openExisting` / `open_existing`
before its first payload read or write, and reports an absent or incomplete
payload table as the typed `unavailable` error (S-220). A successful registration
is remembered for the store instance and later payload reads and writes skip the
open; concurrent first callers may each run it, and the open is idempotent.
Source revision and digest identify each contribution. Repeating the same
source version does not count it twice; a rewrite replaces the prior contribution
or marks the wing dirty; deletion invalidates potentially contaminated data.
Dirty or stale generations are unavailable until a complete rebuild publishes a
replacement. The build is bounded by document and PPMI work limits and only
publishes after the caller confirms the captured cohort remains current.

A canonical source transaction folds its changes to a wing with
`foldMutations` / `fold_mutations(wingID, changes, now, into rows)` on the
writer's own rows (no nested transaction). The counts row is read and decoded
once and the batch's references (each change's source id and current document
id) are read in `IN` chunks of 500 ids into memory. Changes then apply in order
with the single-change rules: a change whose current document already matches
its reference is skipped and writes nothing; old pairs are subtracted only when
the stored reference matches the previous document; new pairs are added when
the change can fold; a failed or work-limited change restores that change's
starting pairs and count and records `revisedSource` / `workLimit`, which every
later change sees and so does not fold. Each change updates the in-memory
references, so a source written twice behaves as two single changes. The batch
then writes once: dirty, the last reason, membership revision `pending:` plus
the source id of the last change that was not skipped; every touched reference
deleted and the folded ones upserted with `now`; the checkpoint encoded and
saved once. A batch where every change is skipped writes nothing. A single change
is a batch of one.

The checkpoint blob is canonical JSON in both ports: keys sorted by UTF-8 bytes
(field keys and pair terms), absent optionals omitted, slashes unescaped. Field
names and values are unchanged and both decoders accept any key order and a null
or absent optional, so stored blobs need no migration. The shared vector
`Tests/Conformance/wing_lexicon_fold_v1.json` pins the bytes for both ports.

A document is admitted when its id and digest are non-empty, its state (the
low six bits of `rawState`) is 0…3 and its sensitivity is 0 or 16, in both ports.

GLK admits at least three distinct Normal/Elevated active sources for a wing;
state codes outside 0…3, other sensitivity values, tombstones and unresolved
membership are excluded. It revalidates that cohort before selected reads.
Query-time expansion is opt-in, bounded by term count and UTF-8 bytes, and
defaults to zero additions. The expanded recall entry point preserves the
caller's filter, scope, origin, scoring, limits and other request fields. This
packet does not change the ordinary recall default.

## Container centroid fold

`ContainerCentroidFold` / `ContainerCentroidFold` reuses stored Arctic span
vectors in one encoder model and serving generation. Every admitted span adds
once to the sum and span count. The parent mean divides the sum of child sums
by the sum of child span counts; it does not average unequal child means.
The publication floor counts at least three distinct admitted sources,
independently of span count. Mixed model IDs, generations, dimensions or
nonfinite coefficients are rejected. GLK owns source admission, cohort
checkpoints and affected-container rebuilds; CorpusKit does not copy canonical
source content.

`IncrementalCentroid` is the running form: sum, span count, member count and an
order-independent member digest (`SourceSetDigest` over `"<sourceID>:<revision>"`),
never the members themselves. The caller stores each member's `Contribution` in its
own keyed row and hands it back to remove the member, so folding a batch costs the
batch whatever the container holds. A removal subtracts only an input proven equal
to what was added (same span count and value revision); otherwise the state is
marked `needsRebuild` and is not publishable. The revision of a state depends only
on its members, never on the order they were folded, and is identical in both
ports (shared vector `source_set_digest_vectors.json`).

## Wing LSA generations

`ScopedLSAIndex` / `ScopedLsaIndex` trains each admitted wing independently under
`lsa-v1/<lowercase wing UUID>`, model version `1.1.0`. Unscoped `lsa-v1` remains
the legacy estate provider; its basis is never relabeled as a wing basis. The
caller supplies canonical source ID, revision, digest and effective dense text,
and owns membership, sensitivity and current-state admission. No source copy or
new schema is introduced.

Builds sort the cohort by source ID, enforce the requested document bound and
revalidate the captured cohort before training, after factorization and before
publication. The full document-by-term matrix is bounded at 2,000,000 cells in
both ports (`ScopedLSAIndex.maxCells` / `SCOPED_LSA_MAX_CELLS`, 8 MB of float32):
a cohort whose documents times keyword vocabulary exceeds it is refused with
reason `full_vocabulary_matrix_budget`, never thinned by dropping rare terms. A
changed/cancelled or over-budget build does not publish a new serving
generation. Swift also checks cancellation after awaited revalidation.
Existing SVD, basis, counts, source-reference, coverage and vector stores are
reused. Basis/count/reference/coverage keys include the vector storage epoch
(`lsa-v1/<wing>@<epoch>`), so an unfinished shadow build leaves the prior basis
and its serving vectors paired. Only the selected wing's partition is replaced.
A build resumes or abandons the building shadow an unfinished build of the same
wing left, and `reclaimEstateLSA` does the same for `lsa-v1` (B-30).
The report distinguishes requested/covered documents, old/new basis digests,
completion and reason; degenerate documents may leave covered below requested.

A query reconstructs the basis for the selected serving epoch. Current source
revision/digest, coverage and optional admitted IDs must match before nearest
selection. A missing published basis returns no read; a serving-epoch change or
mismatched returned vector epoch fails the read. Results carry the exact scoped
model ID, basis digest, effective dimensions and vector matches. The basis digest
is not the numeric vector epoch. GLK fuses independent wing ranks, never their
coordinates. This path does not change the RI default or sync aggregate state.

## RI profiles and stored-space identity

`RandomIndexingProvider` can select the three RI representations. Model IDs,
training dimensions, persisted provider state and vector encoding agree for each
profile. FP32/2048 remains the default and alternatives require explicit selection.
Selected numeric reads use the matching profile, current generation and source
admission; a binary projection under the same provider cannot enter numeric ranking.

`storedSignalSpace` describes a real stored RI generation without embedding text.
It returns a value only for a recognized profile, a nonempty basis digest, at least
one indexed source and full durable coverage of indexed sources. It rechecks the
generation before returning. Metadata contains model ID, basis digest,
representation, dimensions and preparation ID `corpus-effective-dense-text-v1`.
A missing or incomplete generation returns no space.


The default distributional provider is random indexing. References below
to other record-vector families describe optional provider contracts.
They do not define the current recall ensemble. See
[the retirement ledger](../decisions/DECISION_RETIRED_TECHNIQUES_LEDGER.md).


## § 1: What this package is

CorpusKit is a standalone-capable retrieval-augmented-generation database and
the RAG indexing engine used by GeniusLocusKit. It builds BM25 and model-tagged
vector retrieval state over a `CorpusContentSource`, fuses the available lanes,
and returns the canonical identity supplied by that source. It also defines the
`Tokenizer` protocol used by its concrete embedding providers, which conform to
SynapseKit's `EmbeddingProvider`. Both ports ship the Random Indexing and LSA
distributional providers and the MiniLM text provider; Swift adds the Apple
NaturalLanguage providers behind the `AppleEncoders` package trait, and Rust adds
its analogue of them, the ONNX all-MiniLM-L6-v2 provider, behind the providers
crate's `onnx` feature (§ 9.2). The MPNet and
EmbeddingGemma providers specified in § 9.2 and C-8b are not implemented in
either port. The providers ship in a separate `CorpusKitProviders` target
(`corpus-kit-providers` crate) so the core kit pulls in no model weights. The
default ensemble (`CorpusEnsemble.defaultEnsemble()` / `default_ensemble()`) is
Random Indexing alone in both ports.

The Swift package has three library products: `CorpusKit`, `CorpusKitProviders`
and `CorpusKitWholeRecordDense`. The third carries the whole-record float read
surface (`FloatLaneOutcome` and the float-lane extensions of `Corpus` and
`CorpusContentEngine`); it is a product a consumer opts into by depending on it,
not a package trait. Rust compiles the same surface into `corpus-kit`
unconditionally. The Swift package traits are `StandalonePassages` and
`AppleEncoders`; the Rust core crate's features are `standalone-passages`,
`test-seams` and `canonical-test-seams`, and the providers crate's are `onnx`
and `test-seams`.

CorpusKit has two operating modes over the same indexing and retrieval engine:

- **Standalone:** CorpusKit supplies a `CorpusContentStore`, owns canonical
  corpus documents, and may optionally create token-budgeted passage index
  units. This is a complete independently usable RAG database.
- **Composed:** GeniusLocusKit injects a LocusKit-backed content source.
  LocusKit's GLK Drawer is the one canonical content object; CorpusKit stores
  only derived indexes, provider state, revision/digest checkpoints, and
  optional match evidence keyed by the GLK Drawer ID.

CorpusKit never imports LocusKit. The adapter lives in GeniusLocusKit, preserving
both kits' standalone use and the bottom-up dependency graph. SynapseKit remains
the owner of embeddings, ANN search, and model tagging.

This 1.1 target contract supersedes the 1.0 assumption that every Corpus must
own a copied `chunks.text` corpus. Unless a clause below explicitly says
otherwise, a reference to `Chunk`, `Chunker`, `ScoredChunk`, or `BundleStore`
describes the standalone optional-passage compatibility surface only. None of
those types defines content identity in a GeniusLocusKit composition.

## § 2: Scope

This specification defines:

- The content-source contract and canonical `CorpusContentID` identity.
- Standalone document ownership through `CorpusContentStore`.
- Whole-content indexing, which is mandatory in GeniusLocusKit and the default
  standalone policy.
- Optional standalone passage indexing with a developer-selected token window
  and overlap and revision-bound offsets; passage text is never copied into
  passage rows. Swift selects it with the `StandalonePassages` package trait;
  Rust selects it with the `standalone-passages` crate feature.
- The BM25 inverted index and its scoring contract.
- Hybrid recall: candidate-window fan-out, Reciprocal Rank Fusion of
  vector and keyword hits, deterministic ranking, and aggregation to canonical
  content identity.
- The `Tokenizer` protocol, the concrete embedding providers (which
  conform to SynapseKit's `EmbeddingProvider`), and the
  model-tagging discipline that forbids cross-model comparison.
- Standalone content synchronization and composed-mode derived-index
  invalidation.
- The 1.0-to-1.1 migration contract for chunk-backed GLK databases.

This specification does NOT define:

- API signatures: those live in `CORPUSKIT_INTERFACE.md`.
- Embedding storage, the ANN/HNSW index, or `VectorStore.findNearest`
  ordering: those are SynapseKit's (`SYNAPSEKIT_SPEC.md`).
- The `Storage` row-store backend, schema declaration semantics, or
  append-only trigger mechanics: those are PersistenceKit's
  (`PERSISTENCEKIT_SPEC.md`).
- CloudKit zone mechanics or conflict-policy execution: those are
  ConvergenceKit's (`CONVERGENCEKIT_SPEC.md`).
- KG facts, audit trail, tunnels, diary: those are LocusKit's
  (`LOCUSKIT_SPEC.md`).
- GLK Drawer storage or lifecycle: GeniusLocusKit supplies an adapter over
  LocusKit rather than moving that ownership into CorpusKit.

## § 3: Position in the kit family

```
SubstrateLib (HLC, FloatSimHash)   EngramLib (Engram)
        ▲                                ▲
        └───────────────┬────────────────┘
                        │
PersistenceKit ── CorpusKit ── SynapseKit ── ConvergenceKit
   (Storage)        │  ▲          (VectorStore)   (SyncManifest)
                    │  └── CorpusKitProviders (RI, LSA, MiniLM, encoders)
                    ▼
              GeniusLocusKit / NeuronKit (composition)
```

**Depends on:** SubstrateLib (HLC, `FloatSimHash` projection),
SubstrateTypes, SubstrateKernel (the canonical scalar float-vector ops),
SubstrateML (Swift core; the Rust core crate does not depend on `substrate-ml`),
EngramLib (the `Engram` type), EideticLib (sentence segmentation via
`EideticLib.sentences`), IntellectusLib (self-report telemetry, § 8),
PersistenceKit (the `Storage`
backend and schema declaration; the in-memory backend backs the ingest
queue), ConvergenceKit (the `SyncManifest` type), SynapseKit
(`VectorStore` for the kNN pass), **QueueKit** (the per-corpus ingest
queue: see § 11), and, in Swift, MootProductIdentity and swift-crypto (the
Rust core crate `corpus-kit` depends on neither). The
`CorpusKitProviders` target (Rust crate `corpus-kit-providers`) additionally
depends on the core `CorpusKit` target, ModelRuntimeKit and
MootProductIdentity; in Rust the providers crate is the only CorpusKit crate
that depends on `moot-product-identity`. QueueKit is a low-level primitive
(SubstrateTypes + PersistenceKit); CorpusKit → QueueKit is
downstream→upstream, no inversion.

**Consumed by:** the composition layer (GeniusLocusKit) and the
reasoning layer (NeuronKit), which build higher-level recall pipelines
on top of `HybridRecall`. No other kit consumes CorpusKit's types at
the source level today (see INTERFACE § 2 final note).

## § 4: Invariants

**I-1 (standalone 1.0 chunk identity):** a `Chunk.id` is the RFC 4122 v5
UUID derived from `(sourceID, startOffset, text)` under the fixed
CorpusKit namespace `d6f3a1b2-7c84-4e5f-9a0b-1c2d3e4f5061`. Identical
content yields an identical id; the namespace MUST NOT change, since
changing it re-keys every chunk fleet-wide and breaks the vector join. Under a held erasure frontier the name gains a fourth field (S-249; § 13.7); a source with no held erasure keeps the three-field name.

**I-2 (standalone 1.0 chunk immutability, S-200):** a chunk is never edited or deleted in
place, with one permitted change. The chunks table is declared `appendOnly: false` in Swift
and is not declared append-only in Rust, so it carries no PersistenceKit append-only trigger.
The only update is the erasure scrub, which has one form, the stamp-bounded
`scrubText(sourceID:coveredBy:)` / `scrub_covered(source_id, erasure)` (§ 13.2), run by `Corpus.expunge` (the hard-delete destruction contract, B-15), by
the inbound sync seam on receipt of an erasure record (§ 13), and by ingest's canonical admission
when the source holds an erasure frontier (§ 13.2). The scrub sets the verbatim `text`
of every covered chunk to `""` and its `content_hash` to NULL (S-218 item 5, amending S-200: a
raw hash of destroyed text is a reversible fingerprint), then recomputes the source's Merkle root
(I-13). No `BundleStore` path updates another column or deletes a row. The guard is the
`BundleStore` surface, not a substrate trigger, because the scrub must update. The full-width HLC
columns (`physical_time`, `logical_count`, `node_id`; I-26) and the packed `hlc` are written at
insert only. No remote update of a chunk is ever admitted: a chunk received by sync is written
once and never changed by a later sync write (I-3, § 13).

**I-3 (standalone 1.0 idempotent ingestion):** inserting a chunk whose id is already
stored is a no-op (first write wins). Combined with I-1 this makes
re-ingestion and cross-device duplicate arrival idempotent. The same rule holds
at the inbound sync seam (`CorpusInboundSyncStorage`, § 13): a sync-tagged
`chunks` insert or upsert for an id already held changes no column, whichever
of the two the sync engine calls (S-217 defence in depth). This also absorbs the
`{id}`-only update a remote local scrub ships, so a scrubbed chunk never gets
its text back from sync.

**I-4 (no cross-model comparison):** every Engram is tagged with the
`modelID` (and `modelVersion`) of the provider that produced it.
Retrieval filters the kNN pass to a single `modelID`, so engrams from
different models are never compared. Model identity is part of the
stored bundle, not just the inference call.

**I-5 (standalone 1.0 chunk-vector join):** a compatibility chunk is joined
to its stored vector by `chunk.id.uuidString == storedVector.itemID` under the
same `modelID`. This convention is not used in GLK, where the vector item ID is
the canonical Drawer ID directly.

**I-6 (standalone 1.0 verbatim chunk text):** the compatibility store keeps chunk text exactly as
chunked, it does not normalize, lowercase, or trim. Normalization is a
tokenizer concern applied at index/query time, not at storage time.

**I-7 (cross-port parity):** the Swift and Rust ports produce
byte-identical canonical results, BM25 rankings, and RRF fusion for every
shared test vector. The standalone compatibility suite additionally gates chunk
ids and boundaries. Canonical keyword tokens lowercase the whole string and
fold Greek final sigma U+03C2 to U+03C3 before boundary splitting, preventing
platform Unicode engines from producing different training bytes. Neither port
leads.

**I-8 (provider separation):** the core `CorpusKit` target ships only
the `Tokenizer` protocol; the `EmbeddingProvider` protocol is
SynapseKit's, consumed directly by `CorpusKitProviders`' concrete
providers. Concrete providers and
their tokenizers live in `CorpusKitProviders`, so a consumer that
needs only bundle storage and BM25 pulls in no model-runtime code.

**I-9 (one basis per provider key):** the `corpus_provider_basis` table
holds at most ONE persisted basis row per `(model_id, model_version)`.
A retrain UPSERTs the row in place: the basis is never duplicated and
never orphaned. The table is owned by CorpusKit core (`BasisStore`),
never imports `CorpusKitProviders`, and stores `trained_at` as TEXT
ISO8601 (never REAL) with NO Bool columns (schema invariant). Decoders
are primitive-tolerant: `trained_at` is read as `Timestamp` on a
migrate-aware connection and as ISO8601 `Text` on a fresh connection, so
a persisted basis survives reopen on both ports (the same read-back
discipline as I-2's chunk decode).

**I-10 (standalone 1.0 `ext` compatibility):** both legacy persistent entity tables
carry one nullable `.json` column named `ext`, `chunks` at BundleStore schema
v5 and `corpus_provider_basis` at BasisStore ("CorpusKitBasis") schema v2. On
`chunks` it is distinct from the existing per-chunk `metadata` column. In 1.0
`ext` is inert: written NULL / omitted on insert/upsert and never read; it
carries no behavior. Provisioned during the 1.0.0 free-migration window. See
the forward-compatible ext-slot contract.

**I-11 (standalone 1.0 hash-on-write):** every compatibility chunk insert computes a
`content_hash` via `MerkleHash.leaf` (SubstrateLib) and stores it in the
nullable `content_hash` BLOB column added in schema v3. The hash is computed
by the `HashingRowStore` decorator wrapping the `RowStore` and fed by a
`ContentHashProvider` callback specific to CorpusKit (text content hashed).
The `content_hash` column is nullable to tolerate rows written before v3;
new local inserts always populate it. It is also NULL on a scrubbed row (I-2),
including a chunk the inbound sync seam stores scrubbed because an erasure
covers it (§ 13).

**I-12 (standalone 1.0 as-of reads):** all six `BundleStore` query
methods (`get`, `getMany`, `chunksForSource`, `count`, `allChunks`, and
the internal `affectedSourceIDs`) accept an `AsOfCoordinate` parameter
(`.present` or `.asOf(HLC)`). In the current implementation, only methods
backed by `RowStore.query` forward the coordinate; `count` accepts the
parameter for API parity but does not filter temporally (PersistenceKit's
`RowStore.count` has no as-of variant).

**I-13 (standalone 1.0 content root):** the `corpus_metadata` table (added in
BundleStore schema v3) stores one row per source_id with its Merkle root.
After each insert batch, `BundleStore` recomputes the Merkle root for each
affected source by hashing all chunk `content_hash` values for that source
via `MerkleHash.interior`. The `corpusMerkleRoot(for:)` query returns the
per-corpus root (or `MerkleRoot.empty` if no chunks exist for that source).
The `globalCorpusMerkleRoot()` query computes the interior hash over all
per-corpus roots, enabling an estate-level integrity check across all
corpora. The rollup and the open-time recompute skip scrubbed rows
(`content_hash` NULL and `text` `""`, I-2); a pre-v3 row (`content_hash` NULL,
non-empty text) keeps its on-demand leaf. When no unscrubbed row remains for a
source, its `corpus_metadata.merkle_root` is NULL and `corpusMerkleRoot(for:)` /
`corpus_merkle_root` report `MerkleRoot.empty`: a fully erased source has no
root on every device and after every reopen, and a source re-ingested after its
erasure has the root of its new chunks only (S-218 item 5).

**I-15 (standalone 1.0 removed-source persistence):** `RemovedSourceStore` records the set of
source IDs whose recall has been suppressed by `Corpus.remove` or
`Corpus.expunge`. Because `BundleStore.chunks` is append-only (I-2), every
path that rebuilds from chunks (reindex, and the training reads at ingest) filters them
through `removedIDs()` to exclude suppressed sources. The keyword index needs no filter:
`Corpus.remove` and `Corpus.expunge` delete the source's chunk postings through its
`InvertedIndexStore`, so the index's builds from the `iix_*` tables (the cold build and the
rebuild duty's aside build, I-23a) never read a removed source. A source exits the removed
set when it is re-ingested: `Corpus.ingest` calls `clearRemoved` before writing
new chunks so a subsequent reindex includes the source again. The table is
wiped by `destroyRecallIndex` so no orphaned removal records survive (I-9
analogue for the removed-sources table). Schema: kit-ID "CorpusKitRemovedSources"
v1, `removed_sources(source_id TEXT PK, removed_at TEXT ISO8601)`; no Bool
columns, dates TEXT ISO8601. `removed_sources` is local recall state: it is not
in the sync manifest, it means hidden rather than erased, and its rows are
deleted on re-ingest and by `destroyRecallIndex`, so it is not the erasure
record. The replicated erasure fact is the separate `corpus_erasures` table
(§ 13, S-218 item 1). `Corpus.expunge` stamps `removed_at` with its caller's
`now`; `Corpus.remove` still reads the wall clock for it, an open finding that
this contract records and does not change.

**I-14 (deferred provider contract):** the earlier platform embedding
providers are outside the default build. Their disposition is recorded in
[the retirement ledger](../decisions/DECISION_RETIRED_TECHNIQUES_LEDGER.md).
Current span-encoder activation follows the encoder registry contract.

**I-16 (canonical content identity):** every indexed record has one
`CorpusContentID` and a filed date (`filedAt`, B-9) supplied by its content source. BM25 postings, CorpusKit vector
rows, provider state, invalidation checkpoints, fused results, and deletion
operations resolve to that identity. A derived passage identifier may address an
internal index unit but MUST NOT become the public result identity.

**I-17 (single content owner in composed mode):** when CorpusKit is composed by
GeniusLocusKit, LocusKit owns the canonical GLK Drawer content and identity.
CorpusKit reads that content through an injected `CorpusContentSource`, never
persists copied Drawer text, and never imports LocusKit. The adapter that bridges
the two kits is owned by GeniusLocusKit.

**I-18 (chunking dark in GLK):** a GeniusLocusKit-composed Corpus always uses
whole-content indexing. GLK/MOOTx01 enables neither the Swift
`StandalonePassages` trait nor the Rust `standalone-passages` feature, so the
passage-policy enum case, segmenter, policy authority, passage identities,
passage table, overlap logic, and passage-text storage are absent from that
build. One active GLK Drawer produces one BM25 document identity and one logical
provider result identity per model.

**I-19 (standalone passage containment):** standalone CorpusKit may enable
passage indexing only as an explicit `IndexUnitPolicy`. The developer selects a
positive token window and an overlap in `[0, window)`. Boundaries use the
versioned `corpus-alphanumeric-v1` tokenizer so Swift and Rust produce identical
UTF-8 ranges. Persisted passage state contains the canonical content ID, content
revision/digest, policy fingerprint, and range only; the text remains owned by
the standalone document store. Public recall aggregates passage scores to
`CorpusContentID` and may attach the best range as evidence.

**I-19a (per-database passage authority):** each standalone database persists
exactly one policy fingerprint containing policy version, tokenizer identity,
window, and overlap. Reopening with the same policy is idempotent. Reopening
with a different policy is rejected until the caller explicitly rebuilds the
derived generation. An older unbound database with existing derived rows cannot
silently enable passages; it must first bind whole-content or be rebuilt.

**I-20 (derived-state migration):** the 1.1 migration from a chunk-backed GLK
database preserves Drawers, audit history, lineage, tunnels, facts, and unrelated
Drawer-keyed vectors. It retires the GLK `chunks`/`corpus_metadata` content
projection and every chunk-keyed CorpusKit BM25/vector/provider artifact, then
rebuilds CorpusKit state from active Drawers under Drawer IDs. CorpusKit remains
dark until verification succeeds. Migration failure never damages canonical
Drawer content and is resumable through PersistenceKit's ordered migration
mechanism.

**I-20a (an open never migrates):** in both ports, every CorpusKit open (the estate open, the standalone and
store-level opens, and the content engine) does one of three things. It creates the current layout on a fresh
store (ledger 0). It opens a store already at the current layout. It refuses an older store with the existing
`StoreUnavailable` error, whose text names `mootx01 upgrade`, and leaves the store unchanged. An open runs no
migration step. CorpusKit has one public migrate entry in each port, made of the steps the opens ran in line.
`mootx01 upgrade` is its only caller. Serve, reindex, drain, dream and GeniusLocusKit's wire and provision paths
open through the refusing open.

**I-21 (current-runtime provider reconciliation):** provider additions and
removals are normal CorpusKit lifecycle changes, not historical schema
migrations. On open, CorpusKit compares the configured `(modelID,
modelVersion)` generations with a singleton durable attestation. On a changed
configuration the open selectively releases retired representation claims and deletes only
their unowned vectors/basis/counts/coverage (owed cleanup, which an open may write), then enqueues the
provider train duty. The open trains and backfills nothing. The duty takes the keyed shape of the BM25 rebuild
duty: its own `corpus-provider-train` stream and one fixed job ID per configuration fingerprint, so a job
already pending for that configuration is not queued again. The duty trains and backfills the added slots and
writes the attestation last, when its work commits; its public runner is `CorpusContentEngine.runProviderTrainDuty(now:)` /
`run_provider_train_duty(now_millis)`, which the drain that owns the estate calls (GeniusLocusKit's, and
`mootx01 upgrade --offline` and the slow drain run it to completion). Whether the duty is owed is read through
`CorpusContentEngine.providerTrainOwed()` / `provider_train_owed()`: true while a `corpus-provider-train` job, for
any configuration fingerprint, is pending or claimed on the engine's queue. The read claims nothing and reads the
queue only, never the attestation, so it answers what the runner would find. A failed queue read is the store's
error, never "nothing owed". The engine's queue is always QueueKit's PersistenceKit backend, the only backend whose
live-job list answers; QueueKit's empty list on any other backend means "cannot list", so the read never runs over
one (ADR 0312). The owning drain calls the runner whenever the read is true, not only after a completed
reindex, so a configuration change that only removes providers still reaches its attestation (ADR 0311). Until the attestation is written, an
open repeats only the comparison, the idempotent release and the keyed enqueue. An equal attestation is an O(1)
open path; a crash before the final write leaves the job queued and the next run replays it. Status: built in
CorpusKit's Wave A member, not yet on develop; GeniusLocusKit's drain wiring of the runner rides its own Wave A
member. The owed read is not built yet: CorpusKit adds it in its Wave A re-anchor, and GeniusLocusKit's drain calls
it once it is there. The lanes the
engine claims per slot are `claimedLanes` / `CLAIMED_LANES`: lane 0 (the
engram row) and lane 1 (the whole-record float row), in every build of both
ports (there is no build switch for the float lane); in attached mode a
non-default slot claims no lane 0 (its lane 1 follows the rule below), because the engine writes binary rows for
the default slot alone. The GeniusLocusKit 1.6→1.7
capsule releases a populated estate's lane-1 claim with its float rows
(GENIUSLOCUSKIT_SPEC I-26), and the default build's reconcile never
re-creates it: `reconcileConfiguredProviders(now:)` /
`reconcile_configured_providers` desires a slot's lane-1 claim only while the
engine holds it or the slot's model has no `corpus_provider_coverage` row yet,
so a provider new to the estate gains lane 1 and a claim the capsule released
stays released. Every engine writer follows that rule (`desiredClaims` /
`desired_claim_keys`), taken before the writer's first coverage write. The
indexing writers (the index, drain and prepare paths through
`registerDesiredClaims` / `register_desired_claims`, which `registerClaims(now:)` /
`register_claims` also calls, and the public `backfillProviderCoverage` /
`backfill_provider_coverage`) register exactly the desired set and release
nothing. The engine writes a slot's `vector_index` 1 float row (index, drain,
prepare, backfill, reconcile's backfill, and `recomposeDenseVector(id:)` /
`recompose_dense_vector`) only while that slot's desired set holds lane 1. A
released estate's ingest therefore neither re-claims lane 1 nor writes a kind-1
row, and a provider new to the estate gains lane 1 (and lane 0 unless it is a
non-default attached slot). Lane 0 rows and claims are unchanged.

**I-22 (dataset handles are not prose):** a GLK Drawer whose content kind is
`.dataset`, including the legacy `dataset-handle` sentinel, is excluded from
CorpusKit indexing. Its backing MX-TAB table, typed row values, primary and
secondary indexes, statistics, signatures, and handle remain owned by the
dataset tier and byte-equivalent across shared-content migration. No dataset
handle receives a BM25 document or CorpusKit-provider vector.

**I-23 (keyword postings through the estate storage):** the BM25 postings
tables `iix_termfreqs` and `iix_doclens` are estate tables, written only
through the estate storage in both ports. No kit opens a second connection on
the estate database for them: a second writer is arbitrated only by SQLite's
busy timeout, and a long write slice fails another writer's transaction with
`SQLITE_BUSY`, while writers that share the storage's transaction coordinator
wait for the commit. The engine writes each `writeTransactionRecords` slice
(2,000 records) as one storage transaction carrying, in this order, the
slice's BM25 postings, vector rows, coverage rows and index-state checkpoints.
The drain flush writes a batch's postings in one keyword transaction, and
`reindexKeywords` writes one storage transaction per slice. The one remaining
second-file writer is the import's private postings shard, keyed with the
estate configuration's whole-file key and merged into the estate tables by the
storage's shard merge, which attaches it under that same key. A read-only engine is read-only by
caller contract; the store does not open a separate read-only connection. The read-only engine
(Swift `frozen: true`, Rust `open_readonly`) registers its profile, VectorStore and claims
declarations on the caller's storage instance through `openExisting` / `open_existing`, with no
DDL and no ledger write, and refuses a ledger version that does not match or an incomplete schema
(Swift rethrows the storage's error; Rust returns `StoreUnavailable`). A CorpusKit store's plain
constructor (Swift `init(storage:...)`, Rust `new`) registers nothing and relies on the composing
open (`Corpus`, the engine, `init(standaloneOn:)` / `standalone_on`) to declare its tables on the
instance; the Rust opening factories `BundleStore::open` and `InvertedIndexStore::open_for_storage`
register their own declaration. Rust has no public plain constructor for `InvertedIndexStore`: the Rust composing
opens take the store from `shared_for` (I-27), which registers nothing. See CORPUSKIT_INTERFACE § 1.1, "Declared
reads".

**I-23a (the keyword index survives writes):** a committed keyword write never drops the resident BM25 index,
in either port. The index is a built main part plus a write overlay. The overlay holds the postings of records
written since the main part was built, and a tombstone set of records removed or replaced since then. The corpus
statistics (document count, document frequency per term, total length) are counters updated at each commit, so
a query scores the main part and the overlay together under the current statistics and gets the ranking a freshly
built index would give. The overlay changes only after the write commits. A writer brackets its transaction in
a write session (CORPUSKIT_INTERFACE, `InvertedIndexStore`): the changes it returns are applied after the commit,
and an abandoned session applies nothing, so a rollback leaves no trace. A removed or replaced record's terms
stay in the main part, masked by its tombstone, until the next rebuild swap. A change the index cannot apply
(a main-part record whose prior terms are missing or do not match) drops the resident index instead and
schedules the rebuild duty (below); that is the one way a write drops it outside the ledger.
- **Scoring.** The main part stores raw term frequencies and document lengths, not impacts. Each query computes
  IDF and the length norm from the live counters with one formula (`BM25Weighting.idf` / `impact`) and quantizes
  the result with the existing quantizer. A term's bound is the quantized impact at its largest term frequency
  and the shortest document length, plus 1, so WAND, BMW and the exhaustive scan rank exactly alike. Both ports
  give bit-identical scores; the shared BM25 vectors carry the IDF bits (schema 2).

The rebuild duty builds a new main part aside and swaps it in:
- **Only the cold build is inline.** The first build after open, when no resident index has been built yet, runs on
  the query that needs it, after its reservation (below). After that no query builds. Every drop (the cannot-apply
  path, or an apply the ledger refuses) schedules the rebuild duty, and queries use the SQLite scorer (below) until
  the swap.
- **No queue, no duty: the query builds.** A `Corpus` with no queue mounted, holding no resident index (a refused
  cold build, a refused apply, or a drop awaiting rebuild), runs the cold build on each query: it asks the ledger,
  builds when granted, and otherwise answers from the SQLite scorer. A refused attempt costs only the footprint
  check (below). Once resident, no query builds; `diskBacked` never builds (below); a `Corpus` with a queue rebuilds
  only through the duty.
- **The bound.** The duty is also scheduled when the overlay's documents plus tombstones pass
  max(1024, main-part documents / 10). That is one CorpusKit constant, the same in both ports. Until the swap,
  queries answer from the old main part and the overlay.
- **Catch-up before publish.** The aside build reads the tables in one read transaction. The store keeps the
  `KeywordPostingsChange` list committed after that point, charged with the aside reservation, and replays it onto
  the aside index before publish: outside the index lock until only a small remainder is left, then that remainder
  under the lock. So publish never refuses for a write the list covers, and steady writes cannot hold the swap off.
- **Stream and gate.** The duty is a QueueKit job on its own stream, `bm25-rebuild`, on the corpus's queue
  (GENIUSLOCUSKIT_SPEC § Calm scheduling, Duties run through QueueKit). The queue's claim gate gates it
  (QUEUEKIT_SPEC B-11), and whoever builds the queue binds that gate; in moot, GeniusLocusKit binds its
  `ForegroundGate`. CorpusKit names only `QueueClaimGate`. A standalone `Corpus` passes no gate, so its drain
  claims as B-2 says. A `Corpus` with no queue mounted schedules no duty: its overlay grows, charged, until the ledger
  refuses an apply, and the next query then builds (No queue, no duty, above).
- **Give-way discards the aside.** The build checks the gate between bounded document batches. When it gives way it
  discards the aside index, releases its reservation and its job (QUEUEKIT_SPEC B-12, no checkpoint), and logs
  `gave way`. Like a root rebuild that is thrown away, this is not a pass that paid nothing, so it does not back off;
  the job runs again at the next idle start. A pass whose reservation the ledger refuses pays nothing and backs off
  (GENIUSLOCUSKIT_SPEC § Calm scheduling).

The resident index, overlay included, charges the `ResidentMemoryLedger`
(PERSISTENCEKIT_SPEC I-22a):
- **One charge.** The resident index is the main part plus the overlay, and nothing else: no second copy of the
  `iix_*` tables is held beside it, in either port. It is charged by one projected-footprint formula over its
  counts (postings, distinct terms, documents), with the same formula and the same bytes in both ports. The charge
  is reserved before a build and released on every drop, as SYNAPSEKIT_SPEC § 12 does for float indexes.
- **The counts live apart from the index.** The corpus counts (document count, total length, postings, distinct
  terms) are held apart from the resident index and survive a drop. They are updated at each commit, or computed
  once from the tables when absent, never per query. The footprint check before a build reads them, never a table
  scan, so a build the ledger refuses costs only that check.
- **A refused build builds nothing.** It caches nothing and counts a refusal. The query is then answered by a
  per-query scorer over SQLite: it reads only the query terms' postings and their documents' lengths, scores them
  with the same `BM25Weighting` and live counters through the exhaustive scan, and returns the top-k, scores and
  tie order the resident index would give. Its heap is bounded by the query. This is a cache miss, not an error.
  The refusal does not stick: the next build asks the ledger again. That is the rebuild duty's next pass, or, in a
  `Corpus` with no queue mounted, the next query.
- **An apply that would pass the charge drops the index.** Each overlay apply first grows the reservation to the
  footprint after the apply. When the ledger refuses, the apply drops the resident index and releases its charge,
  as the cannot-apply path does. The write is already committed, so nothing is lost, and queries use the SQLite
  scorer until the next build's charge succeeds. The rebuild duty reserves its aside main part before it builds;
  when that reservation is refused there is no swap that round. The aside main part and the change list replayed
  onto it are charged under a ledger key of their own, beside the live index's charge, so both are counted while
  both are in heap; at the swap the live charge takes the new footprint and the aside key is released.
- **A disk-backed hint caches nothing** (PERSISTENCEKIT_SPEC I-22), in both ports. Queries use the SQLite scorer.
  The corpus counts are kept under the hint too, updated at each commit, because the SQLite scorer scores with them.
- **Residency is reported.** `CorpusContentEngine.keywordIndexResidency` (Rust `keyword_index_residency()`) is
  `resident` or `nonResident(reason)`, where the reason is a ledger refusal, the disk-backed hint, or a drop
  waiting for its rebuild (the duty, or in a `Corpus` with no queue mounted the next query's build), so a
  non-resident index never goes unseen.

**I-24 (one VectorStore per storage instance):** every CorpusKit opener over one
storage instance holds the same VectorStore. `Corpus` (both initialisers) and
`CorpusContentEngine` resolve it through SynapseKit's shared-per-storage lookup
(Swift `VectorStore.shared(for:sidecarURL:)`, Rust `VectorStore::shared_for`),
keyed on the storage instance and not on the database path, so two Storage
objects over one file hold two stores. The store is shared with every holder of
that storage, including its deferred-index bracket: `beginDeferredIndex` (Rust
`begin_deferred_index`) is a no-op inside an active bracket, and
`publishResidentIndex` (Rust `publish_resident_index`) ends the bracket for every
holder. A vector delete or replace through any holder (`deleteVector`,
`deleteVectors`, `deleteAllVectors`, `replaceModelVectors`,
`reconcileModelVectors`, and their Rust twins) first publishes an open dirty
bracket, which ends it for every holder; a span-vector delete does not, since
span rows are not in the resident index the bracket covers. Each opener passes the default sidecar (Swift
`VectorStore.defaultSidecarURL(for:)`, Rust `VectorStore::default_sidecar_path`),
the Rust read-only open included; the one exception is the Swift frozen engine,
which passes nil. A sidecar conflict, meaning the storage
already holds a store opened with a different sidecar, is refused at open with
`invalidConfiguration` (Rust `InvalidConfiguration`) before the opener is
returned. The idempotent schema declarations have already been applied by then.
In Swift, a storage that is not a class instance is refused the same way, because
the key is the instance identity. Both ports.

**I-25 (recall tombstone filter):** Ruling R-71 (shared families) states this rule. A `CorpusContentID` whose `corpus_index_state` row carries the removed bit (bit 0) is never returned by a `CorpusContentEngine` read that ranks candidates, in either port and in every representation family. The filtered reads are `recall`; the keyword reads `bm25TopK` and `bm25TopKBySource`, with and without `within`; and the float-lane reads `floatNearestPerSignal`, `floatFarthestPerSignal` and `floatNearestPerSignalWithDiscrimination`, with and without a scope, together with `queryStoredSignal`, which runs through the same funnel. The filter runs after a lane's hits are aggregated to canonical content IDs and before RRF fusion, ranking or the cut. Each lane pass reads its tombstones in one batched query. Scoped float reads drop tombstoned IDs from the scope before they read rows, so a scope's own top-k is not short by a tombstone. A tombstone read error on the float lane is reported as that signal's `storeError`; the lane never throws.

Not filtered: `scoreSubSpans` and `floatSimilarityPerSignal` (both forms) rank only the IDs the caller names and introduce no candidate, so a caller that names a tombstoned ID is answered for that ID. The state probes `allIndexStates` and `indexCoverageAttestations` read state, not ranked results. This rule does not name the 1.0 `Corpus` compatibility verbs.

Limit honesty: each lane pass fetches k candidates (recall `max(limit * 4, 32)` per lane; keyword reads `limit * 4`; unscoped float reads `limit * 4` per signal). When fewer than `limit` live IDs remain after filtering and some lane returned a full k, the pass doubles k and runs again. Recall reruns both lanes and filters again, and the query probe is embedded once. The pass stops when `limit` live IDs are held or no lane returned a full k. The loop is deterministic and terminates because the store is finite. The counts use saturating arithmetic: `limit * 4` saturates at the port's integer maximum (Swift `Int.max`, Rust `usize::MAX`), so a huge `limit` never overflows the computation. A doubling that would overflow is refused with `storeUnavailable` ("candidate window exceeds the representable bound"); a float-lane read reports it as that signal's `storeError`.

Retention: removal deletes an ID's BM25 postings, and its vector rows in every family this engine writes except a family another consumer claims; that family's rows stay while the claim is held. A tombstone that skipped such a family carries bit 16, `shared_rows_retained`, set only together with the removed bit; bit 16 records that the release sweep still owes the delete. A re-ingest overwrites the row's bitmap and so clears bit 16 with the removed bit. On every open, `reconcileConfiguredProviders` (Rust `reconcile_configured_providers`) runs the release sweep before its early return: it deletes the vector rows of the retained tombstones by exact key in each family no longer claimed by another consumer, and clears bit 16 once no family remains shared. The removed bit stays. Decodable rows of a family another consumer still claims are not touched. An undecodable row of an item being deleted is deleted whatever its family: it serves no consumer, and a row with an unreadable `model_id` has no family to check. A corrupt `vectors` row never makes the corpus open fail, both ports; no repair rebuilds such a row, and the release sweep and the owed erasure cleanup delete it. The retired-provider delete reads the vector keys it deletes through SynapseKit's `vectorKeys` / `vector_keys` (B-5b), which skips a row with no text `item_id`. The release sweep and the owed erasure cleanup first call SynapseKit's `deleteUndecodableVectors(itemIDs:in:)` / `delete_undecodable_vectors` (B-5c) for the item ids they are about to delete, in the same transaction. Swift logs the returned count once through its OSLog logger when it is above zero; Rust logs nothing, since CorpusKit's Rust port takes no logging dependency, and the count stays the call's return value. Only then do they call `vectorPositions` / `vector_positions`, which keeps its refusal of an undecodable row. The estate-LSA reclaim asks whether any `lsa-v1` row exists at the serving generation through SynapseKit's `hasServingVectors(modelID:)` / `has_serving_vectors` (B-5d) and reads no `vectors` row directly; an undecodable serving row does not count as present, since it serves no read, and the reclaim makes that call under shadow admission. Status: the move onto `vectorKeys` is in CorpusKit's fix-forward, not yet on develop; `deleteUndecodableVectors` and `hasServingVectors` are not yet built, and CorpusKit's release sweep, owed erasure cleanup and estate-LSA reclaim still use the earlier reads. The sweep reads its tombstones through the partial index `idx_corpus_index_state_shared_rows_retained` on `corpus_index_state(content_id) WHERE (operational_bitmap & 65537) = 65537`. The index-state component declaration declares that index (PERSISTENCEKIT_SPEC, Declared indices: an open at the declared version runs no index step, and an index added later is a hop for existing stores). A fresh store gets it when the component is created. An existing store gains it through the component's 4 → 5 hop, and through the profile hops for older stamps, all run by `Corpus.migrate` in `mootx01 upgrade`. The open of a current store writes no index DDL. GeniusLocusKit never builds or recognises an index-state store by its layout: a freshly provisioned estate creates each of CorpusKit's attached components under its own kit ID through `CorpusSchemaProfile.attachedComponentDeclarations` (Rust `attached_component_declarations()`), then the tables-free attached profile (13.9). The frozen v4 layout and the list of indices added after v4 are internal to CorpusKit's ladder and are not public (ADR 0192, ADR 0299). Status: the component-by-component provision is built in CorpusKit's and GeniusLocusKit's Wave A members, not yet on develop; on develop the index-state declaration already declares the index at version 5 in both ports, and GeniusLocusKit provisions through `storage.migrate(to: CorpusSchemaProfile.attachedDeclaration)`.

Destroy: `destroyRecallIndex` (Rust `destroy_recall_index`) keeps retained tombstones. It deletes every index-state row except those carrying both the removed bit and bit 16, so a retained tombstone still filters after destroy.

Open item: GeniusLocusKit reaches the shared vector store directly through the public `sharedVectorStore` accessor, at estate wiring and in its shared-content migration. Reads taken from that store, rather than from the engine, are outside this rule and are not satisfied by it. This is an open item, not a satisfied invariant.

**I-26 (estate chunk and queue HLC sequences, S-167; full-width chunk ordering key, S-187):** every stamp in the
chunk sequence (the full-width `chunks` columns `physical_time`, `logical_count`
and `node_id`) and every submission stamp on the `encode` and
`import` queue streams comes from one generator for its sequence per estate
Storage instance. This applies SUBSTRATETYPES_SPEC I-28's total-ordering rule as
interpreted by S-167: these clocks order chunks and `queue.sqlite` submissions,
not the estate audit log. The reindex latch's separate stream is described below.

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
shared-content retirement drops it. The retirement records that layout as kit `"CorpusKit"` version 4. The `chunks` declaration with the three full-width columns is BundleStore schema version 5 in both ports, declared with one base hop `0 -> 5` and no other hop (S-303 under R-322 item 1). Version 4 is never BundleStore's: it is GeniusLocusKit's retired layout, and BundleStore never upgrades it or recreates `chunks` in it. Opening converts nothing (R-287 item 1). A stored `"CorpusKit"` ledger of 1 through 4, empty or populated, is below current, and no open runs a hop, so every CorpusKit opener (Swift `Corpus.init`; Rust `BundleStore::open`, `Corpus::open_many`, `CorpusKitSync::enable`) refuses it with CorpusKit's own `CorpusKitError.migrationRequired(stored: <stored>, required: 5)` (Rust `CorpusKitError::MigrationRequired { stored, required }`), in both ports, before any table, index or row changes, and the ledger keeps its stored version (ADR 0204, ADR 0211). A fresh store creates the declared layout and stamps 5. A version-3 standalone store reaches 5 only through `Corpus.migrate` (Swift `migrate(storage:models:now:)`, Rust `migrate(storage, models, now)`), which GeniusLocusKit's upgrade routine (`continueUpgrade`) calls during `mootx01 upgrade`: its private 3 → 5 bundle hop adds each of the three columns with `DEFAULT 0` where it is absent (it reads the table's columns first; a version-3 store written by the 6.0.0 declaration already holds them, and the hop never fails on a present column), fills them per row by the backfill derivation below at the caller's `now`, rebuilds `chunks` to the declared no-default layout, drops and recreates `idx_chunks_hlc` on its new key, and stamps 5 last, all in one transaction. The plain declaration still has no 3 → 5 hop. An open, or a plain `migrate(to:)` of the declaration, refuses a version-3 store with CorpusKit's own `CorpusKitError.migrationRequired(stored: 3, required: 5)` (Rust `CorpusKitError::MigrationRequired { stored, required }`), which names `mootx01 upgrade`, in both ports and before any table, index or row changes; GeniusLocusKit maps it, with its cause, to its own `migrationRequired` (ADR 0204). `Corpus.migrate` has no hop for versions 1 and 2 and refuses them before any write. A stored `"CorpusKit"` ledger of 4 is GeniusLocusKit's retired layout, the current state of a retired estate, which has no `chunks` table: `Corpus.migrate` reads that ledger version and leaves the store alone, with no hop, no write and no refusal, so `mootx01 upgrade` does not stop on it. Every CorpusKit opener still refuses 4 with `migrationRequired` as above (ADR 0209). `Corpus.migrate` and its hops live in CorpusKit's schema-migrations target (Swift `CorpusKitSchemaMigrations`, Rust `packages/kits/CorpusKit/rust/schema-migrations/`), which the library does not link; it is CorpusKit's public upgrade routine and takes PersistenceKit's `SchemaUpgradeAdmission` (PERSISTENCEKIT_SPEC I-7, ADR 0203). Status: on develop `Corpus.migrate` is in the library and takes no admission, and `CorpusKitError` has no `migrationRequired` case. A row whose stamp update does not change exactly one row rolls the whole hop back, and the failure is `storeUnavailable` / `StoreUnavailable` with a reason beginning `corpus migrate CorpusKit`. An empty version-3 store takes the same hop with nothing to fill (R-322 item 4). Status: on develop the 3 → 5 hop is in the library's `Corpus.migrate` in both ports (Swift `BundleStore.migrateBundle`, Rust `BundleStore::migrate_chunk_hlc`), and `mootx01 upgrade` still runs its own `corpus-chunk-hlc` step instead of calling it; that step leaves when mootx01 calls `Corpus.migrate` (`mx-corpus-migrate-in-upgrade`). Every chunk write is stamped at the write's instant: `Corpus.ingest`,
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
erasure stamp (§ 13.1, clock floor). A clock raise that lands while the chunk clock
is still unseeded is remembered as a floor (the greater of any earlier floor and the
new one), and the seed installed is the greater of the selected seed and that floor,
so a raise is never lost to a later seed (§ 13.1). The rule has two steps:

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
  local sequence's uniqueness guarantee. They are written once, through the
  inbound seam's rules (§ 13), and keep the stamps they carry.

Both ports also hold one separate internal node-1 queue generator per estate
Storage instance. `Corpus` and `CorpusContentEngine` share it on `encode`; Corpus
also uses it on `import`. Queue stamps are plain `send(now)` results: no 65535
carry and no explicit clamp at 0. A queue stamp is refused with `counterExhausted` /
`CounterExhausted` only when the queue generator is at (Int64.max, Int32.max), leaving
the queue clock unchanged; the enqueue verbs throw it to their caller and queue
nothing. The queue clock sends the caller instant as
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
`filedAt`, B-9). The per-job work instant (that job's submission physical time) dates the job's
index-state and feed-cursor checkpoints and the clearing of a removed or replaced record's
derived state, in both ports. The batch instant (the greatest submission physical time of the
claimed batch; 0 for an empty batch) dates training, claim registration, every coverage write,
the counts commit and the young-basis settle, in both ports. Claims are registered once before
per-job preparation; registration refreshes `claimed_at` even for existing claims. A Rust
mid-batch remove flushes earlier upserts' coverage at the batch instant, just like the final
flush; the remove's own derived-state clearing still takes its per-job instant. Direct-index
and reindex claim registration retain their caller's write instant. Basis rows are dated by
the training that produces them: each carries that training's instant. A reindex's or a settle's
basis rows are written later, at the publish, still with that instant.

The young-basis settle runs the reindex pass with its staged publication (B-30), in both ports, for
the slots that are young and grown only. A basis is young while its trained chunk count is below
`perDocAutoRetrainStableChunkThreshold` (50), and any growth of the indexed corpus (more indexed
content than the basis was trained on) makes a young slot grown. The settle selects those slots
before it tries the gate and again once it holds it, and retrains, shadows and publishes only the
slots the second answer names; it returns without a pass if none. A stable slot, an untrained slot
(first ingest trains it) and a young slot that has not grown keep their basis and serving
generation. Before its pass it ends the building shadows of the other trainable models (B-30); it
resumes the selected models' building shadows, retrains forced, re-embeds every indexed content ID,
publishes, and ends the shadows it did not publish. For each record the re-embed writes every slot
when the record is behind its source. For a record current with its source it skips an unselected
trained slot only if the record's coverage row for that slot holds the slot's current basis digest;
otherwise it writes that slot with its serving basis into the serving generation. A model whose
building shadow the settle just ended is written for every record, since a record ingested while
that shadow was building has a coverage row at the current digest but its vector went into the
ended shadow. A growth retrain of a stable basis happens only in an explicit reindex; a forced train
or a counts restore miss (B-22) still retrains it. The new basis rows commit in the publish
transaction that makes the shadow the serving generation; the counts and references commit at
training. A settle killed before the publish leaves the old basis and the old vectors serving, and
the growth still owed, so the next settle redoes it.

On a passage engine (a standalone index unit other than whole content) the settle does not use the
coverage backfill, which refuses that unit. After its forced retrain it prepares every indexed content ID again, forced, at the
settle's instant (the batch instant in a drain, the caller's write instant on the direct-index and
apply-change paths), and advances each record's index checkpoint at that instant; an indexed ID
its source no longer answers has its derived state cleared. Claims follow the desired-claim rule
every writer follows (I-21; S-505), so a released lane-1 claim stays released and no lane-1 float row is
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
generator to `(physical + 1, 0)` and return that stamp. This logical carry is
deterministic and does not sleep or wait for the wall clock. The carry needs
physical time past `Int64.max` only when the stamp's physical value is already
`Int64.max` and its logical count lies outside `[0, 65535]`. That send refuses, and
so does a send at the generator's own top (Int64.max, Int32.max); no other send does:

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
- It is the only refusal of a seeded chunk clock. No seed or caller-instant bound
  refuses: a far-future caller instant stamps at its own physical time.

The chunk clock's typed errors are therefore: unseeded stamping,
`invalidConfiguration` / `InvalidConfiguration`; and the true top,
`counterExhausted` / `CounterExhausted`, which is permanent and is never reported
as `storeUnavailable`. An unreachable store stays `storeUnavailable` /
`StoreUnavailable`. In Rust only, a poisoned clock or clock-registry lock is also
`StoreUnavailable`. The queue clock does not use the chunk carry rule.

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
The latch passes a marker-stamp refusal up as `counterExhausted` /
`CounterExhausted`, before the job is built; it cannot occur for its fresh node-0
generator's first send.

**I-27 (one InvertedIndexStore per storage instance):** every CorpusKit opener over one storage instance holds the
same keyword store, and so one BM25 resident index (I-23a). The openers are `Corpus` (both initialisers),
`CorpusContentEngine` (the frozen engine included), Swift `InvertedIndexStore.openForStorage(storage:)`, and Rust
`open_for_storage`, `open_readonly_for_storage`, `open_many`, `open_with_provider` and `open_with_policy`. The lookup
is keyed on the storage instance, not the database path (Swift `InvertedIndexStore.shared(storage:)`, Rust
`InvertedIndexStore::shared_for`), following I-24's identity rule, so two Storage objects over one file hold two
stores. The registry holds the store weakly. After the last holder drops it, the next opener loads from the durable
`iix_*` rows. A write through one holder is seen by every other holder's search. Swift refuses a Storage that is not
a class instance with `invalidConfiguration`. Both ports.

## § 5: Behavioral contracts

**B-1 (standalone 1.0 Chunker compatibility):** the legacy
`Chunker.chunk` emits passages of at most
`targetChars` (after sentence packing), each overlapping the previous by
`min(overlapChars, chunk length)` characters; `overlapChars` is clamped
to `[0, targetChars-1]`. Sentence boundaries are respected when
`respectSentences` is true, with segmentation delegated to
`EideticLib.sentences` (Swift) / `eidetic_lib::segmenter::sentences`
(Rust); the apple-nlp-accel pattern lives in EideticLib alongside the
rest of the linguistic pipeline (EideticLib SPEC B-10, I-13). Each
emitted chunk carries an HLC drawn in order from the supplied generator using
the explicit caller instant and the logical carry rule in I-26. Swift
`Chunker.chunk(text:sourceID:configuration:now:hlcGenerator:)` throws and requires
`now: Date` with no default, converting it to epoch milliseconds, clamped at 0;
Rust `chunk(..., hlc_generator, now_millis)` takes epoch milliseconds explicitly
and also clamps negative instants to 0. Neither chunker reads the clock.
At the true top they throw `counterExhausted` (Rust returns it as `Err`) and leave
the caller's generator unchanged; they never trap (I-26).
The supplied `hlcGenerator` / `hlc_generator` is caller-owned and not coordinated
with the estate chunk sequence: it must not fill `chunks` in an estate that
Corpus also writes. Estate-persisting Corpus paths split text first and stamp
through the internal shared estate chunk clock (I-26).
Rust `chunk_with_default_hlc` remains public and returns `CorpusKitResult`, as
`chunk` does; it creates a fresh generator per call. It is only for a caller owning
a whole sequence, such as a chunk preview or test, never a path persisting chunks
into an estate. Corpus does not call it.

**B-1a (1.1 standalone passage policy):** new passage indexing uses
`tokenWindows(windowTokens:overlapTokens:)` in Swift and the byte-equivalent
`TokenWindows` policy in Rust. Consecutive windows advance by
`windowTokens - overlapTokens`; the final window ends at the final token and is
not followed by a redundant overlap-only tail. It persists only canonical
content id, revision/digest, policy fingerprint, and UTF-8 range. The source
document remains the sole text owner. The policy is rejected in attached mode
and is not compiled into the GLK/MOOTx01 dependency build.

**B-2 (BM25 scoring):** `BM25Index.search` scores with the
Robertson–Spärck-Jones formula (defaults k1 = 1.5, b = 0.75) using
`log(1 + (N − n + 0.5)/(n + 0.5))` IDF smoothing for non-negative
scores, returns at most `limit` results sorted by score descending
with ties broken by `id.uuidString` ascending, and returns `[]` for an
empty corpus, a non-positive limit, or an empty query token set.
Only documents with a positive score are returned, in both ports
(`BM25Index.topK`, `bm25_index.rs`): a document holding a query term
scores above zero before quantization, so a score of 0 is no match, or a
match quantized to nothing, and carries no rank.

**B-3 (index mutation):** `index` adds canonical content IDs to the inverted index;
`remove` deletes a document's postings and corrects the corpus length
statistics. The index is in-memory and rebuilt on demand from the configured
content source. The standalone 1.0 compatibility path may hydrate that source
from `BundleStore`.

**B-27 (keyword documents):** a whole-content record's BM25
document is tokenised from `lexicalIndexText` / `lexical_index_text`: the
verbatim text plus its `ssc_facts` supplement (`SSCFacts.lexicalSupplement` /
`ssc_facts::lexical_supplement`). Every path that writes one composes it there,
in both ports: the per-record path (`replaceUnits` / `replace_units`), the
encode drain and the bulk reindex (Swift `embedQueueRecords`; Rust
`replace_units` under a drain batch and `index_whole_content_batch`), and the
keyword-only reindex. The supplement affects keyword tokenisation only; the
payload is the verbatim text. The binary and float vector lanes never embed
the supplement: on every path, in both ports, they embed `effectiveDenseText` /
`effective_dense_text()` (the dense-composition text when set, else the
verbatim text). Vectors written with the supplement stay until a retrain (its
trainable models' floats only), a new revision or a full reindex re-embeds the
record; the index version does not change. The
keyword-only reindex
(`reindexKeywords()` / `reindex_keywords()`) walks every content ID with a
live index checkpoint, reads its current source record in batches of
`writeTransactionRecords` / `WRITE_TRANSACTION_RECORDS`, and rewrites its BM25
document, one write batch per slice; it runs no embedding and changes no
vector, coverage or index-state row, so it repairs keyword documents composed
without the supplement without re-importing or re-encoding. It is idempotent
(`index` replaces an item's postings). A checkpointed ID the source no longer
answers is reported as `missing` and left as it is. Whole-content index unit
only; any other unit is `invalidConfiguration`.

**B-4 (standalone passage fan-out and fusion):** the compatibility
`HybridRecall.recall` surface pulls a
candidate window of `max(limit*4, 32)` from each of the vector and
keyword passes, converts each pass's rank to a Reciprocal Rank Fusion
contribution `weight / (rrfK + rank+1)`, sums the weighted
contributions per chunk, ranks by fused score descending with ties
broken by `id.uuidString` ascending, truncates to `limit`, and
hydrates the surviving chunks from the bundle store. The window product saturates at the port's integer maximum instead of overflowing. A vector or
keyword sub-score that did not contribute is reported as `nil`. The
kNN pass is filtered to the supplied `modelID` (I-4). `limit <= 0`
returns `[]`.

**B-5 (standalone legacy insert idempotency surface):** `BundleStore.insert` performs a
plain insert per chunk and treats a duplicate-key rejection as the
documented no-op (I-3); it never upserts, because a chunk is immutable
(I-2) and a duplicate has nothing to reconcile. It takes the write's instant `now`
(Swift `insert(_:now:into:)`; Rust `insert(chunks, now_millis)` and
`insert_into(chunks, now_millis, rows)`) and stamps each row's `created_at` with
it; no clock is read for `created_at`. Each row writes the full-width
`physical_time`, `logical_count` and `node_id` columns from its chunk's HLC, and
the packed `hlc` for de-duplication only (I-26). A document's own date never
enters `chunks.hlc`.

**B-6 (provider tagging):** `embed` tokenizes via the provider's
`tokenizer`, runs the injected inference closure, and projects the
pooled float vector to an Engram through `FloatSimHash.project` with the
provider's stable `projectionSeed`. Two providers with distinct seeds
produce distinct engrams for the same pooled vector; one provider
produces bit-identical engrams across calls and across ports for the
same vector. `embedBatch` defaults to sequential `embed`.

**B-15 (standalone legacy expunge contract):** in the 1.0-compatible standalone
passage store, `Corpus.expunge(sourceID:now:)` (Rust `expunge(source_id,
now_millis)`) is an irreversible operation that takes the caller's instant, with no
default, and reads no wall clock (S-218 item 3). Its steps, in order, steps 1 to 4
in one storage transaction in both ports:
1. Read the highest stamp among the source's held chunk rows, whatever device
   stamped them, raise the estate's shared chunk clock (I-26) to it, then mint one
   stamp from that clock at `now`. The erasure stamp compares like with like
   against chunk stamps and is after every chunk of the source the device holds,
   including a peer's chunk stamped ahead of this device's clock.
2. Write the erasure record (`corpus_erasures`, § 13) through the local row store,
   so it is queued outbound like any local write: inserted if absent; if already
   held, its stamp is raised to the maximum of held and new (§ 13).
3. Scrub every chunk of the source covered by the stored stamp: `text` `""`,
   `content_hash` NULL (I-2). Locally that is all of them: step 1 puts every
   readable held stamp before the stored stamp, and a held chunk whose stamp cannot
   be read counts as covered (§ 13.2).
4. Recompute the source's Merkle root (I-13): all rows scrubbed, so
   `corpus_metadata.merkle_root` is NULL.
5. After the commit, remove the source from recall as `Corpus.remove` does (BM25
   postings and vector rows removed, the source marked removed in
   `RemovedSourceStore`), except that `removed_sources.removed_at` takes `now`.
A failure in steps 1 to 4 rolls back the erasure record with the scrub, so no
erasure is recorded for text that was not cleared; a clock raised in step 1 stays
raised, which only stamps later. The mint fails only when the raised clock has no
successor, that is when a logical carry needs physical time past `Int64.max`
(I-26): a held chunk at physical time `Int64.max` whose logical count is
below 65535 still has a successor at that physical time, and the expunge proceeds;
one at 65535 or above leaves none, so the mint fails with `counterExhausted` /
`CounterExhausted` and nothing is written. A valid inbound stamp at physical time
`Int64.max` leaves the clock only the logical counts above it at that physical time,
permanently (§ 13.1). In 1.1 the peer's terminal erasure stamp keeps the refusal; the
inbound clock-stamp admission bound is deferred to the 1.2 federation gate (R-319). The scrub commit is durable before the
recall-removal step begins, so content is erased even if step 5 fails. BundleStore rows survive with emptied `text` and NULL
`content_hash`: the only update I-2 permits is this scrub, and it deletes no row;
chunk IDs, offsets, metadata, and HLC values are preserved. `expunge` does NOT
delete the rows and does NOT prevent reindex from re-embedding the emptied chunks
(which yield near-zero vectors: the source remains recall-suppressed via I-15). The
erasure record is never deleted: a later re-ingest of the source, a later
`destroyRecallIndex` and a sync delete all leave it in place (§ 13). `Corpus.expunge`
has no production caller in either port; GLK erasure is LocusKit's. ConvergenceKit's outbound fence (S-256, § 13.5) is the expunge's outbound half: it fences the source's covered chunk keys in every recorded initialised engine inside the expunge transaction, so an unpushed chunk insert is not sent after the commit. It is wired in expunge in both ports, and the inbound seam repeats the retirement on receipt (§ 13.5, § 13.10).

**B-16a (scope-first lexical read, 2.17.0):**
`CorpusContentEngine.bm25TopK(query:limit:within:)` /
`bm25TopKBySource(query:limit:within:)` (Rust `bm25_top_k_within`,
`bm25_top_k_by_source_within`) rank ONLY the items of the content IDs in
`within`, exactly (`InvertedIndex.scopedTopK` / `scoped_top_k`: DAAT over the
query terms' postings under an admission predicate, score descending, item id
ascending on ties, the `exhaustiveScan` order restricted to the scope). The
unscoped read is unchanged. WAND and BMW prune on estate-wide upper bounds and
cannot honour a per-item admission; a scope is small by construction. GLK's
unionBest lexical lane uses the scoped read under a wing (GENIUSLOCUSKIT_SPEC
lane 2), so a scope of a few drawers among thousands of wings is ranked on its
own items rather than filtered out of an estate-wide top-k.

**Keyword reads return positive scores only.** Every BM25 and inverted-index
top-k read, scoped or not, in both ports, returns only hits whose score is above
0; a hit that scores 0 is dropped, so a read may return fewer hits than the
requested limit.

**B-16b (inverted index cursor cost, 2.29.0):** `InvertedIndex` WAND and BMW
walk each query term's posting list (item id ascending, blocks of
`invertedIndexBlockSize` / `BLOCK_SIZE` = 128) through a cursor whose every
lookup is logarithmic. The block covering an item id (the first block whose
last item id is `>=` it) is found by binary search over the list's block last
ids (`partition_point` in Rust), and the cursor carries a forward-moving block
index, equal to `position / 128` and only growing with the position, from which
every block search starts. A seek to the first posting `>=` a target gallops
from the cursor position (steps 1, 2, 4, …) and binary-searches the bracket.
The BMW skip target takes its block boundaries from the same search. Each step
therefore costs O(log blocks) per block bound and O(log distance) per seek,
never O(blocks) or O(postings). The cursors are sorted by (current item id,
term id) once per query; after a step, each cursor that moved is re-inserted
into the cursors after it by binary search, before any cursor with an equal
key, which is the order a stable re-sort gives, and an exhausted cursor is
dropped. A step never re-sorts the whole cursor array (2.30.0).
Inside the index every item has a dense ordinal (32-bit unsigned), assigned at
build as its rank in ascending item-id string order, so ordinal order is
item-id order (2.31.0). Posting lists, block last ordinals, cursor positions,
pivots, seek and skip targets (a block's last ordinal + 1) and the top-k heap's
tie-break all use ordinals. The index keeps the ordinal → item-id table, and
item ids appear only at the boundary: the scoped read's admission predicate
and the returned hits. Every public signature still takes and returns item-id
strings. An index holds fewer than 2^32 − 1 items. The results are the same as a linear walk:
BMW, WAND and `exhaustiveScan` return the identical top-k, scores and tie order
(the retrieval algorithms reference § 2.3, § 2.7). Both ports.

**B-16c (scoped dense reads, 2.45.0):**
`floatNearestPerSignalWithDiscrimination(query:queryVectors:limit:metric:within:)`
and `floatFarthestPerSignal(query:limit:metric:within:)` (Rust
`float_nearest_per_signal_with_discrimination_within`,
`float_farthest_per_signal_within`) rank ONLY the content ids in `within`,
and take their top `limit` from those: the scope is applied before the cut,
never after it. Per held slot, in slot order: a slot the forced-error seam,
an empty query or a dark provider answers reports exactly as the unscoped
read does; an empty scope reports `.hits([])` (nothing to rank, not dark);
otherwise the scope's stored whole-record rows (vector index 1, the slot's
model id, the serving generation) are read in ONE batched call
(`VectorStore.vectors(forItemIDs:modelID:vectorIndex:)`, the read the dense
back-fill makes), each decoded through its `RIRepresentation` profile, scored
with the lane's `FloatMetric` and quantised to four decimals as the back-fill
quantises it, so a scoped hit's similarity is that id's back-fill value. The
hits are ranked nearest (farthest) first, ties by content id ascending, and
cut at `limit`; a scope none of whose ids holds a row reports
`.unavailableNoFloatRows`; a read error reports `.storeError`. The RI int8
profiles keep the unscoped limits (cosine nearest only). The read is linear
in the scope and independent of the estate's size. An engine that indexes
passage units (`tokenWindows`) has no row per content id: its scoped nearest
read is the exact admitted scan (`findNearestFloat(acceptingItemID:)`, each
passage key mapped to its content id), and its scoped farthest read reports
`.storeError`. A scope holding every row returns the unscoped read's ids in
the unscoped order, with values within one quantisation step (the resident
index's kernel and the back-fill kernel can round apart in the last place).
GLK's unionBest dense lane uses these reads under a named scope
(GENIUSLOCUSKIT_SPEC 4.65.0, lanes 3 and 5), so a wing-scoped recall ranks
the wing's own rows rather than the estate's top-k filtered to the wing.

**B-16d (independent stored RI read, 2.18.0):**
`CorpusContentEngine.queryStoredSignal(query:modelID:limit:within:)` /
`query_stored_signal` selects one held whole-record FP32 provider before query
projection. The product's initial independent reader selects estate RI
(`random-indexing-v1`); it does not run the other held providers, lexical recall,
Hamming retrieval, fusion or reranking to supply its candidates.

The caller supplies admitted canonical source IDs. Intersect those IDs with
coverage for the captured current basis digest **before** vector scoring and
candidate top-k. A nearer inaccessible or old-basis row cannot consume an
admitted current row's candidate slot. Passage item keys are admitted through
their canonical content IDs. The matching query projection and stored rows must
belong to that basis; a changed basis during the read fails rather than emitting
a receipt naming the wrong generation. The vector-store serving generation and
the provider basis digest are separate identities.

Return the actual basis digest, typed `FloatLaneOutcome` and whether admitted
sources lack current coverage. A missing provider returns no selected result;
an empty/unpublished digest is not a valid generation. A successfully empty
admitted set remains distinct from missing rows or incomplete coverage. Source
access and final body hydration stay with the caller. Existing all-provider
float reads and reindex defaults retain their behavior.

**B-16 (standalone legacy source-aggregated BM25):**
`Corpus.bm25TopKBySource(query:limit:)`
returns up to `limit` `(sourceID, score)` pairs, one per source, scored by the
MAXIMUM BM25 chunk score across that source's chunks. Used as the Hunter BM25
prefilter path: candidates are raw source handles, not chunk handles. Empty query,
empty token set after tokenization, or limit ≤ 0 returns []. Not fused with the
vector lane; the caller decides how to combine.

**B-17 (standalone legacy indexed source IDs):** `Corpus.indexedSourceIDs()` returns the set of
all source IDs present in the BundleStore (the append-only verbatim-chunk
universe). This includes sources that have been `remove`d or `expunge`d, because
BundleStore rows are never deleted. It is NOT the set of actively-recalled
sources. Callers that need the active recall set must exclude `RemovedSourceStore.removedIDs()`.

**B-7 (determinism):** content indexing, optional standalone passage boundary
derivation, BM25 scoring, and RRF
fusion are deterministic functions of their inputs. Time enters only as
the explicit `now` / `now_millis` value and HLC state the caller supplies;
no engine or chunker reads the wall clock for ordering. Swift
`Corpus.ingest(_:sourceID:now:)` uses `now` to stamp the chunks, matching Rust's
caller-instant contract. Estate chunk and queue sequences follow I-26.
The removal verb stamps
the caller-supplied instant into the tombstone's `updated_at` (Swift
`removeContent(id:now:)`, Rust `remove_content(id, now_millis)`); the removal path
reads no engine clock, and neither port defaults that instant.

**B-18 (operating-mode construction):** a `Corpus` is constructed with exactly
one content source. `standalone` construction creates or accepts a
`CorpusContentStore`; `attached` construction accepts a read/change source and
has no content mutation API. Both modes execute the same tokenizer, provider,
BM25, vector, ranking, invalidation, and error paths.

**B-19 (change-driven indexing):** the source exposes additions, revisions, and
deletions using canonical content IDs plus a monotonic cursor and content
revision/digest. CorpusKit reads current text from the source, replaces all
derived state for that content ID atomically, and advances its checkpoint only
after the derived writes commit. Retrying the same change batch is idempotent.

**B-20 (canonical-result fusion):** whole-content and optional passage lanes
fuse by `CorpusContentID`. A source with several matching passage units appears
once. The result may carry the winning range and lane subscores as evidence, but
hydration always resolves the canonical content object from the source.

**B-21 (GLK migration availability):** upgrading a pre-1.1 GLK database makes the
CorpusKit lane unavailable while its derived state is migrated and rebuilt. The rebuild runs inside
`mootx01 upgrade` (I-20a), never at open.
LocusKit recall remains available. CorpusKit activates only after every active
indexed ID resolves directly to a GLK Drawer ID and no chunk-keyed CorpusKit rows
remain. Direct Drawer-keyed vectors outside CorpusKit provider partitions are
not deleted or recalculated.

**B-22 (retrain counts path):** when `trainTrainableSlots` /
`train_trainable_slots` attempts a trainable slot of an attached
`CorpusContentEngine`, the engine routes it through one guard order, the same in
both ports and the same for a forced and a non-forced call (S-158). The first
failing guard records its reason and routes the slot to the full corpus
re-tokenization (the corpus path):

0. A set `RetrainingBudget` records *notCountsCapable* for every slot and takes
   the corpus path (a budgeted train never uses the counts path; unchanged).
1. *firstTrain*: no persisted basis row exists for the provider key, or the
   slot is untrained (its basis digest is the untrained sentinel); the counts
   path does not apply. This includes the first training of any slot, forced or
   not. A slot past this guard holds an **established basis**.
2. *noCountsRow*: a **restore miss** on the established basis. The counts row
   under the current (model_id, model_version) key is absent, holds the empty
   invalidation sentinel (B-14), or carries a counts frame of another codec
   version (B-29): exactly the cases in which `restoreCounts(into:)` /
   `restore_counts_into` return `false`, decided by one internal store predicate
   that the restore also uses (Swift `restoreMisses`, Rust `pub(crate)
   restore_misses`), so the two cannot diverge. The frame compared against is the
   counts header of a fresh instance reconstructed from the slot's factory basis
   blob. The miss is decided before the capability probe and the fold-safe guard,
   so it is named as a miss whatever the provider and the pending delta, and the
   slot retrains from the corpus, forced or not.
   *Non-forced skip.* A non-forced call skips a slot here, recording no decision
   and returning its current digest, only when the slot holds an established
   basis whose counts restore does not miss; the drift gate (B-25) owns when such
   a slot retrains. A forced call continues with guard 3.
3. *notCountsCapable*: `finalizeFromCounts()` returned `false`; LSA and NMF
   always fall back here because their per-document TF rows are not persisted in
   the counts blob.
4. *deltaNotFoldSafe* (attached mode) / *foldOrderProvenanceUnknown* (standalone
   mode): RandomIndexing's float context-vector accumulation is order-sensitive;
   the counts path cannot safely reconstruct an RI basis without knowing that the
   accumulated fold order matches the canonical training order (see INTERFACE § 2
   `TrainableEmbeddingBasis`). In **attached** mode the
   pending-reference delta is non-empty and `countsDeltaFoldSafe` is `false`; the
   real pending delta IS the operative reason the counts path cannot proceed, so
   the decision is `corpus(.deltaNotFoldSafe)`. In **standalone** mode there is no
   pending-reference tracking; the maintained accumulator folds in ingest-arrival
   order while a from-scratch train uses active-chunk order, and the two cannot
   be proven equal, so the decision is `corpus(.foldOrderProvenanceUnknown)`.
5. *populationMismatch*: `PersistedBasis.trainedChunkCount` (frozen base document
   count written at the last corpus-path publication) plus the non-subsumed pending
   reference count does not equal the current active-content-ID count from the
   source. A revision or removal drives a mismatch and forces a full retrain.
   `PersistedCounts.documentCount` is the live monotonic anchor and is NEVER used
   for this comparison.
6. *pendingUnresolvable*: a non-subsumed pending reference's `contentID` resolved
   to `nil` from the source; the corpus path deletes every reference for the provider
   generation, republishes the basis from active IDs that resolve (writing subsumed
   markers for published IDs with no index checkpoint or whose checkpoint differs
   in revision, digest or index version), and writes one non-subsumed sentinel for
   each ID still listed by `activeContentIDs()` / `active_content_ids()` that still
   resolves to `nil` (S-422(c)).

The restore that follows the guards is also checked: if either restore returns
`false` because the counts row changed to a miss after guard 2 read it (deleted,
overwritten with the sentinel, or rewritten in another frame version), the slot
records *noCountsRow* and takes the corpus path. In Rust, a basis row removed
after routing read it records *firstTrain* on the same terms.

No durable marker records a restore miss: detection only reads, so the miss is
re-detected on every attempt until a training publication writes the counts row
(the corpus-path publication writes it with sentinel clearance, B-14).

When all guards pass, the provider is reconstructed from the empty-basis blob and
counts are restored. Per-provider behavior is fixed:

- *PPMI:* the non-subsumed pending references are delta-folded into the restored
  counts in `contentID` ascending order (one body paged per reference). The
  integer count maps are commutative so fold order is irrelevant to the derived
  basis. `finalizeFromCounts()` then derives the serving basis without touching
  corpus text. The decision is `.countsDeltaFold(folded: N)` where N is the
  pending count; `.countsRestore` when the pending set is empty.
- *RandomIndexing:* restore-only, `countsDeltaFoldSafe` is `false` so any
  non-empty pending delta (attached mode) forces the corpus path with
  `corpus(.deltaNotFoldSafe)`. Standalone RI always takes the corpus path with
  `corpus(.foldOrderProvenanceUnknown)` because fold-order provenance cannot be
  proven (guard 4). When the pending set IS empty in
  attached mode (counts reflect the full corpus), the guard-4 check passes and the
  decision is `.countsRestore`. Zero bodies are paged in either case.
- *LSA / NMF:* always take the corpus path because `finalizeFromCounts()` returns
  `false` (guard 3).

**Publication** for the counts path occurs in a single serializable transaction:
basis row upsert (`PersistedBasis` with `trainedChunkCount` = frozen base document count +
pending count), counts row persist via `persistCounts`, and per-reference delete
for every folded pending row. *Per-reference delete* (not `deleteReferences`)
is required to preserve subsumed markers written by earlier corpus-path
publications. Those markers are consumed by delayed-admission logic that may still
hold a training-snapshot reference; `deleteReferences` would erase them. The
serving provider and counts accumulator are installed into the slot immediately
after the transaction commits, without corpus re-embedding: the finalized basis
already reflects the full corpus population.

Skipped IDs during a corpus-path publication (content IDs that resolved to `nil`
from the source) become non-subsumed sentinel reference rows. On the next
force-retrain pass they appear in the pending delta; if they still resolve to
`nil`, guard 6 (*pendingUnresolvable*) routes to the corpus path, which deletes
all references for the provider generation, republishes the basis from active IDs
that resolve (writing subsumed markers for published IDs with no index checkpoint
or whose checkpoint differs in revision, digest or index version), and writes one
non-subsumed sentinel for each ID still listed by `activeContentIDs()` /
`active_content_ids()` that still resolves to `nil` (S-422(c)). A sentinel holds
the ID's indexed revision and digest when it has an index checkpoint, else revision
0 and digest `""`; it is never subsumed. Admission compares digests, so a later
readmission at the same digest is an idempotent no-op and leaves the sentinel
pending, while a changed digest refreshes it like any reference (B-14; S-448).

Both ports record `deltaNotFoldSafe` / `DeltaNotFoldSafe` only for a non-empty
pending delta; with no pending references, attached RI publishes through the counts
path and records `countsRestore` / `CountsRestore`. A counts-path publication stamps
the caller's instant on the basis and counts rows (Swift `trainedAt` and `updatedAt`;
Rust `trained_at_secs = now_millis / 1000` and `updated_at_millis = now_millis`).
A publication on either path bumps the basis generation once per pass. Twin tests:
`forcedRiZeroPendingRecordsCountsRestore` / `forced_ri_zero_pending_records_counts_restore`,
`countsPathPublicationStampsTrainedAtNow` / `counts_path_publication_stamps_trained_at_now`, and
`countsPathPublicationBumpsBasisGeneration` / `counts_path_publication_bumps_basis_generation`.

## § 6: Error model (conceptual)

CorpusKit raises `CorpusKitError` (Swift) / `CorpusKitError` (Rust).
The behavioral meaning of each category:

| Category | Trigger | Recovery posture |
|---|---|---|
| `encodingFailure` | standalone document/passage metadata or derived provider state could not be encoded | abort the write; surface to caller |
| `decodingFailure` | standalone content or derived state could not be decoded | surface; indicates schema/data corruption |
| `contentUnavailable` | the content source could not hydrate a referenced canonical ID/revision | keep the prior checkpoint; retry or surface degradation. **Not present in code** (both ports): neither error enum declares the case |
| `attachedModeViolation` | a caller attempts standalone content mutation or passage configuration in attached GLK mode | reject before any write |
| `invalidConfiguration` | a (mode, index-unit) or store configuration is structurally invalid, such as a non-positive passage token budget, or a whole-content-only verb runs over another index unit; or the storage already holds a VectorStore opened with a different sidecar, or a Swift storage is not a class instance (I-24), or an opener (`Corpus`, `CorpusContentEngine`) is given an empty model list; or the estate chunk clock is asked to stamp before it is seeded (I-26) | reject before any write; the sidecar and non-class refusals come at open, after the idempotent schema declarations, before the opener is returned |
| `staleRevision` | a queued job's (revision, digest) no longer matches the current canonical record (B-19) | reject without advancing the checkpoint |
| `notTrainable` | a basis reconstruction is asked of a provider with no trained basis (the deterministic and Apple NaturalLanguage providers) | surface; the caller selected the wrong provider |
| `retrainingSkipped` | a retrain reached its document or deadline backstop, or was cancelled (`documentLimit`, `deadlineExceeded`, `cancelled`; B-23) | keep the serving provider and persisted basis; retry later |
| `migrationIncomplete` | a pre-1.1 GLK corpus has not completed verified derived-state rebuild | keep CorpusKit dark; resume migration. **Not present in code** (both ports): neither error enum declares the case |
| `tokenizerUnavailable` | a provider's tokenizer could not be resolved | abort the embed; caller selects another provider |
| `modelUnavailable` | the backing model bundle is absent at runtime, or the compute walk found no rung to run it on (§ 12.2, § 12.5a), its text `<model id>: <reasons>`, the walk's `<unit>: <reason>` entries joined by `; `, in both ports. Inside a compile-ahead capture Swift lets ModelRuntimeKit's `ModelCompileAhead.Waiting` through instead (§ 12.2, ADR 0141) | abort the embed; caller falls back or reports |
| `embeddingFailed` | the injected inference closure failed | abort the embed; retry or surface |
| `storeUnavailable` | the underlying `Storage` / `VectorStore` was unreachable; or, at an open over the shared VectorStore, SynapseKit refused its schema store (`schemaStoreFailed` / `SchemaStoreFailed`), the text then being that `StorageError`'s own (Swift `description`, Rust `Display`), so a store below its schema shows the storage error's `run mootx01 upgrade` advice, in both ports; Rust only: a poisoned estate clock or clock-registry lock | abort the operation. An unreachable store may be retried once it is reachable again; a refused schema store opens only after `mootx01 upgrade` |
| `counterExhausted` | a clock has no representable successor (I-26). The chunk clock raises it at the generator's top or when the logical carry needs physical time past `Int64.max`, for estate chunk writes and the caller-owned `Chunker.chunk` / `chunk` alike; the queue clock raises it at enqueue, and the reindex latch at its marker stamp, at the generator's top. The Rust name is `CounterExhausted` (S-187, R-295) | never retried: the same clock refuses again. For the chunk clock it is permanent for the stored data (the seed is the stored top); the queue clock is unseeded, so it refuses again only while its Storage instance stays open. For the chunk clock only, a queued write is replied `.blocked` once and recorded as refused content (§ 11); the queue clock and the latch throw it to the caller with nothing queued |
| `ingestAccountingMaintenanceRequired` | a typed operational guard of the accounting foundation (B-14). In this version the internal foundation raises it when an accounting snapshot read finds absent or unbootstrapped authority or an unbootstrapped model, when pure comparison finds differing snapshots, and when a checked epoch or revision successor would pass its maximum. The bootstrap's integration of the shared-journal token check (B-14) is pending. Not a busy or lock error (`is_store_busy()` is false), not malformed data, and not the chunk clock's `counterExhausted`. It is not classified as permanent, but the same maximum still has no successor; nothing retries it in place | refuse before any mutating write. No public operation returns it yet. It is not a manual user maintenance workflow |
| `drainTimeout` | the encode drain barrier (`awaitIngestDrain` / `await_ingest_drain_within`) observed no progress within its window: no new low in the queue's outstanding count and no qualifying job or batch-phase progress after the most recent busy-failed pass (B-31). Carries the stream's pending and in-flight counts | not an outage: the drain may still be busy. Retry the wait or keep waiting; do not mark the store unavailable |

**Unclassified lower-kit errors (R-220).** An error from a lower kit that CorpusKit does not classify reaches the caller in each port's idiom: Swift rethrows it unchanged, `CancellationError` included; Rust returns it as `StoreUnavailable`, carrying the operation's context and the error's `Debug` text. Every category named in the table is governed by the table, so `drainTimeout` and the other classified errors never take this path.

Duplicate source-change delivery and duplicate-key rejection on the standalone
compatibility surface are NOT errors; they are idempotent no-ops caught
internally. The concrete enum shapes live in INTERFACE § 4.

## § 7: Conformance requirements

**C-1 (standalone passage-id parity):** `Chunk.deriveID(sourceID:startOffset:text:)`
produces the same UUID in Swift and Rust for every shared
`(sourceID, startOffset, text)` vector, under the fixed namespace
(I-1, I-7). The four-field form under a held frontier is gated by the same shared vectors (§ 13.7).

**C-2 (standalone passage boundaries):** `Chunker.chunk` produces identical chunk
counts, offsets, lengths, and overlaps in both ports for identical text
and `ChunkerConfiguration` on the delimiter-fallback path (B-1, I-7).

**C-3 (BM25 ranking):** `BM25Index.topK(_:for:)` (Rust `top_k`) returns the same ranked
`(id, score)` order in both ports for every shared corpus + query, with
the documented IDF smoothing and tie-break (B-2).

**C-4 (standalone legacy idempotent insert):** re-inserting a chunk with an existing id
leaves the chunks table unchanged and raises no error; the table count
is unchanged (I-3, B-5).

**C-5 (hybrid fusion):** `HybridRecall.recall` produces the same fused
ranking, the same `nil`-vs-present sub-score reporting, and the same
`modelID`-filtered candidate set in both ports for every shared fixture
(B-4, I-4, I-7).

**C-6 (projection parity):** for a given pooled float vector and
`projectionSeed`, `embed` yields a bit-identical Engram across calls and
across ports (B-6, inherits SubstrateLib FloatSimHash parity).

**C-7 (standalone legacy chunk declaration):** the chunks table declared by
`BundleStore.schemaDeclaration` is not declared `appendOnly` (I-2), and the sync manifest
declares the same table with the `.appendOnly` conflict policy
(I-2, § 5 B-5). The manifest declares a second table, `corpus_erasures`,
bidirectional, `.appendOnly`, primary key `id`, tombstones not allowed, and its
`schemaVersion` is 2 (§ 13). Both ports gate the two-table manifest, the erasure
key vector V1, the stamp-order vector V2 and the merge vector V3 (§ 13), and the
two-device erasure gates (Swift `CorpusErasureSyncTests`, Rust
`corpus_erasure_tests` in the `main` test program).

**C-9 (content-source conformance):** one black-box suite runs the same
add/revise/delete/reindex/recall/reopen trace against the standalone content
store and the GLK/LocusKit adapter. Both executions produce the same canonical
ID set, provider participation, lane scores, and invalidation behavior for the
same logical corpus.

**C-10 (GLK identity):** every CorpusKit result, BM25 document ID, and
CorpusKit-provider vector item ID produced in GLK mode is an active GLK Drawer
UUID. The GLK suite asserts there is no chunk-to-source translation map and no
result identity that fails direct Drawer hydration.

**C-11 (GLK no-copy):** the GLK composite schema contains no CorpusKit verbatim
content table or passage-text column. Capturing and indexing a Drawer changes
the canonical Drawer row and derived index tables only.

**C-12 (passage darkness):** GLK builds CorpusKit without the standalone
passage trait/feature. The resulting `CorpusIndexUnitPolicy` contains only
whole-content, the attached schema contains no passage-policy columns or tables,
one logical index identity is produced per Drawer, and no segmenter can execute
during capture, drain, reindex, or recall. Swift and Rust GLK suites carry
negative compile-selection and schema gates.

**C-12a (standalone policy binding):** opt-in standalone suites prove non-zero
windows, bounded overlap, byte-identical overlapping UTF-8 ranges, idempotent
same-policy reopen, independent policies in separate databases, rejection of a
changed policy, and rejection of passage enablement over existing unbound
derived state.

**C-13 (migration preservation):** fixtures containing 1.0 chunk rows,
chunk-keyed CorpusKit vectors, and unrelated Drawer-keyed vectors migrate to
1.1 with identical canonical Drawer/audit data, rebuilt CorpusKit rows keyed by
Drawer ID, no surviving chunk-keyed artifacts, and byte-identical unrelated
Drawer-keyed vectors.

**C-14 (maintained-count restart determinism):** both ports exercise the queue
and direct-feed paths with a new canonical identity, multiple revisions,
remove/re-add, same-digest replay, and reopen between revisions. The document
anchor increments once per canonical identity, the vocabulary anchor never
decreases, the frozen base blob is unchanged until provider publication, and a
fixed governor threshold produces the same decision immediately before and
after reopen.

**C-15 (training-path decision seam):** the `TrainingPathDecision` /
`CorpusPathReason` enums (both ports, INTERFACE § 2) and the
`_trainingPathDecision(for:)` accessor (Swift) and `training_path_decisions()`
map (Rust) on `CorpusContentEngine` are a **test seam** that exposes which path
`trainTrainableSlots` took for each modelID in the most recent call. Both types
conform to `Equatable` so suites can assert on structure directly. Conformance
suites MUST assert the expected decision for each guard-chain scenario: counts
restore (all guards pass, empty pending), counts delta-fold (all guards pass,
non-empty PPMI pending), and each of the seven corpus-path reasons (B-22):
firstTrain (basis row absent or slot untrained), noCountsRow (restore miss on
an established basis: absent counts row, sentinel or stale frame, forced or
not), notCountsCapable, deltaNotFoldSafe (attached RI with
non-empty pending delta), foldOrderProvenanceUnknown (standalone RI),
populationMismatch, and pendingUnresolvable.
Non-forced calls that skip an established slot whose counts restore does not
miss return `nil` for that slot: the accessor is not populated for skipped
slots. A non-forced call on an established slot with a restore miss records
noCountsRow and retrains it (S-158).

**C-16 (dense pooling):** over the shared fixture corpus
(`Tests/SharedVectors/dense_pooling_vectors.json`, 12 documents), for each of
random-indexing-v1, ppmi-v1, and nmf-v1: (a) the mean pairwise cosine between
the document vectors is below 0.5 and reproduces the recorded float bits
(measured: −0.088 / −0.089 / −0.091); (b) every document's opening sentence,
embedded through the query path, ranks that document first; (c) the document
path (`embedPair`) and the query path (`embedFloat`) return bit-identical
vectors for the same text; and every document and query vector is bit-identical
across ports (B-28, I-7). The basis/counts format-version gate is covered by a
both-port test that rewrites a trained estate's rows under the previous
version, reopens (untrained, opt-out), and reindexes (current rows republished,
float lane serving) (B-29).

**C-SIG (independent stored-signal admission):** shared Swift/Rust fixtures must
prove that a source absent from the lexical head is returned from the selected
RI vectors, excluded providers do not run, and inaccessible or uncovered nearer
rows do not exhaust the candidate cap. Basis changes cannot be reported as a
successful read of the old generation. This contract does not assert completion
of an estate-wide indexing pass.

## § 8: Self-report telemetry

### 8.1 Overview

CorpusKit emits substrate self-report telemetry via IntellectusLib when
monitoring is enabled. Monitoring is **off** by default; the off-path
cost is a single `AtomicBool` load + branch per emit site, with no
allocation and no clock read.

Telemetry is added to two operations: `BundleStore.insert` and
`HybridRecall.recall`. Both Swift and Rust ports emit identically-named
metrics with the same tags and value semantics.

### 8.2 Emitted metrics

**BundleStore.insert** (2 metrics, emitted after the full batch completes):

| Metric name | Value | Tags |
|---|---|---|
| `corpuskit.ingest.latency_ms` | Wall time for the insert batch (ms, ≥ 0) | `kit=CorpusKit` |
| `corpuskit.ingest.chunk_count` | Count of chunks in the batch (including idempotent no-ops) | `kit=CorpusKit` |

An empty batch returns immediately with no metrics emitted (the early-return
guard precedes the start-time capture).

**HybridRecall.recall** (4 metrics, emitted after the result is assembled):

| Metric name | Value | Tags |
|---|---|---|
| `corpuskit.recall.latency_ms` | Wall time for the full recall pipeline (ms, ≥ 0) | `kit=CorpusKit`, `model_id=<modelID>` |
| `corpuskit.recall.vector_result_count` | Raw kNN candidate count before RRF fusion | `kit=CorpusKit`, `model_id=<modelID>` |
| `corpuskit.recall.keyword_result_count` | Raw BM25 candidate count before RRF fusion | `kit=CorpusKit`, `model_id=<modelID>` |
| `corpuskit.recall.result_count` | Final output count after RRF fusion and hydration | `kit=CorpusKit`, `model_id=<modelID>` |

`limit == 0` returns early before any emit (early-return guard matches the
normal control-flow guard).

### 8.3 Off-path guarantee

When `Intellectus.isEnabled` is `false` (the default), the `report!`/
`Intellectus.report` macro evaluates to a single atomic load + branch.
No timestamp is read, no payload is allocated, and no sink is called. The
return value and every side effect of the enclosing operation are unchanged.

### 8.4 Conformance

Both ports produce identically-named metrics with the same value semantics
(I-7). The telemetry conformance suites verify:

- **§1 disabled gate:** no `corpuskit.*` metric emitted when monitoring is off.
- **§2 enabled gate:** exact counts (2 for insert, 4 for recall) when on.
- **§3 metric shapes:** names, tags, and value ranges (latency ≥ 0, count == batch size).
- **§4 conformance:** recall results are byte-identical with monitoring on and off.

## § 9: Corpus actor (public entry point)

### 9.1 Purpose

`Corpus` is the public entry point that seals content-source access, BM25,
VectorStore, and embedding providers behind one SDK surface. A standalone
consumer creates, updates, and deletes documents through the standalone facade.
An attached consumer advances source changes and recalls canonical content IDs.
No SynapseKit type, Engram, model ID, or internal passage identity crosses the
public result boundary. This is the sealed-vector principle applied at the Kit
level: callers know canonical content and queries, not retrieval storage units.

### 9.2 EmbeddingModel enum

`EmbeddingModel` (Swift) / `EmbeddingModelConfig` (Rust) is a CorpusKit-owned
enum. It lets the host select an embedding model without importing SynapseKit.
The cases the code ships:

- `.deterministic` / `Deterministic`: FNV-1a hash through FloatSimHash;
  no model bundle required. The default. Suitable for tests and offline
  contexts; not for semantic retrieval.
- `.randomIndexing(provider:)` / `RandomIndexing { provider }`: a Random
  Indexing provider the caller built and trained from `CorpusKitProviders`.
- `.lsa(provider:)` / `Lsa { provider }`: an LSA provider the caller built and
  trained from `CorpusKitProviders`.
- Swift only, compiled where `NaturalLanguage` can be imported (R-241):
  `.nlEmbedding(provider:)` and `.nlContextualEmbedding(provider:)`, the Apple
  NaturalLanguage sentence and contextual providers (the provider types
  themselves compile only under the `AppleEncoders` trait).
- Rust only (R-241): `Pretrained { provider }`, a fixed-weight provider the
  caller loaded, which no training pass changes. The providers crate ships one
  for it: the ONNX all-MiniLM-L6-v2 provider (`onnx` feature), the Rust analogue
  of the Apple NaturalLanguage providers (different backend, different float
  values by design). It loads the packaged MiniLM-L6-v2 graph (§ 12.5a) on the
  compute ladder as the span encoder does. Its float vector is the graph's 384
  mean-pooled floats. An empty text embeds as `Engram::ZERO` and its float vector is empty, never 384 zeros, as
  every provider's are (SYNAPSEKIT_SPEC I-5, B-12). Its model id
  and version name the ONNX asset, so its vectors are never filed under another
  provider's (ADR 0085).
  The Apple and ONNX providers are platform bindings, not parity defects; the
  paired `deterministic`, `randomIndexing` and `lsa` cases agree bit for bit.

The named host-inference cases below are specified and are not implemented as
enum cases in either port. MiniLM ships as the `MiniLMTextProvider` type in both
providers packages, with the host-supplied inference seam this section
describes; MPNet and EmbeddingGemma have no provider type in either port.

- `.miniLM(inference:)` / `MiniLM { inference }`: MiniLM v6 (384-dim).
  Caller supplies the inference closure; CorpusKit handles FNV-1a
  tokenization (vocab 30522, max 128 tokens) and FloatSimHash projection.
- `.mpNet(inference:)` / `MPNet { inference }`: MPNet base v2 (768-dim).
  FNV-1a tokenization (vocab 30522, max 128 tokens).
- `.embeddingGemma(inference:)` / `EmbeddingGemma { inference }`:
  Embedding-Gemma 300M (768-dim, vocab 256000, max 2048 tokens).

For the named cases and `MiniLMTextProvider`, the inference closure is
host-supplied on every platform: Swift callers wrap a Core AI model; Rust callers wrap
whatever runtime the host chooses (the core kit bundles no model weights and
links no ML-runtime crate; the providers crate links one only under its
optional `onnx` feature). The seam payload is identical (token IDs in,
pooled float vector out) so for any shared (text → pooled vector) pair
the projected Engram is bit-identical across ports (B-6, C-6).

### 9.3 Behavioral contracts

**B-8 (sealed-vector and sealed-index-unit principle):** No SynapseKit type or
internal passage type appears in a public `CorpusContentHit`. VectorStore, Engram,
EmbeddingProvider, StoredVector, VectorMatch, model ID, passage ID, and
passage-storage details are internal implementation concerns.

**B-9 (index fan-out):** indexing one content change reads the current
`CorpusContentRecord`, tokenizes and indexes it into BM25, embeds it through
each selected provider, and stores derived rows keyed by
`CorpusContentRecord.id`. In standalone passage mode the same work may fan out
over range-addressed index units, but the fan-in identity remains the canonical
content ID. In GLK mode the fan-out always uses the whole Drawer and the vector
item ID is the GLK Drawer ID.

**Filed date (S-194, S-202).** Every vector row the engine writes for a record is filed at
`CorpusContentRecord.filedAt` (Rust `filed_at_millis`), read from the record being embedded and
never from the instant of the write. That covers indexing, the drain, reindex, the retrain
backfill (`backfillProviderCoverage`) and the dense float recompose. The write instant stamps
write timestamps only: index state, coverage, counts, checkpoints, basis rows, representation
claims and the queue's submission stamp (the per-job and batch instants of I-26 say which
write takes which). A content source fills `filedAt` with the record's own
filed date: for a GLK Drawer, the Drawer's `filedAt`; for a standalone document, its capture
time. A source that cannot supply a date supplies the content's capture time, never a reindex's
write instant. Recency reads (`recentItemIDs`) rank the record vectors the engine writes by
these dates; rows a provider or another consumer files on its own carry their own date.

**B-10 (recall delegation):** `CorpusContentEngine.recall` / `recall` embeds the
query, runs compatible BM25/vector lanes, fuses internal index-unit scores to
canonical content IDs, and returns `[CorpusContentHit]` / `Vec<CorpusContentHit>`. Hydration of content is performed through the
configured content source. `[ScoredChunk]` remains only on the standalone 1.0
compatibility API.

**B-11 (remove contract):** a source deletion removes BM25, vector, and index
checkpoint state for the canonical content ID. Canonical content deletion is
performed by the owning store: `CorpusContentStore` in standalone mode or
LocusKit through GLK in composed mode. CorpusKit never deletes GLK Drawer rows.

**B-12 (mode-specific schema init):** standalone construction applies the
standalone document schema plus CorpusKit/SynapseKit derived schemas. Attached
GLK construction applies only derived CorpusKit/SynapseKit schemas; the GLK
composite supplies LocusKit's Drawer schema and excludes CorpusKit document and
passage tables. Callers do not need to pre-open the selected schema set.
Construction opens these schemas as I-20a says (creates them on a fresh store, opens current ones, refuses an older
one) and migrates nothing, so it runs no ledger preparation. The preparation below runs in the upgrade entry of
CorpusKit's schema-migrations target (Swift `CorpusKitSchemaMigrations`, `upgradeRecordedSchema.swift:16-20`; Rust
`corpus-kit-schema-migrations`, `prepare_ledger.rs:8-10`), and "construction" in the rest of this rule means that
entry.
Before each SynapseKit declaration is migrated, the constructor calls that
store's ledger preparation (`VectorStore.prepareSchemaLedger(storage:)` before
the vector store's declaration; `VectorRepresentationClaims.prepareSchemaLedger`
before the claims ledger's, in `CorpusContentEngine`; Rust
`prepare_schema_ledger`), so a populated estate a pre-rename runtime left
behind (ledger rows under `VectorKit` / `VectorKitClaims`) opens without
replaying the vector ladder (SYNAPSEKIT_SPEC I-10). A conflicted ledger (rows
under both a former and the current id) does not fail construction: both rows
are left in place, SynapseKit logs one warning, and the constructor migrates
under the current id, whose row already records the ladder position, so no
step replays (the GeniusLocusKit 1.4 → 1.5 capsule applies the same policy).
Only a failed rename call fails construction, with
`CorpusKitError.storeUnavailable` wrapping the SynapseKit error.
Applies to `Corpus.init` / `Corpus::open` (and the provider test seam)
and to `CorpusContentEngine` in both modes. Pinned regression, both ports:
ledger row `VectorKit` v6 plus one `vectors` row at generation 3 → after a
standalone open the row is at generation 3 and the ledger carries one row for
the store, under `SynapseKit`. Conflict pin, both ports: the same estate plus
`SynapseKit` v6 and `SynapseKitClaims` v1 rows → both constructors open, every
ledger row keeps its version, and the row is still at generation 3.

**B-13 (basis training lifecycle):** for a trainable distributional
provider (RI/PPMI/LSA/NMF):
- *Load-on-open:* `Corpus.init`/`open` reconstructs the trained provider
  from the persisted basis (when present for the provider key AND current
  under B-29), so the dense lane is trained-ready immediately after restart
  with no retrain.
- *First-index auto-train:* when no basis is yet persisted, indexing the first
  source batch trains a FRESH basis on the current corpus snapshot and
  persists it; subsequent changes fold new canonical documents onto the FROZEN basis
  with no retrain (LSA/NMF cannot incrementally refactor a basis).
- *reindex:* `Corpus.reindex(now:)` trains a FRESH basis from scratch on
  the full corpus (reconstructed from the empty-basis blob, because
  `trainOnCorpus` is additive), UPSERTs it (I-9), and re-embeds every
  canonical content item (binary v0 + float v1) replacing stale vectors with no duplicate
  rows. The empty-basis factory is retained for EVERY trainable slot
  (including a reopened-from-basis corpus) so `reindex` retrains after a
  restart (the frozen-after-restart fix); a non-trainable provider makes
  `reindex` a vector refresh with no basis row written. (Rust retains the
  trainable capability across reopen via `reconstruct_trainable_basis`,
  since it cannot cross-cast a boxed provider the way Swift's `as?` does.)
  The full re-embedding loop MUST hold SynapseKit's deferred-index bracket and
  publish the resident index once after the durable rewrite; rebuilding the
  resident index per content item is forbidden.
- *Lifecycle:* `destroyRecallIndex` additionally deletes all basis rows
  AND all counts rows (no orphans). All paths are deterministic: `now` is
  the only clock source for the estate and index data they write. The
  engine's wall-clock reads (metric sample stamps, the drain lease heartbeat
  under K-551 and R-139's exemption, the drain clock's real-clock default and
  the rest) are listed under Determinism in § 11; none of them reaches these
  rows. Swift and
  Rust produce the byte-identical basis blob and embedding for a shared
  corpus (I-7): the ingest → reindex → reopen → embed path reproduces the
  canonical RI basis blob and embedding bit patterns byte-for-byte on both ports.

**B-24 (a retrain reports its progress):** `reindex(now:budget:laneScope:progress:)`
/ `reindex_with_budget_reporting` call the caller's progress callback once
when training starts (`training`, 0 of N), once after each re-embed batch
(`re-embedding`, done of N; the whole-content path's batch is the re-embed chunk, 20,000 by default (B-26), the
passage path reports every 500 documents) and once before the shadow
generation is published (`publishing`, N of N), never more often than once
per batch. `CorpusRetrainingProgress` carries the phase, the trainable model
ids (comma-joined, slot order) and the counts. N is the bounded set when the
budget admitted one, else every active document. The callback runs on the
retraining thread or executor and must be cheap; the engine never logs
progress itself. Both ports report the same sequence for the same corpus.

**B-30 (an owning job ends every building shadow it owns, R-62):** SynapseKit
keeps a shadow generation its registry records as `building` across a reopen
and never reclaims it (SYNAPSEKIT_SPEC B-16d); the re-embed job that owns the
model is the only thing that ends it. The owners and the models each owns, in
both ports:

| Owning job | Owns |
|---|---|
| `CorpusContentEngine` reindex: Swift `reindex(now:laneScope:)` and `reindex(now:budget:laneScope:progress:)`; Rust `reindex`, `reindex_with_budget`, `reindex_with_budget_reporting` | the model ID of every trainable slot |
| `CorpusContentEngine` young-basis settle: Swift `settleYoungBasisIfGrown`; Rust `settle_young_basis_if_grown` (it runs the reindex pass) | the model ID of every trainable slot; it publishes only its selected (young, grown) models and ends the other trainable shadows before its pass |
| `ScopedLSAIndex.buildWingLSA` / `ScopedLsaIndex::build_wing_lsa` | `lsa-v1/<wing>` of the request |
| `ScopedLSAIndex.reclaimEstateLSA` / `reclaim_estate_lsa` | `lsa-v1` |
| `RoomTopicStore.build` | `nmf-v1/<room>` of the request |

`reclaimEstateLSA` / `reclaim_estate_lsa` takes a reclaim only when `lsa-v1` has a building
shadow, a provider row, or a decodable serving vector (SynapseKit `hasServingVectors` /
`has_serving_vectors`). That last read ignores undecodable rows and takes shadow admission, so
while another shadow mutation holds admission it raises SynapseKit's shadow-busy refusal before
any shadow is begun; CorpusKit returns that refusal unchanged (ADR 0306).

One reindex pass runs at a time per engine. A reindex, and a direct `trainTrainableSlots` /
`train_trainable_slots`, wait for a running pass on the same engine (a reindex or the young-basis
settle) to end; a reindex waits before its Find step, and neither refuses for it. The first-ingest
train outside a pass (a direct ingest, or a drain that meets an untrained slot) waits on the gate in
the same way and checks again once it holds it, since the pass it waited on may have trained the slot;
inside a held pass it takes no gate and trains only that pass's own slots. The young-basis settle does
not wait: it skips its retrain while a pass runs, and the growth stays owed to the next settle. A
progress callback must not start a reindex, a direct train or an ingest into an untrained slot on the
same engine: each would wait on the gate its own pass holds.

- *Find.* The job's first act, before any budget, cohort, floor or
  cancellation check, is `buildingShadowGenerations()` /
  `building_shadow_generations()`. It keeps the entries whose model it owns and
  never acts on a shadow of any other model.
- *Resume.* A job that goes on to publish does not call
  `beginShadowGeneration` for an owned model that already has a building
  shadow G. It resumes G: it first discards what the unfinished attempt wrote
  (the engine empties G with `replaceModelVectors(modelID:_:)` /
  `replace_model_vectors` and an empty set; the providers replace G's vectors
  and delete their own `<model>@G` reference and coverage rows before writing
  them), writes the build into G, which SynapseKit routes to the registry
  shadow (B-16), and publishes G. No owner records which rows an unfinished
  attempt completed, so a resumed build re-derives every row: resumption keeps
  the generation and its registry row, never the attempt's rows. An owned model
  with no building shadow begins one as before.
- *Abandon.* A job that ends without publishing abandons every owned building
  shadow with `abandonShadowGeneration` / `abandon_shadow_generation`: the
  orphan it found and any shadow it began or resumed. This covers every exit:
  a budget or document-limit skip, a cancellation, a refused, below-floor or
  changed cohort, and every error after a begin or resume (the original error
  is the one returned).
- *Observable result.* When any owning job returns or throws,
  `buildingShadowGenerations()` lists none of its models. A completed job that
  found an orphan at G publishes G (serving generation G, not G+1). An
  unfinished job leaves the serving generation where it was and the orphan's
  rows deleted.
- *Engine limit.* While an orphan is building, the engine's ingest writes for
  that trainable model route into it, and their coverage rows say covered. A
  completed reindex re-embeds every active record into G, so nothing is lost.
  An abandon on a skipped reindex deletes those rows while their coverage rows
  remain, until the next completed reindex re-embeds them. The young-basis
  settle does not heal this. This is recorded here, not fixed.
- *Attached bootstrap exception (pending; B-14, 6.1.0).* A late stale-token
  refusal of the attached full reindex bootstrap is the one path that returns
  while its owned building shadows remain. After the mismatch it writes nothing
  more. The shadows stay for the next held `mootx01 upgrade` run, whose first act
  is the find step above and which then resumes or abandons them under these
  rules. The observable-result rule above does not apply to this path. Every
  other exit is unchanged, including an ordinary failed reindex, which abandons
  every owned building shadow.

**B-25 (a retrain is owed, not inferred):** `basisRetrainOwed()` /
`basis_retrain_owed()` answers whether a caller that asks should retrain. Per
trainable slot, in order, it answers true when the slot has never been
trained; when it has no persisted basis; when it has no counts row under its
current (model_id, model_version) key (S-158: owed whatever the growth, with no
growth threshold in between, because the next train attempt is a restore miss
and retrains from the corpus, B-22 guard 2); or when the indexed document count
has grown, since the slot's basis was trained, by at least
max(`basisRetrainGrowthFloor` 25, `basisRetrainGrowthFraction` 10% of the
trained count). A read; it trains nothing, writes no marker and never runs on
the engine's own initiative. Its cost does not grow with the estate: the
trained count comes from the basis metadata table alone
(`BasisStore.trainedChunkCount` / `trained_chunk_count`, one row of
`corpus_provider_basis_meta`, below), which never touches a basis part row; the counts-row presence
is a column-projected read of the `model_id` column, limit 1, that never loads
the counts payload (internal `hasCountsRow` / `pub(crate) has_counts_row`); and
the indexed count is one `COUNT(*)` over `corpus_index_state`
(`CorpusIndexStateStore.activeIndexedCount` / `count_excluding`), so a status
poll every half second stays cheap on a 24,000-document estate. Because it
reads presence only, the poll does not detect a counts row that holds the
invalidation sentinel or a stale codec frame; a train attempt does (B-22
guard 2). The same metadata-only basis read serves the settle gate, the
per-document growth gate and the bootstrap presence checks. A settle asks twice: an
unlocked pre-check, so a settle with nothing owed takes no reindex pass gate, and
the answer under the gate, which decides. An estate whose trained slot lacks its counts row now answers true where
an earlier build answered on growth alone; every other estate answers as before.
The drain finisher asks it after every import on a stdio serve (GENIUSLOCUSKIT_SPEC
"Who asks for the retrain"). Both ports answer the same for the same corpus.

*Basis metadata table.* `corpus_provider_basis_meta`, owned by `BasisStore`
(kit "CorpusKitBasis"), holds one row per `(model_id, model_version)`:
`trained_at` (TEXT ISO8601) and `trained_chunk_count` (INTEGER). Every basis upsert
writes it in the same transaction as the part rows, and a basis delete removes
it with them. A read of the part rows' own `trained_at` or `trained_chunk_count`
is not a metadata read: those columns sit after the `basis` BLOB, so SQLite walks
the BLOB's overflow pages to reach them, and a search queued behind that read on
the same connection waits until the walk ends. This is a cost, not isolation.
CorpusKitBasis schema v5 adds the table; its
4→5 hop fills one row per stored basis from part 0 and runs only in
`mootx01 upgrade`, behind the upgrade firewall (ADR 0203, ADR 0213). Both ports
(ADR 0221).

*Reading a basis during a publish.* PersistenceKit does not gate reads: on SQLite
and InMemory, a read sees an open transaction's uncommitted writes
(PERSISTENCEKIT_SPEC § 5, "Reads are not gated"). A basis upsert
deletes the part rows and then writes the metadata row and the new parts in one
transaction. So `BasisStore.load` / `load` runs inside a PersistenceKit
transaction, in both ports. It then waits for an open publish, and never returns
a missing basis or a truncated blob mid-publish. The trained count
(`trainedChunkCount` / `trained_chunk_count`) reads the one metadata row, which an
upsert replaces in place and never deletes. A plain read sees the old count or the
new one, so the count read takes no transaction and the status poll does not
queue behind writes.

**B-23 (legacy unscoped LSA retraining runs over the whole estate):** a trainable basis is
learned from every active document, every time; the product never caps,
samples, or skips documents in a retrain, because the projection is wrong for
any document the basis never saw. The `RetrainingBudget` the production
boundary passes is a backstop against the absurd, not a working limit:
10,000,000 documents and 24 hours, hardcoded in GeniusLocusKit with no settings
key, plus cooperative cancellation for shutdown. Jacobi runs its fixed 30
sweeps. Reaching a backstop skips the attempt, keeps the serving provider and
persisted basis untouched, and is logged as LSA-degraded; the estate ping
declares an estate at the document backstop degraded. All provider
preparations finish before any provider is committed; one skipped provider
aborts the whole attempt so a deadline cannot publish mixed bases.

**B-28 (distributional pooling):** the embedding a Random Indexing, PPMI,
or NMF provider produces for a text is ONE function applied to documents at
index time and to queries at recall time:
- RI and PPMI: the DISTINCT terms of the text (UTF-8 order), each weighted by
  its smoothed IDF `max(0, ln((N+1)/(df(t)+1)))` fitted over the training
  documents, summed over the term's context vectors, L2-normalised, the
  component along the unit corpus-mean direction removed (`u − (u·m̂) m̂`),
  L2-normalised. The corpus-mean direction is
  `l2Normalize(Σ_t df(t)·idf(t)·vector(t))` (the direction of the mean raw
  document vector under the same binary term weighting) a closed form over
  the maintained counts, so the counts path (B-22) fits the identical bytes.
- NMF: the term-document matrix and the text vector both carry
  `ln(1+tf)·idf`; the fold-in through the pseudo-inverse of W is
  L2-normalised, the unit mean of the training documents' fold-in vectors is
  removed, and the result L2-normalised.
- The IDF table and mean direction are FITTED STATE: they are produced by
  `finalize()`, serialized in the basis blob, and reconstructed with it. A
  reconstructed provider pools exactly as the trainer did (round-trip law).
- A text whose matched terms all carry IDF 0 (every term appears in every
  document: a one-document corpus is the degenerate case, matching LSA's
  all-zero SVD) pools to NO SIGNAL: `embedFloat` returns `[]` and `embed`
  returns the zero engram, an opt-out distinct from the all-OOV vocabulary
  miss. A trained but unfinalized RI or PPMI provider reports no basis.
- Why: the plain token sum every family used before pointed every document
  at the corpus mean (mean pairwise cosine 0.999 RI / 0.955 PPMI / 0.990 NMF
  on a 13,817 drawer estate; dense-only nDCG@10 at chance). IDF weighting
  removes the shared terms' contribution; mean-direction removal removes the
  shared component that survives it; doing both to documents and queries
  alike is what lets a document's own opening sentence find the document.

**B-29 (basis format-version gate and migration):** the shared basis format
version (`basisFormatVersion` / `BASIS_FORMAT_VERSION`, currently 2) is the
version byte of every basis and counts blob frame. Every reader refuses a
blob of any other version with a structured decoding error: a v1 blob is
never decoded as if it were v2. At open, the corpus compares each persisted
basis frame with the frame the fresh provider writes (`BasisBlobFrame` /
`basis_blob_frame`): a stale-version basis opens the slot UNTRAINED (its
basis digest is the untrained sentinel; an error-level log names both
versions) and a stale-version counts row restores as `false` (the sentinel
contract of B-14). The estate stays openable; the stale vectors are never
matched against queries pooled the current way, because the slot embeds
nothing until it is retrained. The retrain is CorpusKit's retrain queue duty
(train the untrained slots from the estate's content, then re-cover every row
under the new basis digest), never an open (ADR 0203): an open trains nothing
and writes nothing for an untrained slot; it serves that slot as untrained and
the slot's work stays owed. `mootx01 upgrade` queues the duty for any estate
whose `corpus_provider_basis` rows carry another version (the dense-pooling
step's disposition, MOOTX01_CLI_SPEC Upgrade steps under ADR 0203); the
slow-drain queue runs it after the upgrade, and `--offline` drains it inside the
upgrade and then verifies that no row of another version remains. Idempotent:
once every row is current the duty finds no work. Status: on develop the open
reconciles and trains untrained slots (`Corpus+Providers.swift:121-126`) and the
upgrade runs the convergence as its own step; the ADR 0203 conversion moves both
to the queue duty.

**B-14 (incremental maintained counts):** each trainable provider has a
published raw-statistics base in `corpus_provider_counts`. Standalone `Corpus`
may replace that base at bounded ingest/reindex publication points. Attached
`CorpusContentEngine` MUST NOT serialize the full base for each canonical
content change. It writes an idempotent row to
`corpus_provider_count_references`, keyed by provider generation and canonical
content identity. In the same transaction it publishes that reference, the
corresponding content checkpoint, and the `doc_count` / `vocab_size` anchor
columns. The row stores identity/revision/digest metadata only: never canonical
text, tokens, or passages. A new identity increments the document anchor once;
a changed digest refreshes the existing identity reference, folds its text for
novel vocabulary, and MUST NOT increment the document anchor; an identical
digest is an idempotent no-op. Both anchors are nondecreasing. Open reconstructs
the working accumulator from the frozen base counts blob plus canonical-source hydration of
pending references, then restores the stored anchor columns as the governor's
durable authority. A provider retrain/publication atomically replaces its base,
publishes matching anchors, and deletes only that provider generation's
subsumed references.

The accumulator remains separate from the serving provider, so vocabulary
growth cannot desynchronize a frozen LSA/NMF basis. LSA/NMF bases still derive
TF from the canonical corpus during refactor; RI/PPMI retain their full additive
base state. `Corpus.maintainedVocabAnchor()` exposes the
maximum maintained vocabulary across trainable slots. The autonomic governor's
auto-reindex trigger (NeuronKit) fires on VOCABULARY growth
(`max(floor, ceil(fraction × lastReindexVocab))`, defaults floor 25 / fraction
0.10) reading that anchor, replacing the prior +25-index-unit gate. The counts codec
is byte-identical across ports (the provider owns it via the
`TrainableEmbeddingBasis` counts seam).

The base and reference tables are intentionally retained in attached GLK
estates, except that the upgrade's owner entry (retired-key counts, below) deletes a retired base row it positively owns when no reference row points at it. Neither is a second content store: the base is provider-specific
derived statistics and the reference table is identity metadata. Reopen
conformance proves that the maintained vocabulary anchor and threshold decision
are restored before serving, that same-digest replay is idempotent, that
revision/remove/re-add paths do not double-count a canonical identity, and that
queued and direct-feed revisions use the same admission authority.

**Counts invalidation on migration.** `INVALIDATED_COUNTS_SENTINEL` / `invalidatedCountsSentinel` is a defined empty byte slice (Rust) / empty `Data` (Swift) on `CorpusProviderCountsStore` in both ports. It means "counts invalidated, rebuild from zero." An upgrade step that writes this sentinel does so for every row. That step is a hop inside `Corpus.migrate`, in both ports, gated on the counts store's version: it runs when the stored `CorpusProviderCountsStore` version is below 4 (not only at 3, so a store that reached 4 without a clear is still cleared) and never at 4. In one transaction it clears the vocabulary rows, writes the sentinel to every counts row and stamps the counts store at 4, so a current store runs no clear. The same hop enqueues the counts rebuild as CorpusKit's reindex queue duty (`{"kind":"full_reindex"}` on stream `reindex`, with the `corpus_reindex_required` manifest key); it never runs the rebuild inline. On a store that carries no
LocusKit manifest (a standalone Corpus store), the hop writes the sentinel and enqueues `full_reindex` without the
manifest key: the sentinel alone forces the rebuild on the first train (Reindex latch, below), and CorpusKit never
declares another kit's table (S-220). With LocusKit present the latch is unchanged. The hop is done only when its
enqueue has committed. At open, a standalone store whose counts store is below 4 is refused as any older store is
(I-20a), with the text naming `mootx01 upgrade`; no new flag (ADR 0299). So the hop and its enqueue stay together, `Corpus.migrate` (Swift `upgradeCorpusSchema`, Rust `upgrade_corpus_schema`) takes the caller's QueueKit handle as an argument, typed to QueueKit's public interface, and GeniusLocusKit's `continueUpgrade` passes it on from `mootx01 upgrade`, which supplies it and makes no CorpusKit upgrade call of its own (ADR 0211, ADR 0218). `mootx01 upgrade` keeps no counts step of its own (ADR 0209). Status: on develop the clear is mootx01's Rust-only `corpus-counts-migration` step, which runs after the convergence hold on every upgrade, and the routine takes no queue. The retired-key counts entry (below, after the reindex latch) writes no sentinel and forces no retrain (S-150). Writing the sentinel preserves the `doc_count` and `vocab_size` monotone anchors, which the migration is required to retain. `restore_counts_into` / `restoreCounts(into:)` checks for the sentinel before any provider decode, before the v4 term-row branch, so that surviving term rows from a prior schema generation cannot cause the provider decoder to receive an empty header. An empty blob causes the method to return `Ok(false)` / `false`. A non-empty but undecodable blob propagates `DecodingFailure` / throws: real corruption must fail loudly and is not silenced by this path. Both ports share the predicate through `is_invalidated_counts` / `isInvalidatedCounts(_:)` so the writer and reader cannot drift independently.

**Sentinel-preserving flush.** `persist_counts_into` / `persistCounts(provider:into:)` skips writing when the provider's maintained vocabulary is empty AND the stored row for that key carries the sentinel. Without this guard, a flush on a just-migrated estate (whose live accumulator is empty) would serialise a valid empty-state blob over the sentinel, erasing the "rebuild from zero" signal. The restore path would then return `true`, the caller guard would not fire, and a zero-vocabulary basis would be published over the trained basis the migration preserved. The guard tests `counts_vocabulary_size` / `countsVocabularySize` first (in-memory, no I/O); the storage read occurs only when that size is zero.

**Restore miss on an established basis (S-158).** Three states of the counts row are one restore miss: a missing counts row on an established basis (digest set, basis row present under the current key), a row holding the sentinel, and a row carrying a counts frame of another codec version (B-29). The counts-path guard (B-22 guard 2) routes all three to the full corpus retrain, forced or not; a non-forced train no longer skips such a slot. There is no growth-gate threshold in between, and no durable marker: the check only reads, so the miss is re-detected on every attempt until a training publication writes the counts row. The guard and `restoreCounts(into:)` / `restore_counts_into` use one store predicate (internal `restoreMisses` / `pub(crate) restore_misses`), so they cannot disagree. The owed check (B-25) answers true for the first state from a column-projected presence read; it does not see the sentinel or a stale frame, which a train attempt detects.

**Reindex latch.** The upgrade migration calls `reindexRequired(queue:storage:now:)` (Swift, a free function in `reindexRequired.swift`) / `reindex_required` (Rust, `reindex_latch/reindex_required.rs`). That call writes the key `corpus_reindex_required` (`reindexManifestKey` / `REINDEX_MANIFEST_KEY`) into the estate manifest and enqueues a `{"kind":"full_reindex"}` marker job on the `"reindex"` stream (`reindexStreamID` / `REINDEX_STREAM_ID`). The caller has LocusKit's schema (its `manifest` table) open on the storage and QueueKit's schema open on its queue storage; CorpusKit never declares another kit's table (S-220). A failed pending-count read on the queue is propagated in both ports, never read as nothing pending. Neither `Corpus` nor `CorpusContentEngine` reads that manifest key directly. The rebuild occurs when the counts-path guard finds a restore miss (the predicate under which `restoreCounts` / `restore_counts_into` returns false) and routes to the full corpus retrain: the outcome the sentinel and the sentinel-preserving flush together guarantee on the first train attempt after migration, forced or not.

**Retired-key counts entry (owner upgrade operation, 4.1.0; S-150, S-155).** `CorpusProviderCountsStore` exposes two owner operations in both ports for the upgrade's counts step: `inspectRetiredLegacyCounts` / `inspect_retired_legacy_counts` and `deleteRetiredLegacyCounts` / `delete_retired_legacy_counts`. The current random-indexing provider keys its rows at `@1.1.0`, and restore loads only by the exact current key, so current code never reads the retired keys `random-indexing-v1@1.0.0` and `lsa-v1@1.0.0` (S-150). The operations remove only the stock rows a stable release wrote under those keys. This version adds the operations and does not claim that the migration has run: no production caller invokes them yet.

*Ownership.* A row is owned only when all of these hold. Its key is exactly a retired stock key. Its counts blob is a complete stock historical frame: the four magic bytes `RICT` (random indexing) or `LSAC` (LSA), then one codec-version byte `0x01`, with no trailing bytes. The frame passes full validation: bounds, UTF-8, unique and ordered keys, shape, finite floats, dense indices, and complete consumption. Its embedded identity matches the key. Its embedded seed is the exact stock seed: `0x5249_5F56_315F_4D58` with its 2048 `f32` vectors for random indexing, and `0x4C53415F56315F4D` with its document count and term-to-dense-vocabulary index map for LSA. A key, a magic prefix or an embedded string alone never establishes ownership. The check is a private, frozen validator used only by these operations. It is not a runtime decoder, a compatibility reader or a fallback. Byte-identical custom data under the same key cannot be told apart from a stock row, so the operations never claim that every row under a stock key was written by the stock writer; such rows are judged by the same rule. The positive fixtures are synthetic. They were generated from the source grammar of the stable v1.0.40 writers at 06574f2c377ef384cf814bb99286abd70dc860cd, which is the validation authority for the grammar. They are not a record of customer execution or of stock training, and the historical binary was not run.

*Preserved rows.* A row whose counts value is a BLOB is classified from its bytes and never fails the upgrade, whatever those bytes contain. Such a row is preserved and reported when it is: the current generation; replacement, foreign and checkpoint rows; the empty-bytes sentinel; unknown, custom and seed-mismatched identities; malformed, truncated and ambiguous frames; and mixed rows. PPMI and NMF rows are preserved as well, because no proof exists that no reader consumes them. A valid zero-term stock frame is eligible. A row whose `model_id` or `model_version` is not TEXT, or whose counts value is not a BLOB, is not preserved: it is a fatal error (see *Errors*).

*Inspection.* Inspection writes nothing. It returns one observation per raw counts row, whatever its key, in key order: the UTF-8 byte order of `(modelID, modelVersion)`. Each observation carries the raw count of exact-generation reference rows and the count of retired basis rows, including for preserved rows. An inspection result is not authority to delete. The isolation differs by port. Swift `inspectRetiredLegacyCounts` reads the three tables directly from the storage row store, without a transaction, so its result is a diagnostic and not an atomic snapshot. Rust `inspect_retired_legacy_counts` runs in one Serializable transaction, as deletion does; on SQLite that transaction holds the writer lock. Neither port writes data during inspection.

*Deletion.* Deletion runs in one serializable transaction. It re-reads every counts row inside the transaction and reclassifies each retired-key candidate there. It then counts, by the exact-generation predicate, every reference row of the candidate's generation, including reference rows whose content, revision, digest, timestamp or extension fields do not decode. Any reference row makes the candidate mixed: its counts row and its references stay unchanged, and the outcome is reported with the key and the reference count, not as an error. A candidate with no reference rows is deleted by its exact two-column key, `(model_id, model_version)`. The affected count must be exactly one, and absence is verified in the same transaction. A failure of the read, the delete, the verification or the commit rolls back the whole transaction. A repeated delete finds no row for the removed key, changes nothing and reports no observation for that key; every other row is still reported. No inspection result authorizes a deletion.

*Mutation boundary.* The operations never delete or change reference rows, the v4 term payload, dictionary or vocabulary data, vector rows, coverage, the queue, the manifest, the schema, canonical content, or the metadata, extension and anchor columns of surviving rows. Basis rows are not parsed or deleted; the count of retired basis rows is reported only. The operations write no sentinel, schedule no retrain and touch no reindex latch.

*Errors.* A missing required table (`corpus_provider_counts`, `corpus_provider_count_references` or `corpus_provider_basis`) is a fatal typed `storeUnavailable` / `StoreUnavailable` naming the phase and the key. So is any failure of the operation's own read, delete, verification or commit, and any counts row whose `model_id` or `model_version` is not TEXT or whose counts value is not a BLOB. A projected read that cannot return every counts row is fatal as well. An unowned or mixed outcome is never an error and never fails the upgrade.

**B-14 accounting bootstrap and foundation (6.1.0; S-277, S-278, S-281, S-283, R-312, R-313):** an attached estate's accounting journal starts at a bootstrap epoch, which the full corpus-path reindex establishes. This block states what is implemented, what is pending, and the contract the pending entries must meet.

*Implemented in both ports.* The helpers are internal; the typed guard is a public enum case. No public bootstrap signature exists. The foundation is:

- the `CorpusKitIngestWork` v1 declaration, three local, nonreplicated, metadata-only tables (below);
- the structural marker reader, which reads the estate marker without writing;
- the checkpoint and accounting snapshot readers, which run inside the caller's transaction;
- the pure accounting frames and exact comparison (below);
- the pure checked epoch successor;
- the typed guard `ingestAccountingMaintenanceRequired` (§ 6);
- the counts and basis restore, load and reset seams that take the caller's row store.

The public signatures and the behaviour of every existing verb are unchanged.

*Pending, not implemented.* No public bootstrap or context API exists. Not implemented: journal initialization, any accounting writer, the shared-token advance, an epoch allocator, the READY publisher, the resident acknowledgment, the standalone legacy bootstrap entry and the legacy writers. The foundation is not a concurrency fence: nothing in this version advances the journal token or serializes writers. A structurally ready marker proves the marker's shape only; it does not prove that a resident index was installed. No shipped path bootstraps an estate yet.

*Declaration.* `corpus_ingest_work` is keyed by `chunk_id`. It holds the canonical lowercase hyphenated UUID, the source ID, the existing 16-byte HLC stamp, the original write instant (ISO8601 TEXT), the admission epoch and sequence (positive), a requirements bitmap (bit 0 keyword, bit 1 per model), a lifecycle bitmap (exactly one of bit 0 held-live or bit 1 retired-erased), and the keyword epoch and admission sequence (non-negative). `corpus_ingest_model_work` is keyed by `chunk_id`, `model_id`, `model_version` and `accounting_epoch`. It holds the representation bitmap (binary, dense; at least one set), the requirements bitmap, the basis generation, the nullable basis digest and codec identity, the derived bitmap and sequence, and the payment bitmap, paid sequence and payment revision. Its derived bits are a subset of its representations, and its payment bits are a subset of its requirements. `corpus_ingest_checkpoints` is keyed by `scope_kind` and `resource_id`. It holds the bootstrap version, accounting epoch, revision, last admission sequence, maintenance state, model-version and snapshot blobs (both NOT NULL; an unbootstrapped snapshot is a zero-length blob), and the update instant. Integers are signed 64-bit, timestamps are ISO8601 TEXT, and every column is NOT NULL except the named nullable ones. There are no indices beyond the primary keys and no migration ladder. Unknown v1 bits are rejected. The tables hold no canonical text, no hash of destroyed text, no stored Boolean and no composition-owner column.

*Row validation.* Work keyword epoch and sequence are both zero or both positive, with sequence no greater than admission sequence. Model-work accounting epoch and admission sequence are positive. Model requirements use bit 0 for counts payment and bit 1 for resident installation; representations and derived state use bit 0 for binary/index-0 and bit 1 for dense/index-1; payment uses bit 0 for counts applied and bit 1 for resident installed. Derived sequence is zero exactly when no derived bits are set; otherwise it is positive and no greater than admission sequence. Paid sequence and payment revision are zero exactly when counts-applied is unset; otherwise both are positive, with paid sequence no greater than admission sequence. Older paid and derived evidence may retain lower sequences after readmission. Positive basis generation requires a nonempty digest; generation zero requires NULL. Counts-required rows need a nonempty codec identity; other rows may have NULL. These are explicit validator checks, not extra SQL constraints or payment writes.

The declaration is not part of the attached profile. Before reading an existing accounting schema, the caller must register its declaration on the same storage handle through the existing-schema path. No production open registers it in this version. The readers below never register, create or migrate it. The tables are local and nonreplicated because they appear in no explicit table list of the sync manifest, which is the only nonreplication mechanism. The declaration adds no replication flag and no manifest entry.

*Structural marker reader.* The reader checks the storage's public schema ledger version (`schemaLedgerVersion` / `schema_ledger_version_for`) for the declaration's kit. An absent ledger or version 0 means bootstrap needed, decided without a row query. Version 1 reads the estate marker structurally. Any other version is `decodingFailure`, and so is a malformed marker. A missing or undeclared table and an I/O failure are errors that keep their underlying storage classification, per port (§ 6, R-220). None of them is read as needed or as ready. The reader issues no schema ensure, open, table-existence probe, transaction or write.

The marker is the estate row, `scope_kind` `estate` and `resource_id` empty, with `bootstrap_version` 1, a positive accounting epoch and revision, and `maintenance_state` `ready`.

*Checkpoints and snapshots.* The estate row is keyed `(estate, "")`. Each model row is keyed `(model, MODEL_ID)`: one row per model ID, not per model version or composition. An unbootstrapped estate has zero counters. Building, durable and retired states carry bootstrap version 0 with a positive epoch and revision; ready carries bootstrap version 1. Retired model rows keep their high-water marks. Model rows carry a last admission sequence of 0, and estate rows carry empty bindings. Malformed state, counter, null or frame values are `decodingFailure`. Orphan work or resource rows without an estate row are `decodingFailure` and never a reason to reseed. The accounting snapshot reader reads every model row, retired high-water rows included, inside the caller's transaction. An unbootstrapped estate or model returns the guard, never an empty authoritative snapshot. A stored snapshot is not a shortcut to a current token.

*Epochs.* The first admitted maintenance epoch and revision is 1. Nothing initializes them on schema creation or open. Committed high-water marks are never reset, reused or wrapped. The pure successor maps 0 to 1 and MAX-1 to MAX. MAX itself returns the guard before any mutation, and a negative value is malformed. A rolled-back candidate is not authoritative. An interrupted epoch that was committed stays consumed. The successor is arithmetic only and reserves nothing. It is not the chunk clock's permanent `counterExhausted`.

*Frames.* The model-version map frame (`CIMV`) and the checkpoint frame (`CIAT`) carry accounting metadata only. They are not canonical-source snapshots and not text hashes. Both are versioned binary frames with a four-byte ASCII magic and version byte 1. Integers are little-endian: 32-bit counts and length prefixes, and 64-bit epochs and revisions. Strings are UTF-8 with a 32-bit length prefix. Model versions are ordered and compared as raw UTF-8 bytes, not by Unicode canonical equality. Entries must be strictly increasing and unique, and each frame must be consumed exactly. Lengths are bounded before allocation and before narrowing. Invalid UTF-8, truncation, trailing bytes, unsupported versions and duplicates are `decodingFailure`. Exact comparison of expected and current typed accounting snapshots returns the guard on any identity, membership, binding or counter mismatch; it does not read storage or compare historical stored frames.

*Counts and basis seams.* The counts restore, load and reset paths and the basis load and reset paths accept the caller's row store internally. The whole reset runs in this order: references, counts, v3 vocabulary, v4 dictionary, v4 payload. The seams keep the sentinel, stale-frame, corruption, v4-to-v3-to-blob fallback, nil and deletion behaviour of the public methods. The public methods keep their signatures, and the seams open no transaction of their own. A whole reset is not permission to clear a slot another contributor still uses. No schema or codec changes.

*Attached bootstrap contract (pending).* Nothing below is implemented. It is the contract the entries must meet before they ship.

1. **Route.** A GeniusLocusKit attached estate bootstraps through the content engine's full corpus-path reindex over its canonical source. It does not use the keyword-only path, the counts fast path or a chunk scan. A standalone 1.0 store bootstraps through the legacy `Corpus` full corpus-path reindex, which is pending. The upgrade step picks the route by estate kind. An estate with both writers on one storage either has a bootstrap that covers both or returns the guard. No such estate ships, so the guard is the whole mixed-case behaviour today.
2. **Place.** The entry runs only inside the estate phase of `mootx01 upgrade`, which holds the resident writer quiesced for the whole run (MOOTX01_CLI_SPEC). Called outside that hold, it returns the typed guard before any write. Opening an estate never bootstraps and never rebuilds.
3. **Cohort.** The cohort is the source's active content IDs and their current records, read over the same storage the hold covers. Under the hold that set is closed. No change feed, closed-snapshot API or historical reconstruction is needed. Membership before the bootstrap is UNKNOWN. No earlier count is classified as paid or unpaid, and no destroyed text is reconstructed. A capture made outside the hold goes through the encode queue and is indexed after the bootstrap.
4. **Shared-token fence.** The bootstrap reads the shared journal token before its first write. Each of its own mutations runs in its own transaction. It checks that the token equals the value its previous step left, writes, advances the token, and carries the exact new value forward. Publication checks that the value is unchanged. A mismatch at any step means another writer ran: the bootstrap returns the guard and makes no further write. It never rebases to a newly read token. Every relevant engine mutation and legacy writer advances the token. Physical removal (`rebuildAfterPhysicalRemoval`) takes the same check before its first delete.
5. **Late stale refusal.** A token mismatch after staging has begun writes nothing more. The owned building shadows stay for the next held `mootx01 upgrade` run, whose B-30 admission resumes or abandons them. The upgrade step fails and is rerun. This is the narrow exception recorded in B-30. An ordinary failed reindex still abandons its shadows.
6. **Initial refusal before reservation.** An absent hold or a model-slot contributor the operation cannot account for is refused before an epoch is reserved, with zero writes. A later token mismatch instead follows rule 5: earlier committed staging remains, but no further write is allowed.
7. **Contributor accounting (R-312).** A bootstrap, reindex or teardown replaces a model ID's provider slot (counts, v4 term payloads and basis) only when it accounts for every row in it, from every composition. The slot is one resource per storage per model ID, across compositions and model versions. Protection is per model ID, not an instance lock and not a sequence allocator. Otherwise the operation returns the guard and writes nothing. It never removes another contributor's slot. No owner column, namespace or exclusion guard exists or is added. A teardown by one composition never deletes a slot another composition still contributes to.
8. **Publication and marker.** A publication from the engine runs after its own transaction has ended. Publishing from inside a caller's open transaction is a documented caller error (INTERFACE, accounting bootstrap section). The completed marker is written last. It is written only after every required obligation has succeeded, the durable publication has validated, and SynapseKit has reported the resident publication installed (R-313). A failed required obligation leaves no ready marker, and a failed bootstrap writes none. The acknowledgment depends on SynapseKit's installed-success contract, which is pending.
9. **Handoff.** The upgrade step awaits this entry. A failed step fails the upgrade, and a rerun repeats the whole sequence.

**B-31 (the encode drain barrier waits on progress, not elapsed time):** `awaitIngestDrain(timeout:)` (Swift; `timeout` defaults to 30 seconds) and `await_ingest_drain_within(window)` (Rust) block until the encode stream holds no pending or in-flight job, then publish the resident vector index. The Rust `await_ingest_drain()` is the same wait with a 30-second window. The window bounds the wait without observed progress, not the total duration of a batch. The window restarts when either the queue's outstanding count reaches a new low (QueueKit's rule) or the engine's drain progress advances: a job completes its per-job work, or a batch phase completes (indexing, the checkpoint commit, `onEncoded`, the young-basis settle). Progress is observed only at those boundaries. At each busy-failed pass, the engine records its current progress counter as the busy-failure watermark, including when preparation succeeded but a late postings flush or checkpoint/counts commit failed busy. When a wait attempt's window runs out, counter movement starts a fresh full window only if the counter differs from the attempt's starting mark AND is beyond the most recent busy-failure watermark: only ticks after that failure count. A later busy-failed pass invalidates all preceding ticks, not just that pass's ticks; non-busy failures are unchanged. So one job's work or one batch phase that by itself runs longer than the window can still time out if a complete wait attempt observes neither a new queue-depth low nor counter movement. A busy-store deferral, and a job held back behind a busy job for the same content, are not progress. A drain that meets an untrained slot waits on the reindex pass gate (B-30), which is not progress either, so a wait can throw `drainTimeout` while a long reindex holds the gate. A window with no progress throws `drainTimeout(pending:inFlight:)` (Rust `DrainTimeout { pending, in_flight }`) carrying the stream's depths; the store is busy, not unavailable. The engine's progress counter is process-local and not persisted, so a drainer in another process does not move it. The legacy `Corpus` waiter re-arms on the queue's outstanding count alone, so a single batch that outlasts its window times out there. In every waiter, any other queue error ends the wait at once and follows the lower-kit error rule in § 6 (R-220). A claim gate (B-32) refusing the drain worker's passes is not progress, so the window runs while the gate stays closed. A batch whose settle the claim gate skips (B-32, "Ask before each settle") still ticks at its end: the batch was indexed, committed and replied, and only its settle is owed. The owed settle, when a later idle pass runs it, ticks no progress: it is the same settle deferred, and its batch already ticked.

**B-32 (the drain loops ask the claim gate first):** CorpusKit's three queue drain loops, in both ports, may be
given a claim gate: the engine's content drain loop, and the `Corpus` encode (ingest) and import drain loops. The
gate is QueueKit's `QueueClaimGate` (QUEUEKIT_SPEC B-11), with its one question: may a claim start now.
CorpusKit knows nothing of what answers it.

- **Binding.** The gate is bound when the engine or the `Corpus` is built. Swift takes an optional `claimGate:`
  parameter, default nil, on `CorpusContentEngine.init(storage:configuration:source:models:frozen:claimGate:)`,
  `Corpus.init(storage:models:claimGate:)` and `Corpus.init(storage:model:claimGate:)`. Rust takes
  `CorpusContentEngine::with_claim_gate(self, Arc<dyn QueueClaimGate>)` and `Corpus::with_claim_gate`. A loop
  given no gate drains as § 11 says. A read-only engine (Swift `frozen: true`, Rust `open_readonly`) is given no
  gate: it claims and writes nothing, so it has nothing to gate.
- **Ask first, write nothing.** Each pass of a gated loop asks the gate before it does anything else: before
  the drain lease is taken, refreshed or reclaimed, before any queue call, and before any write. When the
  pass-start ask answers no, the pass claims nothing and writes nothing (the lease included), with one exception: a worker that
  still holds the drain lease releases it on its first refused pass. That release is its only write; while the
  gate stays closed, it writes nothing more. So a peer drainer never waits out the lease TTL behind a worker
  that has stopped heartbeating (QUEUEKIT_SPEC: a lease is heartbeated until it is released). The next pass the
  gate allows takes the lease again as § 11 says. Every job stays as it was, and the loop asks again after a
  200 ms pause, or stops at once if it is told to stop. The gate is never asked while a lock or a transaction is
  held, so a release never falls inside a batch.
- **Ask before each settle.** The content drain worker's claimed batch asks again after its commit and its
  `onEncoded` callback, before its young-basis settle. A no skips only that settle: the batch is replied as usual
  and its instant is kept as the owed settle. The worker's next idle pass runs the owed settle (with
  `requireIdleInFlight` true) before the resident-index publish, and asks the gate first: a no keeps it owed.
  The owed settle stays owed while the store is busy or another reindex pass holds the pass gate, and is cleared
  when it answers (retrained, or no slot owed) or on any other error, which is logged once. It is held in memory,
  so a worker that exits drops it and the next settle retrains the growth. The ask is never made while a lock or
  a transaction is held. Explicit drains pass no gate, so their settle runs whatever the gate says.
- **Explicit drains and barriers are not gated.** A drain a caller asks for (Swift `drainIngestQueueOnce`, and
  each port's twin) runs whatever the gate says. The barriers, the engine's and the `Corpus`'s
  (`awaitIngestDrain(timeout:)`, `await_ingest_drain_within`, `await_ingest_drain`), only observe the queue's
  depths: in both ports, a barrier claims no job and drains nothing itself. A refused pass is not progress for
  them (B-31). So the gate is
  bound on the engine and the `Corpus` only, never on the PersistenceKit queue backend, because a gate on the
  backend would also stall the explicit drains and the barriers.
- **A caller that holds the gate neither waits on the barrier nor drains.** A barrier awaited while the caller
  itself holds the gate waits on its own gate and ends in `drainTimeout`, so a foreground call never awaits it.
  Nor does it drain to empty: there is no drain-until-empty (Bob, 2026-12-23; ADR 0225). A foreground call that
  writes content queues its encode jobs and replies; the gated drain loops encode them in the background. In
  GeniusLocusKit, `moot_reindex` holds no foreground ticket and may await the barrier; `moot_palace_import` and
  `moot_vault_reconcile` apply queue and reply (GENIUSLOCUSKIT_SPEC § Calm scheduling).

  The one-shot `drainContentQueueOnce` / `drain_content_queue_once` takes no lease. Whether the
  store is busy stays internal to CorpusKit: a caller learns it only as a deferral, never as a failure.

### 9.4 Conformance

**C-8 (Corpus parity):** Swift and Rust `Corpus` / `EmbeddingModelConfig`
produce identical canonical IDs, identical BM25 results, and identical fused
rankings for shared test vectors. Optional standalone passage mode additionally
inherits C-1…C-7. The deterministic
embedding (`.deterministic` / `Deterministic`) uses the same FNV-1a
64-bit hash, LCG constants, and FloatSimHash seed (`0xC05BD15CA15D1B00`)
in both ports.

**C-8b (named-provider embedding-seam parity):** status: for
`MiniLMTextProvider` the Rust providers tests assert
`Tests/SharedVectors/embedding_provider_vectors.json` and no Swift test reads
it; not met for MPNet and
EmbeddingGemma, which have no provider type in either port, nor for the
`EmbeddingModelConfig::MiniLM` / `MPNet` / `EmbeddingGemma` cases, which do not
exist (§ 9.2). For any shared
(text → pooled float vector) pair, `MiniLMTextProvider` / `MPNetTextProvider` /
`EmbeddingGemmaProvider` in `corpus-kit-providers` and the corresponding
`EmbeddingModelConfig::MiniLM` / `MPNet` / `EmbeddingGemma` cases in
`corpus-kit` produce bit-identical Engrams and float-lane vectors in Swift
and Rust. Both ports share the same projection seeds
(`MINLM_v1` = `0x4D49_4E4C_4D5F_7631`, `MPNET_v1` = `0x4D50_4E45_545F_7631`,
`EMBGM_v1` = `0x454D_4247_4D5F_7631`), the same FNV-1a tokenizer, and
the same FloatSimHash projection (inherits SubstrateLib C-6). Both ports
verify against a shared set of Swift-generated canonical embedding-provider
fixtures.

## § 10: Corpus lifecycle (destroyRecallIndex)

Called by GeniusLocusKit estate teardown.

`destroyRecallIndex` (Swift) / `destroy_recall_index` (Rust) destroys the
Corpus's active recall capability without deleting canonical content:

**What is destroyed:**
- CorpusKit BM25 term-frequency and document-length rows
- CorpusKit-provider vector rows and their resident index state
- All persisted basis rows in `corpus_provider_basis` (via `BasisStore.deleteAll`):
  no orphaned basis survives a destroyed corpus (I-9, B-13)
- All persisted counts rows in `corpus_provider_counts` and all pending rows
  in `corpus_provider_count_references` (via
  `CorpusProviderCountsStore.deleteAll`): no orphaned counts survive (B-14)
- All CorpusKit revision/checkpoint rows, except retained tombstones (rows carrying the removed bit and bit 16, I-25), which survive so the recall filter still covers them
- Standalone-only passage range rows when the standalone Corpus itself is
  destroyed

**What is preserved:**
- Canonical standalone documents when only the recall index is destroyed
- Canonical GLK Drawers, their audit/lineage state, and all LocusKit structures
- Every vector row outside CorpusKit's provider partitions

**Invariant:** teardown deletes by CorpusKit ownership scope. It MUST NOT call an
unqualified `VectorStore.destroyAllVectors()` against a shared GLK vector table,
because that would remove unrelated Drawer-keyed representations. GLK content
erasure remains the responsibility of the GLK/LocusKit verb lifecycle.

**Recall tombstones (I-25).** Removal keeps the vector rows of a representation family another consumer claims, and the tombstone carries bit 16. Teardown keeps those retained tombstones, so the recall filter still covers them after the destroy. The release sweep in `reconcileConfiguredProviders` deletes their rows once the claim is released.

**Physical-removal rebuild (Swift only; accepted difference under R-71).** `rebuildAfterPhysicalRemoval(now:)`,
published under `@_spi(EstateMaintenance)` and returning
`CorpusPhysicalRemovalRebuildSummary`, is the rebuild offline estate maintenance
runs on a quiesced copy after canonical content was physically removed. A removed
ID is one indexed before the rebuild that the source no longer lists as active.
For each removed ID the rebuild deletes its vector rows under every slot, trainable
and stateless alike, in every claimed lane, by exact key, skipping representation
families another consumer also claims. That is the key set the remove verb deletes.
It then clears that ID's coverage rows, deletes its passage rows, and soft-deletes its
index-state row (the same tombstone the remove verb writes, with bit 16 when a shared family was skipped; I-25). Next it deletes every BM25
row, then every persisted basis, then every counts row, resets each trainable slot's
accumulator to its fresh basis, and retrains and re-indexes the surviving content through
`reindex(now:)`. Bases are deleted before counts, as in every other teardown in the kit,
so a failure between the two deletes never leaves a basis without its counts. The
deletes are not one transaction. Once the deletes return, no generation of a representation this engine
owns exclusively holds a row for removed content, trainable or stateless. A trainable
model's delete clears every generation at each key and touches no `vector_generations`
registry state, so the retrain's shadow swap, publish and reclaim are unchanged. The
retrain writes active IDs' rows into a shadow generation and publish moves the registry
to it; the superseded generation then holds rows for active IDs only, which the separate
reclaim duty deletes after publish. The Rust port has no twin of this verb. Under ruling
R-71 that is an accepted difference, not a defect against I-7: Rust has no
physical-removal entry point, and its expunge (`remove_content`) clears every slot,
so Rust needs no rebuild path.

## § 11: Ingest pipeline (queue + drain + worker pool)

CorpusKit is a standalone-capable database substrate: a `Corpus` owns its own encode
pipeline and drains itself with **no orchestrator**. This relocated from
GeniusLocusKit (the encode queue formerly lived in GLK's `EncodeIntake`); it
belongs here so every SDK consumer (CorpusKit-direct, no GLK) gets multi-core
encode, and so GeniusLocusKit is pure orchestration.

**Mechanism.** A Corpus mounts the **shared per-estate encrypted queue** as its
encode lane (T4 / the recall-driven dreaming contract Decision 7): a PersistenceKit backend over
`queue.sqlite` beside the estate (derived via
`EstateConfiguration.queueSibling("queue.sqlite")`, carrying the estate's
encryption key) for a SQLite estate; an in-memory PersistenceKit backend for an
ephemeral estate. On a SQLite estate the import drain holds a second connection
to the same `queue.sqlite`, and QueueKit's schema is opened on each connection
before use, because a storage instance reads and writes only the tables declared
on it (S-205). (The previous plaintext `corpus_ingest_queue/` maildir is
gone: it spilled verbatim content to disk beside an encrypted estate.) Captures
are enqueued under **`stream_id = "encode"`**. Content mutation commits to the
owning store before enqueue in either mode. Every job then carries only
canonical content ID, revision/digest, and source cursor; Corpus resolves text
through its content source, so the queue never becomes a second content store.
The foreground
drain worker pulls every currently-available **`encode`-stream** job each pass
(stream-scoped drain, so a future dreaming drainer sharing the same `queue.sqlite`
is never disturbed) and ingests the whole batch via `ingestBatch`:
**cross-document parallel embed compute, serial batched writes** (the bounded
worker pool). The bulk enqueue is wrapped in one transaction and batch completion
uses the single-pass session update, so the batched-throughput wins hold on the
DB backend. The drain is a ~15 ms poll loop on both ports; the parallelism is
cross-document, so a reindex/burst encodes multi-core. A loop given a claim gate
asks it before each pass. While it answers no, the loop claims and writes nothing,
except that on its first refused pass it releases a drain lease it holds; it then
waits 200 ms and asks again (B-32).

**Contracts (I-series numbering continues in INTERFACE § for the API):**
- **Idempotent at-least-once.** A job is replied terminal only after its index
  succeeds; a failure is retried in place (bounded, 3 attempts):
  content ID + revision/digest makes source-change application idempotent, so retry never
  duplicates. A permanently-failing or undecodable job is replied `.blocked` so
  the queue never wedges.
- **A busy store is not a failure.** When SQLite reports the file held by
  another connection (BUSY, or LOCKED from a checkpointer), the content drain
  returns the job to the pending frontier instead of retrying it in place or
  replying `.blocked`; it spends none of its attempts. The worker then pauses
  50 ms, doubling on each consecutive busy pass to a 2 s ceiling, before it
  claims again. A later job for the same content in the same batch waits
  behind the deferred one, so per-content order holds.
- **A blocked record stays visible.** `.blocked` is terminal in the queue, so
  the queue depth reads idle while the record has no index. The engine counts
  such records (`ingestBlockedOwed()`) against the durable index state; GLK
  reports the count as the `corpus_encode_blocked` drain lane. GLK's reindex
  sweep (`reindexMissing` / `sweep_reindex_missing`) queues every record with no
  index state and no pending or claimed job, which is the repair for such a record.
- **A permanent refusal is not retried.** A job whose ingest throws
  `counterExhausted` (I-26) is replied `.blocked` at once, on its first failure,
  and spends no further attempts. A batch fast path that fails this way gives each
  of its jobs one blocked reply and one refused-content record; none is retried
  and none ingests twice. The record is held in memory with the structured error.
  On the content engine, `ingestRefusedContent()` (Rust `ingest_refused_content`)
  returns it, `ingestBlockedOwed()` counts it, and the entry leaves when the
  blocked entry heals, as for any blocked record. On the legacy `Corpus` ingest
  queue, the same record is keyed by canonical source ID, and a later ingest of
  that source that succeeds clears it. QueueKit is not changed. A queue-clock
  refusal at enqueue is thrown to the caller and queues nothing; only the chunk
  clock's refusal reaches a queued write.
- **Output identity.** Applying a change batch produces byte-identical vectors,
  BM25 postings, and canonical result IDs to applying each change individually:
  deterministic regardless of task/thread completion order. GLK rows are keyed
  by Drawer ID in both ports.
- **First-index training stays serial.** When a trainable provider slot still
  lacks a persisted basis, the batch falls back to serial indexing per item
  (training is a mutating, corpus-wide re-embed that cannot parallelize); every
  subsequent batch (basis frozen) takes the parallel fold-in path.
- **`onEncoded` coordination callback.** After each drained batch indexes and
  before any of its jobs is replied terminal, the drain fires an optional
  `onEncoded` callback. `nil` when standalone; an orchestrator (GeniusLocusKit)
  sets it to roll up the touched LocusKit rooms for the encoded drawers and to
  stamp their encode completion. CorpusKit never reaches into LocusKit itself:
  coordination is the orchestrator's job.
  - Content engine: `onEncoded(contentIDs, unitSessionID, encodeEnd)` (Rust
    `ContentOnEncoded`, `encodeEnd` in epoch milliseconds). Legacy `Corpus`:
    `onEncoded(sourceIDs, encodeEnd)` (Rust `OnEncoded`, epoch milliseconds).
  - `encodeEnd` is the drain unit's **encode-end instant**: the drain clock's
    reading taken after the unit's encode is durable and before its
    publication. On the content engine that is after the unit's batch commits
    (`commitQueueBatch`, Rust `commit_queue_batch`) and before the young-basis
    settle, the terminal replies and the deferred resident-index publish; on the
    legacy `Corpus` drain it is after the batch ingest and before the terminal
    replies. This is the instant GeniusLocusKit stamps as `encode_completed_at`:
    the A2 encode-completion marker's `completed_at`, the fingerprint-lane write
    and the centroid fold (S-521 items 1 and 5; LocusKit
    `append_encode_complete_marker`).
  - The drain reads the clock at most once per drain unit, and only when the
    callback fires: a unit with no installed callback, or with no encoded
    (content engine) or decodable (legacy `Corpus`) IDs, reads no clock. The
    instant is used for nothing else. The batch instant still stamps every
    drain write (the counts commit, the settle and every other drain stamp).
- **Drain clock.** The drain owns an injectable clock, in the governor's form
  (`docs/reference/NEURONKIT_SPEC.md`: the Swift governor's `clock` default and
  Rust `build_inner` clock default are the sanctioned outermost real-clock
  seams): Swift `setDrainClock(_:)` on
  `CorpusContentEngine` and `Corpus`, Rust `with_drain_clock(DrainClock)` on
  both, where `DrainClock` is `Arc<dyn Fn() -> SystemTime + Send + Sync>`. The
  default, set at construction, is the real clock (`Date()`, Rust
  `SystemTime::now`). The drain worker is a cycle no request stands behind, so
  it is the outermost surface for the encode-end instant, and this default is
  the sanctioned real-clock seam for it (R-139, R-149, S-521, S-500 item 2).
  `setOnEncoded` takes no clock, and no constructor takes a required one.
- **Determinism.** Time enters estate and index data only through
  caller-supplied instants, with one named seam: the drain clock above, whose
  reading CorpusKit hands to the `onEncoded` callback and the orchestrator
  writes to its own encode-completion rows (S-521). CorpusKit itself writes
  that instant to no count, index or vector row. The engine's other wall-clock
  reads are: metric sample stamps; the drain lease heartbeat's elapsed-time
  check (K-551, R-139's exemption); Rust `Instant` durations (timing only); and
  the Rust drain's queue claim, which takes the wall clock as its claim time
  (`drain_now()`). None of them is written to a count, index or vector row
  (S-202). The legacy `IngestJob` payload carries the capture instant (ISO8601 with
  fractional seconds, byte-identical serde keys across ports); the content engine's
  `ContentIndexJob` carries no instant.
- **Drain barrier.** The wait for the encode drain restarts on progress, not on
  elapsed time, and a window with none throws `drainTimeout` (B-31).
- **Teardown.** Releasing the last host reference (`deinit`, Rust `Drop`) stops
  the drain worker but does not guarantee that it has exited: a release that
  lands mid-pass, on the worker itself, cannot wait for it, so that pass
  finishes first and the worker releases the queue when the pass ends. Only
  `dropIngestQueue()` (Rust `drop_ingest_queue()`) guarantees the worker's
  exit: it awaits it before returning. A host that needs the estate file
  closed calls it (S-478).

**1.0 vs 1.1.** The 1.0 worker pool is per-corpus. The process-global
cross-estate CPU cap is the 1.1 central drain master
(`the deferred central-drain design`); ~70% of this (the `ingestBatch`
concurrent compute) carries forward unchanged: only the pool's location moves.

## § 12: Encoder contract (span rerank)

CorpusKit owns the contract a retrieval-trained sentence encoder is served
through. The encoder reranks the lexical head; it is never an ensemble member
and never writes the BM25 document.

### 12.1 Registry row value type

`EncoderModelSpec` mirrors one `encoder_models` row (LocusKit schema 19):
`modelID` (`<model>-w<windowWords>`; the span unit is part of the identity and
two window sizes are two indexes, never compared), `modelVersion` (weights
revision), `dim`, `queryPrefix`, `docPrefix`, `pooling` (`mean` | `cls`),
`tokenizerHash` (SHA-256 hex of the vendored `vocab.txt`), `windowWords`,
`overlapDivisor`, `maxSpans`, `maxSequence`. Serialised field names are the
column names. `EncoderModelSpec.floor` / `EncoderModelSpec::floor()` is
`minilm-l6-v2-w60` (all-MiniLM-L6-v2 @ HF `1110a243`, dim 384, mean, no
prefixes, 256 tokens, window 60, divisor 2, 32 spans) and is byte-identical
across ports.

### 12.2 `SpanEncoder`

`encodeQuery(text)` applies `queryPrefix`; `encodeSpans(spans)` applies
`docPrefix` to every span and preserves count and order. Both return
L2-normalised vectors of `dim` floats through `FloatVecOps.l2Normalize` /
`float_vec_ops::l2_normalize`. An empty input string yields the all-zero
vector (no direction), never an error. The float VALUES of a real model may
differ by port (Core AI in Swift; ONNX Runtime in Rust); the shape and the normalisation are
conformance-gated. `ProviderSpanEncoder` is the shipped conformer: a spec, a
`SpanInference` seam (pooled vectors in input order) and a batch size
(`encoder_batch`); a seam vector of the wrong dimension or a batch of the
wrong count is `EncoderError.inferenceFailed`.

Seam throughput (ADR-028). The seam's contract is the pooled vectors in
input order; how it reaches them is the seam's own, under one rule: a
change to the seam yields byte-identical vectors for the conformance
fixture before and after, over the same asset (a change of the asset's
precision is gated as the Neural Engine form below says). Under that rule the Core AI seam pads a chunk
onto one of the asset's fixed shapes, never to its own longest span and
never to the asset maximum (E3 as amended 2026-09-26 and 2026-10-02): the
shape set (the `ShapeLadder`) is read from the loaded asset's entrypoint
names, `r<rows>_l<length>`, the export's record of it being the manifest's
`ext.coreai_export.shapes`, so no shape size is written in the kit. The
product's assets carry six shapes each: 1×32 and 1×64 (queries), 16×128
and 64×128 (spans and rerank batches up to 128 positions), 16×256 (rerank
batches up to 256) and 1×512 (anything longer, one input at a time). A
batch is planned in token-count order: a chunk closes when the next,
longer, input needs a shape that cannot carry the chunk's row count, and
each chunk runs on the smallest shape that holds it, shortest length
first and fewest rows within it (a lone input of 65 to 128 positions
takes 16×128, not 1×512). The padded rows are all pad and all mask 0 and
dropped from the output. Core AI specialises a program per shape when the
model loads and keeps every one; on the Neural Engine each is a compile
(six Arctic shapes about 80 s cold against 538 s for the fifteen that
preceded them) and the program pool is finite (measured: the 86th
`[64, L]` shape failed program creation, every batch after ran on one CPU
thread, and the retained programs took the drain to 44 GB). The pair
seam (§ 12.5; INTERFACE § 10.1) plans onto the same ladder. The chunk runs as one `[B, L]`
inference on the asset's static entrypoint for that shape, `r<B>_l<L>`,
reading the CLS-pooled `[B, dim]` output (E4); the span
duty gathers every pending drawer's spans into one encoder call and deals
the vectors back per drawer, a failed batch falling back to one call per
drawer (E1). ADR-028 records the measured agreement with the retired
CoreML seam and the clock; ADR-029 makes Core AI the one Apple runtime.

The Neural Engine form (both Core AI seams, the span encoder and the pair
classifier): fp16 weights and activations, the pad masked with a finite
`-1e4` added to the attention scores (never `finfo(fp16).min`, which
overflows an all-pad row to NaN), a Float16 `attention_mask`, the output
fp16, and one static entrypoint per shape of the ladder (six: `r1_l32`,
`r1_l64`, `r16_l128`, `r64_l128`, `r16_l256`, `r1_l512`; no `main` and no
dynamic axis). The span encoder has two forms, and the seam takes the one its
directory holds:
- **Two assets**, when `<artifact>-embed.aimodel` and `<artifact>-encode.aimodel`
  are both present (the form aimodel hands for VEA, the Arctic encoder).
  `embed_r<R>_l<L>` takes Float16 `input_hi` and `input_lo` (id = hi × 256 + lo,
  split on the host by ModelRuntimeKit `TokenIDSplit.hiLo`) and returns Float16
  `embeddings` `[R, 384, 1, L]`. `encode_r<R>_l<L>` takes those `embeddings`
  and the `attention_mask` and returns Float16 `pooled` `[R, dim]`.
- **One asset** otherwise: `<artifact>.aimodel`, the fp16 export of
  `export-coreai.py`, with Int16 `input_ids` (both pinned vocabularies hold
  30,522 ids, and the export refuses one above 32,767) and entrypoints named by
  shape. MiniLM has only this form until aimodel hands a two-asset one.

`<artifact>` is the model's base name (`ArcticEmbedS`, `MiniLM-L6-v2`). It comes
from one table in CorpusKitProviders, which the Rust side's `artifact_name_for`
matches; it is not an `EncoderModelSpec` field. When both forms are present,
the two-asset form is used. A directory holding neither complete set is
`modelUnavailable`. The pair classifier is two assets beside `vocab.txt` (ADR 0026),
`<artifactName>-embed.aimodel` and `<artifactName>-encode.aimodel`:
`embed_r<R>_l<L>` takes Float16 `input_hi`, `input_lo` (id = hi × 256 + lo,
split on the host by ModelRuntimeKit `TokenIDSplit.hiLo`) and Float16
`token_type_ids` `[R, L]` and returns Float16 `embeddings` `[R, 384, 1, L]`;
`encode_r<R>_l<L>` takes those `embeddings` and the `attention_mask` and
returns `logits` `[R]`. The seam chains embed into encode on each planned
shape, and both assets must carry the same ladder, as must the span
encoder's two assets. The load reads each asset's ladder from its function
names after the asset's prefix (`embed_`, `encode_`; none for the
one-asset span encoder) and validates the smallest shape; the
seam looks the other entrypoints up on first use and keeps them, and reads
the fp16 output as `Float`; `PairScorerFactory.make` callers are unchanged. The plan visits the inputs
in token count order (ties in input order) and writes every result back
to its input's index: each row is computed alone and its pad is masked,
so only which inputs share a chunk changes, and one long input never pads
a whole chunk to 512. The fp16 asset's vectors are the float32 asset's to
within rounding (the export's bar: minimum cosine 0.9997 on its fixture,
the Neural Engine's own fp16 arithmetic; the six-shape Arctic asset
measured 0.99984); stored
float32 vectors are not re-encoded, and an estate relies on a new asset
only after the one-wing recall@10 comparison against the old one.

Load policy (Bob's Neural Engine rule: every encoder runs on the engine
unless an operator chooses another unit; a fallback is allowed only when
reported). The seam loads the asset on the compute unit its caller requests
(`ComputePlacement.Unit`: `neural-engine`, `gpu` or `cpu`; the factories
default to `neural-engine`, and GeniusLocusKit passes the estate's
`encoder.compute_unit` or `encoder.bulk_compute_unit`): the engine or the
GPU through `SpecializationOptions(preferredComputeUnitKind:)`, the CPU
through `.cpuOnly`. An engine refusal (the set `EngineLoadPolicy.isRefusal` names below: Core AI's transient
`Code=54 "no ANE resources (transient; retry)"`, the engine guard's refusal and a `KernelError` from the engine load
included) is retried on the engine,
three tries over about two seconds (after 0.5 s, then 1.5 s), through
ModelRuntimeKit's same-rung retry (`CoreAIModelLoad.load(engineRetryDelays:)`,
MODELRUNTIMEKIT_SPEC § The compute ladder; ADR 0086): only the last try's
refusal is the engine's refusal. The walk is ModelRuntimeKit's: the encoders load
through `CoreAIModelLoad.load` over every asset of the model (the pair scorer's two,
a span encoder's one or two), one walk and one placement for the model, its engine
rung under the process's engine guard (`CoreAIModelLoad.engineGuard`, § The Neural
Engine rule) and each rung behind ModelRuntimeKit's compiled-entry check
(MODELRUNTIMEKIT_SPEC § The compute ladder, and § The model worker program, Models
compile at install, not on first use). When the requested unit refuses, the asset loads on
the next unit of `Unit.fallbackOrder` (the requested unit, then every later
unit of neural-engine, gpu, cpu; never an earlier one, so a GPU request
makes no engine attempt), and a placement off the requested unit is a
fallback carrying the requested unit's refusal; every unit refusing throws
the last error. Outside a compile-ahead capture, a walk that opens no rung, because every rung it reached was skipped
for a missing compiled entry (MODELRUNTIMEKIT_SPEC § The model worker program, Models compile at install, not on first
use), ends `EncoderError.modelUnavailable("<model id>: <reasons>")` with the walk's reasons, and a walk that skipped a
rung and then failed on a lower rung ends `EncoderError.loadFailed` with that rung's error. These are Rust's endings
(§ 12.5a), and no new case is added for them (ADR 0140). Inside a capture, a walk that skipped a rung for a missing
entry and then opened no rung, or failed on a lower rung, lets ModelRuntimeKit's `ModelCompileAhead.Waiting` through
as it is. Its reason is `compiled entry missing; compiling ahead` when the walk tried no rung, and each unit's reason
in walk order, joined by `; `, when a lower rung failed (MODELRUNTIMEKIT_SPEC § The model worker program, Models
compile at install, not on first use). Swift's model host reads it to record the model waiting on the compile it queued
(`ModelHost.record`). Rust's host learns of the wait from the capture, and its load ends `ModelUnavailable` or
`LoadFailed`. The model's load state and the child's answer are the same in both ports (ADR 0141). `EngineLoadPolicy` keeps the engine re-attempt and
`MOOTX01_ENCODER_UNIT=gpu` (below). `computePlacement()` on `SpanInference`, `SpanEncoder`,
`PairInference` and `PairScorer` returns the `ComputePlacement`
(`neural-engine`, `gpu` or `cpu`, followed by ` (fallback: <reason>)` off
the requested unit; `nil` for a runtime with no unit choice, the default),
every wrapper forwarding it; the activation log lines and the span-encode
drain detail print it, so a fallback is never silent. `reattemptEngine()`
loads the asset with the engine preferred again only for a model that
requested the engine and is off it, at most once a minute
(`EngineLoadPolicy.reattemptDue`); a re-attempt tries the engine only, never
the GPU, through ModelRuntimeKit's `CoreAIModelLoad.loadOnEngine` with the same two delays and the same refusal set
(MODELRUNTIMEKIT_SPEC § The compute ladder). Status: the re-attempt calls `loadOnEngine` once CorpusKit adopts it;
until then it retries only Core AI's transient refusal, through its own retry. A model whose engine re-attempt fails or is refused stays on its
current unit with the engine's reason (the load ladder above still falls back
to the GPU); a model requested on the GPU or the CPU is never pulled back to the engine.
The re-attempt reads the engine's compiled entry first, in both ports, and skips a
missing one with the reason `<unit>: compiled entry missing; not compiled at use`,
as a walk outside any capture does, so the model stays on its current unit (ADR 0108).
`MOOTX01_ENCODER_UNIT=gpu` in the environment starts an engine request at
the GPU (no engine attempt, no re-attempt), a fallback whose reason reads
`MOOTX01_ENCODER_UNIT=gpu`. The bulk lanes call it before they run.
A process may set the engine refusal rule to wait (ModelRuntimeKit's `ModelProcessPolicy.engineRefusalRule = .wait`, 2.47.0, in ModelRuntimeKit since 2.48.0; mootx01
never does, `mootai` does): an engine refusal then ends the load with `EncoderError.engineRefused`, no GPU or CPU load follows in that process, and a re-attempt from the CPU never moves
the model to the GPU. One thing stops the walk: an engine refusal under wait (`EngineLoadPolicy.isRefusal`: a compile the
engine guard refused, `EncoderError.engineRefused`, the form Core AI's transient `Code=54` resource refusal takes, or
ModelRuntimeKit's engine refusal set, which adds a `KernelError` from the engine load under contention;
MODELRUNTIMEKIT_SPEC § The model worker program, "An engine refusal is the Neural Engine's"), after its retries.
Another engine failure, such as an asset exported without the ladder's entrypoints, walks on. A refusal is noted process-wide (ModelRuntimeKit's
`noteEngineRefusal`), and from then on under wait a GPU rung is refused the same way (`gpuLoadBarredReason`), in both
ports: in Rust the walk refuses the GPU rung at load (`model_runtime_kit::walk_under_rule`), and `OnnxGraphSet` a GPU set's next shape, with `EncoderError::EngineRefused`. A GPU load right after an engine refusal aborts the process inside Apple's MPSGraph, so a
restartable process waits for a fresh one that starts the model GPU-first.
The placement is the load path taken: the SDK publishes no engine-only
option and no query for where a loaded graph runs, so a stack sample of the
serving process is the proof of engine placement. The Rust seams report
their placement through `compute_placement()` (§ 12.5a).

Call bounds and the dead mark (Swift). A Core AI prediction can fail to
return, and nothing else would end it, so each prediction the seams make has
a bound of 30 s, far above any real prediction; it exists only to end a call
that never returns. A load and an entrypoint lookup have no bound (the engine
guard's log read and the probe lookup included): each ends on its answer, and
a load in a model's `mootai` child also on that child's exit, since a failed
load is detected, never timed (MODELRUNTIMEKIT_SPEC § The model worker
program; ADR 0056, ADR 0086). An overrun ends the prediction with
`EncoderError.deadlineExceeded`, naming the model, the step and the bound.
The Core AI call cannot be cancelled: it is left running and keeps its
thread, its input arrays and its device memory. The caller holds none of
them, and nothing can release them.

A prediction overrun marks the model dead, and so does a runtime
error Core AI's prediction throws. That failing prediction still throws
`EncoderError.inferenceFailed` (`"<model>: prediction: <error>"`), a `CancellationError` Core AI throws included; only the caller's own cancellation passes through as `CancellationError`, and it marks nothing; a lookup
error stays `inferenceFailed` and marks nothing.
Every later call on a dead model throws `EncoderError.modelDead` at once,
with no Core AI call; its text names the model and the cause (`"<model>:
dead since <step> did not return within <bound>"` or `"<model>: dead since
<step> threw an error"`), never the raw error, which is logged once as a
fault when the model is marked dead. Dead is final for that loaded model:
`reattemptEngine()` is a no-op on it and never revives it, because the
stuck call still holds its thread and device work, and after a runtime
error the device is suspect. A model marked dead while a re-attempt is in
progress (a concurrent call marked it) starts no further load: each
re-attempt load (the engine attempt and each transient retry) throws `EncoderError.modelDead` at once, with no
Core AI call. Once the re-attempt's end check sees the death, the re-attempt
installs nothing and ends with the placement value unchanged, its unit and
its fallback reason both (no `modelDead` text replaces the reason); a death
recorded after that check is kept by the gate. Either way the next call
throws `EncoderError.modelDead`. A new seam from a factory load (as at estate
open) is a new model, live. This is how the next
operation may try the accelerator again after a failure (S-617 item 1, as
S-633 reads it): through a new seam, or after a transient engine refusal,
never by re-loading beside a stuck call. Neither case is an
engine refusal or transient: `EngineLoadPolicy.isRefusal` and `isTransient`
are false for both by their case, before any text match, so a hosted dead
or overrun model never becomes a `ModelEngineRefusal`.

Rust parity. The ONNX path keeps the same rule, with the same errors, texts
and dead mark: a run (`session.run`) has the 30 s bound (`OnnxCallBounds`
`LIVE_RUN`), and creating a session has none, whether a provider list's probe
session at load, a re-attempt, a fall-back or a shape's first session, since
an ONNX Runtime session error is a load's sign and no timer decides a load
(ADR 0056, ADR 0086). A run runs on its own helper thread while the caller
waits out the bound, and the set's state lock is never held across an ONNX
call. An overrun returns `EncoderError::DeadlineExceeded`, and the run is left
running: it keeps its thread, its inputs, the session with its device memory,
and that session's lock. Nothing can release them. A run overrun marks the set
dead, and so does a runtime error `session.run` returns, which that call still
returns as `InferenceFailed` (`"<model>: prediction: <error>"`). A fall-back is
Rust only, because a later shape's refused engine plan moves the set while it
runs; a call that meets a fall-back in progress waits for it to end. Every later call on a dead
set returns `EncoderError::ModelDead` at once, with no ONNX call. Dead is final
for that `OnnxGraphSet`: `reattempt_engine` never revives it (S-633). As in
Swift, a dead set's re-attempt is a no-op: it returns without error, starts
no load and does not set the re-attempt clock (S-659). A re-attempt load that
meets the set dead, or finishes after a concurrent call marked it dead,
installs nothing and leaves the placement value unchanged, its unit and its
fallback reason both; the next call returns `EncoderError::ModelDead`. Rust has
no task cancellation, so only an overrun or a dead model passes through. A
session-creation error keeps Rust's classes
(`LoadFailed`, `ModelUnavailable` for a walk with no rung (§ 12.5a), or
`EngineRefused` and the fall-back) and marks nothing: in
Rust a shape's first session is a load that can meet an engine refusal.
Neither `DeadlineExceeded` nor `ModelDead` is ever an engine refusal or transient, by its variant,
so `ModelHost` keeps a dead seam as `Failed` and never re-loads beside it.

### 12.3 Spanner rule (shared fixture)

`Spanner.spans(wordCount:windowWords:overlapDivisor:maxSpans:)` /
`spanner::spans` returns half-open word ranges in ascending start order:

1. `wordCount <= windowWords` → one span `(0, wordCount)` (a zero-word record
   yields `(0, 0)`; callers skip empty records before encoding).
2. Otherwise `step = max(1, windowWords / overlapDivisor)`, starts
   `0, step, 2·step, …` while `start <= wordCount - windowWords`, each span
   `(start, start + windowWords)`. The remainder past the last full window is
   left uncovered, exactly as the measured offline reference.
3. If rule 2 exceeds `maxSpans`, `step' = ceil((wordCount - windowWords) /
   (maxSpans - 1))`, starts `0, step', …` while `start < wordCount - windowWords`,
   and the final start is pinned to `wordCount - windowWords` so the last span
   ends at `wordCount`; the count is then `<= maxSpans`.

Never longest-first. `Spanner.words` / `spanner::words` is
`defaultKeywordTokens` / `default_keyword_tokens` (the BM25 split), so span
bounds address the words the lexical lane matched.

`Spanner.wordRanges` / `spanner::word_ranges` returns where each of those
words sits in the original content: one range per token of `words(content)`,
range `i` paired with `words(content)[i]`, in ascending order, non-overlapping,
each bound on a Unicode scalar boundary, and tokenizing the slice at range `i`
gives exactly `[words(content)[i]]`. The unit is UTF-8 byte offsets into the
original content in both ports (Swift callers slice through `content.utf8`;
Rust `&content[r]`). A range covers the original scalars, not the lowered
text, and a non-alphabetic combining mark after a word is outside it. The
text of words `[s, e)` is the bytes `ranges[s].lowerBound ..<
ranges[e-1].upperBound` (S-493). One internal scan yields each (range, token)
pair, and both `words` and `wordRanges` are built on it. The fixture
`CorpusKit/Tests/SharedVectors/word_range_vectors.json` (14 cases) is read by
both ports' tests.

The span fixture
`SynapseKit/Tests/Fixtures/encoder/spanner_vectors.json` (word counts
{0, 1, 59, 60, 61, 90, 120, 121, 900, 5000} × windows {60, 150}, divisor 2,
32 spans) is read by both ports' tests.

### 12.4 Factory and failure contract

`SpanEncoderFactory.make(spec:modelDirectory:batchSize:runtimeAccounting:computeUnit:)`
/ `SpanEncoderFactory::make` (CorpusKitProviders / corpus-kit-providers)
loads on the requested compute unit (`computeUnit`, default
`.neuralEngine`; Rust `unit: PlacementUnit` on `make_with_batch`,
`make_with_runtime_accounting` and `make_with_batch_and_runtime_accounting`,
the engine on `make` and `make_with_runtime`; § 12.2, § 12.5a) and checks in
order: directory and
`vocab.txt` present (else `modelUnavailable`); `sha256(vocab.txt) ==
spec.tokenizerHash` (else `tokenizerMismatch(expected:actual:)`); vocabulary
parses (else `loadFailed`); runtime loads (Swift: the Core AI seam
`CoreAISpanInference` over the directory's span asset form (§ 12.2: the
two assets when both are present, else the one asset), which tokenises the
texts, sorts them by length, pads each chunk onto the `InferenceShape`
ladder and runs ONE inference per chunk on the entrypoint for its shape
(two-asset: embed then encode on that shape),
reading the CLS-pooled `[B, dim]` output (§ 12.2; ADR-028 E3, E4; the one
Apple runtime since ADR-029, floor macOS 27 / iOS 27); WordPiece over
`vocab.txt`; Rust: `OnnxSpanInference` under the `onnx` feature, Rust's one
encoder runtime (§ 12.5a), reading the export's `pooled` `[B, dim]` output: the pooling is inside the graph, and the runtime does not read the spec's `pooling` field). The Swift factory is `async` because the
Core AI load is. A directory without the asset reports `modelUnavailable`
AFTER the hash check, so a wrong vocabulary is always named first. For the
pair classifier's two assets, the model directory resolver logs a directory
missing either asset and returns no directory before it hashes `vocab.txt`,
and `CoreAIPairInference` given such a directory throws `modelUnavailable`
at load. Both ports hash the
same `vocab.txt`; the Rust model directory carries it beside the ONNX graph
directory (§ 12.5a).
Swift `WordPieceTokenizer` produces the same ids as the Rust `tokenizers`
BERT pipeline (BertNormalizer, BertPreTokenizer, WordPiece) in the crate's
order: drop U+0000, U+FFFD and Cc/Cf/Co scalars other than tab, newline and
CR; map whitespace (tab, newline, CR, White_Space) to a separator; isolate
CJK ideographs over the crate's ranges; NFD and drop Mn; lowercase; split on
whitespace with ASCII and P* punctuation isolated; WordPiece at 100 scalars.
Categories are read as of Unicode 9.0, the crate's table version. Both ports
assert `Tests/Conformance/wordpiece_reference_v1.json`. Literal special-token
text in the input (`[CLS]`, `[SEP]`, `[MASK]`, `[PAD]`, `[UNK]`) is ordinary
text in both ports and tokenizes as `[`, the word, `]`: Swift has no
added-token matching, and the Rust span encoder (`span_tokenizer`) and cross
encoder (`pair_tokenizer`) load `tokenizer.json` with the crate's
`encode_special_tokens` on, so the crate does not turn that text into special
ids. User text therefore cannot inject a special token, for instance a `[SEP]`
into a cross-encoder pair. Only the `[CLS]` and `[SEP]` the tokenizer adds
around the input are special ids.
Callers (GeniusLocusKit activation) turn any of these into: no encoder for the
session, one log line, lexical-only recall, no error to the caller.

**The encoder and the scorer over a mootai child (ADR 0157).** CorpusKitProviders
also gives a span encoder and a pair scorer that run in a ModelRuntimeKit
`MootAIChild`, not in the process (both ports): each names its model's directory
to the child (`MootAIHosting`'s span encoder or pair scorer), sends
`encodeQuery` and `encodeSpans` as `encode` (`textKind` `query` or `span`) and a
scoring as `score`, and loads no model itself (MODELRUNTIMEKIT_SPEC § The mootai
child, The product's encoders). It checks the answer as the in-process encoder
checks its own output: one vector of `spec.dim` floats per text, in order, and
one score per passage, else `inferenceFailed`. Its placement is the child's load
state for the model (its unit, and its reason when lower), and
`reattemptEngine` does nothing, since the child moves the model up between
requests. The child's failures map to `EncoderError` by case, never by text:
`waiting` (the engine refused the model) is `engineRefused` with the child's
reason; `modelOff`, `unavailable`, `unavailableBackend` (the breaker is open) and
a child that cannot start are `modelUnavailable("<model id>: <reason>")`; every
other failure (another `RuntimeFailure`, a protocol fault, a request the child
failed or that died twice, a watchdog's kill, a dead mark that ended the
child) is `inferenceFailed` with its text. It never gives `deadlineExceeded` or `modelDead`: those belong to an
in-process model the process cannot end, and a model in the child ends with its
child (MODELRUNTIMEKIT_SPEC § The mootai child, Failures, The product's
encoders; ADR 0158). Status: not built;
every product builds its encoders in process through the factories above.

### 12.5 Cross-encoder contract (retrieval-time pair scoring)

CorpusKit also owns the contract a retrieval-time cross encoder is served
through; the stage that consumes it lives in GeniusLocusKit and the whole
contract is written up in `CROSSENCODER_SPEC.md`. `CrossEncoderProfile`
names the one packaged pair classifier (`ms-marco-minilm-l6-cross-v1`,
ms-marco-MiniLM-L-6-v2 @ HF `233902d2`, the same `vocab.txt` hash as the
floor sentence encoder, pair limit 512, pool 50, head 30, spans 3, RRF k 60)
and is byte-identical across ports; `artifactName` is the Pascal-cased id,
the base of the two Apple assets `<artifactName>-embed.aimodel` and
`<artifactName>-encode.aimodel` and of the Rust ONNX graph directory. The
two-asset Core AI form is Swift only. Rust runs the ONNX pair graph in either of
the two forms of § 12.5a.
`CrossEncoderEffort` is the recall effort level the stage runs the profile
under, the same table in both ports (wire spelling `low` / `medium` / `high` /
`ultra`): pool (taken) / head (scored) / spans 50 / 30 / 3 (the profile's own),
100 / 60 / 3, 150 / 100 / 3, 512 / 300 / 3. GeniusLocusKit reads the level from
the server setting `recall.effort` (unset is low).
`PairScorer.score(query, spans)` returns one finite logit per span in span
order, empty for an empty list; `ProviderPairScorer` drives a `PairInference`
seam (text pairs in, raw logits out) in `batchSize` chunks (default 8) and
reports a wrong count or a non-finite logit as `inferenceFailed`. Every
scorer names its `backend`. `RerankDirective` (`bypass` | `apply`,
`profileID`, optional `reason`, `requirement`) is the request-borne decision
the stage consumes. `requirement` is `best_effort` (the default, omitted from
the serialised form; Swift case `generic`, Rust `BestEffort`) or
`strict_transcript`, the fail-closed transcript recipe (CROSSENCODER_SPEC
§ 5.8): an `apply` on the packaged profile built by
`RerankDirective.strictTranscript()` (no reason) / `strict_transcript(reason)`.
The directive lives here so GeniusLocusKit and the ARIA surfaces share one
type. Pair tokenization is `[CLS] q [SEP] s [SEP]` with segment ids 0 / 1
and longest-first truncation (ties trim the query): Swift
`WordPieceTokenizer.tokenizePair`, Rust the `tokenizers` pair encode. Literal
special-token text in the query or the span is ordinary text in both ports
(§ 12.4).
`PairScorerFactory` applies the § 12.4 check order over the same model
directory layout (Swift: `CoreAIPairInference`, the classifier's `[B]`
`logits` output over one `[B, L]` inference per length-sorted chunk on the
entrypoint for its shape, under the § 12.2 Neural Engine form and load
policy; Rust: `OnnxPairInference` under the `onnx` feature, the default
runtime, over the fixed-shape fp16 ONNX export with the classifier inside
the graph).

### 12.5a The Rust runtime: ONNX Runtime (RUST_ONNX_ENCODER_SPEC)

The Rust build runs both encoders through ONNX Runtime on every platform;
on Apple hardware its Core ML provider runs them on the Neural Engine, so
the two ports agree. The asset is the fp16 export of `export-onnx.py`: one
fixed-shape graph per product shape, `<artifact>-r<rows>_l<length>.onnx`,
over one shared `<artifact>.weights`, int32 `input_ids`, a float16
`attention_mask`, the pad masked inside the graph with a finite -1e4, fp16
outputs; the manifest covers `vocab.txt` and the graph directory (`onnx_dir`).
A span graph takes `input_ids` and `attention_mask`, or, in its three-plane form,
the Float16 `input_high`, `input_mid` and `input_low` of the pair graph's second
form (below) and `attention_mask`; `OnnxSpanInference` picks the form from the
graph's input names, and any other input set fails the load. MiniLM-L6-v2's
package is the three-plane form in one shape, `r1_l256`, mean-pooled inside the
graph, so every span is its own run; it is the ONNX package on Linux and Windows,
where it is a required download (ADR 0085). The pair graph also
takes int32 `token_type_ids` and returns `[B]` `logits`.

The pair graph has a second form: the one aimodel hands for the cross encoder
(CEM, `BertForSequenceClassification`). Its inputs are:
- Float16 `input_high`, `input_mid` and `input_low` (base 64:
  `id = (high * 64 + mid) * 64 + low`);
- Float16 `attention_mask`;
- Float16 `token_type_ids`.

All are `[1, 512]`, in one shape, `r1_l512`, so every pair is its own run. It
returns fp16 `logits` `[1, 2]`. Column 0 is the classifier's logit, which the
seam reads. Column 1 is padding for an even output width, and the seam never
reads it. The graph applies no softmax, so the logit is raw, as in the int32
form. `OnnxPairInference` picks the form from the graph's input names: the
int32 set, or the three-plane set. Any other input set, or a `logits` narrower
than one column, fails the load as `InferenceFailed`. Tokenisation, truncation
and the ladder are the same for both forms. The seams (`OnnxSpanInference`,
`OnnxPairInference`) tokenise over `vocab.txt` with the BERT WordPiece
pieces (uncased, `[CLS] … [SEP]`, pairs longest-first), read the shape set
from the graph file names into the `ShapeLadder` (the port of the Swift
type: same `plan`, `shape_holding`, `capacity_for_length`; an empty input
is planned as one position and an input above the longest shape is
`InferenceFailed`), pad each chunk onto its planned shape, run that
shape's session (one per shape, created on first use and kept) and write
the fp16 results back as `f32` in input order; a non-finite value is
`InferenceFailed`.

Execution providers, in order, then the CPU provider: the lists
OnnxRuntimeLib holds for each unit (ONNXRUNTIMELIB_SPEC § 8; MODELRUNTIMEKIT_SPEC
§ The compute ladder, **Rust ONNX sessions**), the NPU's, then the GPU's:
macOS Core ML with `CPUAndNeuralEngine`, then Core ML with `CPUAndGPU`, with
OnnxRuntimeLib's model cache directory (`onnx_runtime_lib::default_cache_dir`,
ONNXRUNTIMELIB_SPEC § 8); Windows VitisAI, QNN, OpenVINO on its NPU
device, then DirectML; Linux VitisAI, OpenVINO on its NPU device, then CUDA,
MIGraphX. CorpusKit keeps no list of its own: each rung's session opens through
OnnxRuntimeLib (`onnx_runtime_lib::open_rung_session`). The set takes `default_cache_dir`'s result as it is (`cache_dir`
is `&Result<PathBuf, OnnxRuntimeError>`) and gives each rung its directory through
`onnx_runtime_lib::rung_cache_dir_from_default`: when `default_cache_dir` failed, the Neural Engine and GPU rungs fail
with its cause (`CacheDirNotCreated` or `CacheDirNotUtf8`) as `RungError::Providers`, which the walk reads as absent,
and the CPU rung loads as it would with a directory. Each rung reads its compiled entry through ModelRuntimeKit's
`onnx_compiled_entry_from_default` with that same result (MODELRUNTIMEKIT_SPEC § The compute ladder, Rust ONNX
sessions); CorpusKit keeps no entry read of its own (ADR 0131). The open starts no compile-ahead capture of its own.
Outside one (CorpusKit's non-hosted open), a rung whose entry is missing is skipped with the reason `<unit>: compiled
entry missing; not compiled at use` and nothing is queued; inside the serving child's capture the skip queues that
unit's compile ahead (MODELRUNTIMEKIT_SPEC § The model worker program, Models compile at install, not on first use;
ADR 0108). The requested unit (`OnnxGraphSet::open(directory, artifact, model_id,
cache_dir, unit)`, from `OnnxSpanInference::load(spec, dir, unit)` and
`OnnxPairInference::load(profile, dir, unit)`) drops every rung for an
earlier unit of neural-engine, gpu, cpu (the walk, `model_runtime_kit::walk_under_rule`):
a GPU request never tries the engine rung, and a CPU request tries only the CPU
rung. The walk keeps the first rung whose session opens on the smallest graph. A walk that loads nothing ends as
MODELRUNTIMEKIT_SPEC § The compute ladder, Rust ONNX sessions, orders it: a refused walk is `EngineRefused`, a walk
that ends on a failed rung is `LoadFailed` with that rung's error, and every no-rung ending
(`WalkFailure::NoRung`: every rung it tried was absent, a pinned unit with nothing to compile, or a rung skipped for a
missing compiled entry while it compiles ahead) is `ModelUnavailable("<model id>: <reasons>")`, with the walk's
reasons, each rung as `<unit>: <reason>` joined by `; `. That is ModelRuntimeKit's `unavailableBackend`: there is
nothing to run the model on, and nothing is wrong with the bundle. ONNX Runtime is initialized once per process by the
`onnx-runtime-lib` owner (ONNXRUNTIMELIB_SPEC): the library named by the
application's `ort_library` setting or `ORT_DYLIB_PATH`; the same library
again is success, another is a refusal.

Selection: the factories build on `configured_encoder_runtime()`
(`MOOTX01_ENCODER_RUNTIME`: `onnx`, the one runtime and the default when unset;
any other value, `candle` and empty included, is `ModelUnavailable` naming it),
or on the runtime `make_with_runtime` names. `onnx` with no runtime library or
no graph directory is `ModelUnavailable` with the reason.

Resolution: `model_dir_for` passes a slot when the `vocab.txt` sha256 matches,
the same check for both sets, and the model's file set is complete: `vocab.txt`
and the ONNX graph directory `<artifact>/` (`ArcticEmbedS`, `MiniLM-L6-v2`,
`MsMarcoMinilmL6CrossV1`). It does not
read `MOOTX01_ENCODER_RUNTIME`: a directory without the selected runtime's files
is that factory's `ModelUnavailable`.

Placement: `compute_placement()` on `SpanInference`, `SpanEncoder`,
`PairInference` and `PairScorer` returns the `ComputePlacement` (`unit`
`neural-engine` | `gpu` | `cpu`, `fallback_reason`, `provider`): the ONNX
seams report the unit of the list a session accepted, through that list's
provider (`neural-engine` or `gpu` through `coreml` on macOS, through
`vitisai`, `qnn`, `openvino`, `directml`, `cuda` or `migraphx` elsewhere,
`cpu` through `cpu`). Off the requested unit the placement is a fallback
whose reason is the walk's: each refused, failed or absent rung as
`<unit>: <reason>`, joined by `; ` (a gap reads `no <unit> provider in this library`).
A test double reports `None`, printed `cpu`.
The unit is the load path; a stack sample is the proof of where a graph
ran.

The Rust host loads any span encoder spec through `span_encoder_loader_for(spec, directory)`; `span_encoder_loader(directory)` is the Arctic case.

### 12.6 Encoder threads (Rust)

`ProviderSpanEncoder` encodes its `encoder_batch`-span chunks on `threads`
scoped threads at once, each chunk still one seam call, and reassembles the
vectors in input order: the thread count changes the wall clock and never
a vector, and a failing chunk surfaces as that chunk's error. The seam is
`Sync`, shared by reference; no model is copied. The count is
`MOOTX01_ENCODE_THREADS`, a positive integer that every launcher of a Rust
resident writes out (the service unit, the harness); absent or malformed,
`configured_encode_threads` falls back to the machine's available
parallelism and says so once on stderr. The Apple encoder runs on the
Neural Engine and applies no thread count; the Swift port reads the same
key for the activation log line only (`SpanEncoderThreads`). ADR-030 D6.

## § 13: Standalone sync and the erasure fact (S-211, S-217, S-218, S-248 to S-259)

Scope: the standalone 1.0 passage surface (`Corpus`, `BundleStore`, S-188). A GLK
estate has no `chunks` table; its erasure goes through LocusKit's erasure ledger.

### 13.1 The erasure record

A standalone expunge propagates as a replicated fact, not as a chunk update
(S-211). The fact is a row of its own table, declared by its own kit declaration,
kit-ID `"CorpusKitErasures"`, version 1, in the current version with no migration
step (CorpusKit is unpublished, S-188). It is not `removed_sources` (I-15), which
is local and deletable.

`corpus_erasures`:

| Column | Type | Meaning |
|---|---|---|
| `id` | UUID, primary key | `erasureUUID(sourceID, stamp)`, below; one row per expunge (S-250) |
| `source_id` | TEXT NOT NULL | the erased source |
| `physical_time` | INT NOT NULL | erasure stamp, full width (I-26) |
| `logical_count` | INT NOT NULL | erasure stamp, full width |
| `node_id` | INT NOT NULL | erasure stamp, full width |

The three stamp columns have the same meaning as on `chunks`. There is no Bool and
no wall-clock column: presence of the row is the fact. The table holds immutable rows (S-250): a local expunge inserts a new row, and no row is updated in place. A
standalone `Corpus` declares it at open, beside `RemovedSourceStore`; an attached
profile excludes it (Swift `attachedExcludedTables`, Rust `attached_excluded_tables()`). The store type is
`CorpusErasureStore` (INTERFACE § 7). Its reads (`erasureStamp` / `erasure_stamp`,
`allErasures` / `all_erasures`) fail when a held
row is unreadable or miskeyed when the read reaches it: a reached corrupt erasure is
never read as absent. Each port reports such a held fact as an operational error: Swift `StorageError.backendUnavailable` (CorpusErasureStore+StoredFact.swift:8, 18, 25) and Rust `CorpusKitError::DecodingFailure` (erasure_store/stored_fact.rs:10, 12, 18), with storage errors mapped to `StoreUnavailable` (store_unavailable.rs:6-7). These outcomes are the R-315 caller contract (§ 13.10; INTERFACE § 7). Re-ingest, `destroyRecallIndex` and a sync delete never remove
a row: the record is never retracted.

**Key (vector V1, S-250, S-255).** Each expunge writes its own immutable row: insert-if-absent by `id`, never updated in place. `erasureUUID(sourceID, stamp)` is the RFC 4122 version-5 UUID of the name `sourceID` US `physicalTime` US `logicalCount` US `nodeID` (each in base-10 ASCII; US is U+001F), under the erasure namespace. The erasure namespace is the 16 raw bytes `92becb59e7eba5559c7d7551183ce0b8`, the first 16 bytes of SHA-256 of the UTF-8 bytes of `CorpusKit.erasureNamespace:`, with no source appended. Both ports carry those bytes as a literal constant, computed once and never hashed at run time. The derivation is the RFC 4122 version-5 algorithm used for chunk ids. Golden vector e1: source `source-S` with stamp (100, 0, 1) gives `691659ef-2f6e-59c5-8109-aeecb39d7d2f`. The shared fixture `Tests/SharedVectors/corpus_erasure_identity_vectors.json` carries vectors e1 to e7 (erasure rows) and c1 to c10 (chunk ids, § 13.7); both ports run every case.

**Stamp.** The erasure stamp is minted from the estate's chunk clock at the
expunge's caller `now` (B-15, S-218 item 3), the same clock that stamps chunks.
Before it mints, the expunge raises that clock to the highest stamp among the
source's held chunk rows (any origin), inside the transaction that writes the
record, so the erasure stamp dominates every chunk of the source the device holds
and the local scrub covers all of them. The chunk clock exhausts only when a logical
carry needs physical time past `Int64.max` (I-26): the next stamp's logical count
would leave `[0, 65535]` while its physical time is already `Int64.max`. A held
chunk at physical time `Int64.max` whose logical count is below 65535 still has a
successor at that physical time, and the mint takes it; one at 65535 or above
leaves none, so the mint fails with `counterExhausted` / `CounterExhausted` and
nothing is written. Terminal stamps (S-248): a valid inbound stamp at physical time `Int64.max` is kept, and its erasure scrubs as any other. When the clock's last stamp is at `Int64.max` with logical count 65535, a later allocation for another source refuses with `counterExhausted`, and that refusal persists after reopen. Below logical count 65535 the successor is usable. In 1.1 a peer's terminal erasure stamp keeps this refusal, and no cap, reset or inbound admission bound is added; the inbound clock-stamp admission bound is deferred to the 1.2 federation gate (R-319).

**Clock floor.** The estate chunk clock never mints a stamp at or below an erasure
stamp the device holds, so a later ingest is a later stamp (S-218 item 4). At open
the chunk-clock seed is the maximum over the `chunks` rows and the `corpus_erasures`
rows, by the same selection (`selectChunkSeed` / `select_chunk_seed`) with the
larger input set. When the inbound seam stores an erasure stamp (§ 13.4) it raises
the wrapped storage's shared estate chunk clock (Swift `EstateHLCClock.shared(storage:)`,
Rust `EstateClocks::shared`) to at least that stamp. Rust expunge raises it over both the
held source frontier and the highest held chunk stamp, including when no chunks exist
(`corpus/expunge.rs:35-40`). A raise compares on (physical
time, logical count): an unseeded clock remembers the floor (the greater of any
earlier floor and this one) and installs the greater of its persisted seed and that
floor when the seed arrives (I-26), so a raise whose row the storage does not hold
(one inside a transaction that rolled back) still applies; a pending seed becomes the
greater of the seed and the stamp; a ready generator's last (physical, logical)
becomes the greater of the two. A raise never lowers the clock.

Rust `Corpus` raises the live clock to the current held source frontier before allocating on
its ingest routes (`corpus/chunk_for_estate.rs:7-9`). Sharded import captures the frontiers and raises only
those of input sources before any import stamp (`corpus/ingest_batch_import_sharded.rs:34, 77-92`). Canonical admission
rechecks the transaction's source frontier: a physical insert newly covered after allocation
keeps its original id and HLC but is stored scrubbed and excluded from counts and derived inputs
(`corpus/write_bundle_window.rs:53-58`). No remint or retry protocol is implied.

**Coverage (vector V2).** Stamps compare lexicographically on
(`physical_time`, `logical_count`, `node_id`). A chunk of the erased source is
covered iff its stamp is at or before the erasure stamp (equal is covered). V2:
erasure (100,0,1); chunks (99,9,9) and (100,0,1) covered; (100,0,2), (100,1,0) and
(101,0,0) not covered. A chunk stamped after the erasure is new content: a
deliberate re-ingest after an erasure is kept, not refused (S-218 item 4).

**Immutable rows and the folded frontier (vector V3, S-250).** A standalone expunge, a received erasure row and a redelivered row each insert if absent by `id`: a row whose id is already held is a no-op, and no held row is updated. The erasure frontier of a source is the maximum stamp, on (`physical_time`, `logical_count`, `node_id`), over every held row of that source, folded on read. Coverage (§ 13.2), the chunk-clock raise (§ 13.1, clock floor) and the identity frontier (§ 13.7) all read the folded frontier. The fold is commutative, idempotent and order-free, so devices that exchange rows in any order fold to one frontier. V3: rows (100,0,1) and (90,5,2) fold to frontier (100,0,1); rows (100,0,1) and (100,1,1) fold to (100,1,1). `allErasures` returns one (sourceID, stamp) pair per held row, ordered by source then stamp, so a source with several rows appears several times; `recordErasure` returns the source's maximum frontier after its insert (§ 13.10).

### 13.2 The scrub

The scrub clears `text` to `""` and `content_hash` to NULL on every covered chunk
of the source and recomputes the source's Merkle root, skipping scrubbed rows; with
no unscrubbed row left, `corpus_metadata.merkle_root` is NULL (I-2, I-13; S-218
item 5 amends S-200's stale `content_hash`). The scrub has one form, the
stamp-bounded one (`BundleStore.scrubText(sourceID:coveredBy:)` /
`scrub_covered(source_id, erasure)`): it scrubs only the chunks a given stamp
covers. Three paths run it, each after or with the erasure fact that covers it:
`Corpus.expunge`; the inbound seam; and ingest's canonical admission, which, when
the source holds an erasure frontier, scrubs the source's rows that frontier
covers inside the same transaction, so a chunk allocated before the frontier
advanced is stored scrubbed (Swift `BundleStore.insertForIngest`, Rust
`write_bundle_window`; the admission rule is in the clock-floor text of § 13.1).
No scrub runs without an erasure fact, because the fact is what replicates the
erasure (§ 13). In
the stamp-bounded form, in both ports, a held chunk whose stamp cannot be read
(`physical_time`, `logical_count` or `node_id` missing or not an integer, or
`logical_count` / `node_id` outside 32 bits) counts as covered: erasure wins when
coverage cannot be decided, as at the inbound seam (§ 13.4). Coverage is decided
per row in code, not by a column comparison in SQL, which cannot see an unreadable
stamp. `BundleStore.insert` stays first-write-wins. Expunge and inbound erasure apply use the
source's folded frontier (§ 13.1), not a single fact's stamp; the public bounded scrub also accepts
a caller-supplied stamp.

### 13.3 The manifest

`CorpusKitSync.manifest(zoneIdentifier:)` declares two `SyncedTable`s:
`chunks` (bidirectional, `.appendOnly`, primary key `id`, unchanged) and
`corpus_erasures` (bidirectional, `.appendOnly`, primary key `id`, tombstones not
allowed). Its `schemaVersion` is 2: the synced shape gained a table
(CONVERGENCEKIT_PLAYGROUND_RULES Rule 8). The manifest version is the synced
shape's own, independent of the store declarations (`"CorpusKit"` v5,
`"CorpusKitErasures"` v1); no device on version 1 exists. The scrub is local; the
erasure replicates as its own row, and no remote chunk update is admitted (S-211
item 2).

### 13.4 The inbound seam

`CorpusInboundSyncStorage` is the standalone sync composition primitive (S-218
item 7): a `Storage` that wraps the standalone storage and is the storage a sync
engine is handed. Swift composes it through
`CorpusKitSync.inboundStorage(wrapping:)`, Rust through
`CorpusInboundSyncStorage::new(storage)`. Its rules apply to the sync-tagged writes
the engines use (`insertSync` / `upsertSync` / `deleteSync`; Rust `insert_sync` /
`upsert_sync` / `delete_sync`) and hold whichever of insert or upsert the engine
calls (S-217):

- **Keys.** A chunk `id` or an erasure `id` is a key only as a typed UUID or as the
  canonical 36-character hyphenated text (8-4-4-4-12 hex digits) in either case.
  Any other value (braced, simple or `urn:uuid:` text, other text, another type, or
  no `id`) is refused with the constraint-violation error (Swift
  `StorageError.constraintViolation`, Rust `ConstraintViolation`) and nothing is
  written, chunk writes included: forwarded, it would store a non-UUID in
  `chunks.id` and make every later chunk read fail. An accepted `id` is stored as
  the typed UUID (Swift `.uuid`, Rust `TypedValue::Uuid`), never as the spelling it
  arrived in: canonical text in upper, lower or mixed case is parsed to the UUID
  first, so the storage holds one encoding of every key. The held-id lookup
  (write-once, the erasure merge) and the stamp-bounded scrub (§ 13.2) match by that
  typed UUID, so two spellings of one UUID are one row and every chunk of an erased
  source is reached by its scrub, whatever case its id arrived in.
- **`chunks` insert or upsert.** The checks run in this order. (1) Id form: the
  `id` must be a key (above). (2) Lifecycle: validate using the transaction row store and
  wrapped storage identity; unresolved intent, unreadable state or an initialized-but-unbound
  instance is an operational refusal even for a held-id-only duplicate (§ 13.9).
  (3) Write-once: if a row with that `id` is held, the write changes nothing and returns
  normally (I-3). The held-id lookup matches the typed UUID (Keys, above), so a second spelling
  of a held id changes nothing. (4) Source: a row whose
  `source_id` is missing or not text is refused with the constraint-violation error
  and nothing is written; a non-text value would otherwise reach the TEXT column
  coerced and skip the erasure lookup, which keys on the text. (5) Coverage: if
  `corpus_erasures` holds a row for the value's `source_id` and the chunk's stamp is
  covered by the folded frontier (V2), the row is stored scrubbed: `text` `""`, `content_hash` NULL, every
  other column as received (S-218 item 2). A chunk whose stamp columns cannot be read
  counts as covered. A held erasure row whose stamp cannot be read fails the write
  (Swift `StorageError.backendUnavailable`, CorpusErasureStore+StoredFact.swift:8-25; Rust
  `StorageError::BackendError` carrying the `DecodingFailure` text, inbound_sync_storage/corpus_error.rs:5-6) and nothing is written: an unreadable erasure is never read as
  "no erasure". Otherwise the row is stored as received. A chunk write does not touch
  `corpus_metadata`: the held root stays unchanged even for a newer uncovered chunk.
  Every `Corpus` open recomputes roots from the canonical rows, in both ports.
- **`corpus_erasures` insert or upsert.** The row is refused, with nothing written, when its `id` is not `erasureUUID(source_id, stamp)` for the row's own stamp (typed, or its canonical text in either case), when `source_id` is missing or not text, or when a stamp column is missing or not an integer, or `logical_count` / `node_id` is outside 32 bits: Swift throws `StorageError.constraintViolation`, Rust returns `ConstraintViolation`. Otherwise the row is stored under the typed UUID (Keys, above) if its id is absent; a held id changes nothing and the write returns normally (S-250, an immutable row). The stamp-bounded scrub then runs for that source with the folded frontier, also after a no-op write, and the source's `corpus_metadata` row is always written, with a NULL root when no unscrubbed chunk remains, in one transaction where the storage offers one. The folded frontier then raises the wrapped storage's shared estate chunk clock (Swift `EstateHLCClock.shared(storage:)`, Rust `EstateClocks::shared`) to at least that stamp, never lowering it (§ 13.1, clock floor).
- **Conflict target.** A `chunks` or `corpus_erasures` upsert conflicts on `id`
  whatever conflict columns the caller names (Swift `conflictColumns`, Rust
  `conflict_columns`; `["source_id"]`, `[]` or any other list), in both ports, so no
  caller-chosen column can select another held row and replace it. A row under a
  new key is stored beside the held rows, which are unchanged; a row under a held
  key meets only the rules above (write-once for a chunk, insert-if-absent for an erasure).
- **`corpus_erasures` delete.** A no-op returning 0 rows: the record is never
  retracted.
- **Table names.** Sync-tagged writes recognize `chunks` and `corpus_erasures` in any ASCII
  letter case, apply the same rules, and forward them under the canonical lower-case name;
  `chunks` deletes are forwarded under `chunks`. This matches SQLite table-name resolution.
- **Everything else** forwards unchanged to the wrapped storage, except the row store (Swift `rowStore`, Rust `row_store()`) and `transaction`, which hand back a row store that applies these rules.

`CorpusKitSync.enable` supplies the seam through normal public engine initialization
(§ 13.9). No shipping standalone application composer invokes that primitive; owned
tests exercise it, including real Federation delivery (S-218 item 7).

### 13.5 Outbound payloads and the send boundary (S-256)

Status: implemented in both ports. Expunge drops the covered chunks' queued outbox entries and
fences their keys, in its own transaction; the inbound seam repeats the same retirement on receipt
of an erasure.

**Contract.** S-218 item 6 is met by dropping the queued outbound payloads of the covered chunks
and by a durable fence. Inside the expunge's one transaction, beside the S-230 outbox drop, expunge
retires the exact covered chunk row keys (the typed UUIDs of the scrubbed chunks) in every
initialized engine (§ 13.9), whether it is enabled or disabled:

- Swift, CloudKit: `OutboxStore.deleteEntries`, `OutboundFenceStore.fenceEntries` with
  `CKSideSchema.outboundFenceTable`, and `PendingSkewQueue.deleteEntries` with
  `CKSideSchema.pendingSkewTable`.
- Swift, Federation: `FedOutboxStore.deleteEntries`, `OutboundFenceStore.fenceEntries` with
  `FederationSyncEngine.outboundFenceTable`, and `PendingSkewQueue.deleteEntries` with
  `FederationSyncEngine.pendingSkewTable`. Both use the `chunks` table and batches of 449 keys
  (CorpusSyncEngineStateStore.swift:72-98).
- Rust, Federation: `fed_outbox_delete_entries`, `fed_outbound_fence_entries` and
  `fed_pending_skew_delete_entries`, in batches of 449 keys so each statement stays below 900
  bindings (`retire_chunk_keys_in`, sync_engine_state_store/retire_chunk_keys_in.rs:7-21; called from expunge at
  corpus/expunge.rs:50-51 and from the inbound seam at inbound_sync_storage/erasure.rs:43).

Both ports delete every held pending-skew version of the covered keys in the same transaction as
the outbox drop and fence. The keys come from canonical erasure coverage, not the queue HLC;
unrelated tables and sources, newer chunks and re-added ids are preserved. A batch of 449 UUIDs
allows two spellings each plus the table predicate (899 binds); the next single key needs three.
An engine never initialized is not called. The composition does not read a foreign side
declaration, probe with `tableExists`, or ensure a schema merely to fence. ConvergenceKit dedupes the
keys; errors propagate and roll the expunge back. A fence is kept forever, so a delayed notification
cannot requeue an erased key; a re-add derives a new key (S-249) and is not blocked.

If the composition state cannot be read, expunge fails and writes nothing (§ 13.9).

**Send boundary (S-256).**

1. The point is the commit of the expunge's application rows (the scrub and the erasure row). An
   outbound send is before the erasure if the engine's last fence read before its transport ran
   before that commit; it is after the erasure if the read saw the committed fence.
2. Enqueue: every outbound enqueue checks the fence in the same transaction as its append, and a
   fenced key is not appended. A delayed insert committed before the expunge, delivered to an
   observer after it, is therefore not appended.
3. Send: a push re-checks the fence for every entry after authorisation and immediately before it
   hands the batch to the transport. Fenced entries are dropped and their outbox rows deleted.
4. A check that runs before the expunge commits is a pre-erasure send. A batch already handed to
   the transport cannot be recalled, and no ordering is promised across synchronisation
   transports. If the chunk arrives first, the erasure apply scrubs it; if the fact arrives
   first, the receiver stores the covered chunk scrubbed (§ 13.4).
5. A receiver covers a chunk in either arrival order (§ 13.4).

**Proof status.** The `CloudKitSchemaAdapter` test double calls the public `CKSideSchema.ensure` as a normal
initialisation and proves the schema, outbox and fence. It is not a CloudKit engine proof. The real
CloudKit engine and transport proof waits for the public test-support product
`ConvergenceKitCloudKitTestSupport`; until it lands, no CloudKit transport pass is claimed. The real
Federation transport scenarios are listed in § 13.6. The Federation commit window remains unproved.

### 13.6 Gates

Twin, both ports: Swift `CorpusErasureSyncTests`, Rust `corpus_erasure_tests`
(a module of the `main` test program). Devices are standalone `Corpus` instances on
their own storages; delivery is the seam's `upsertSync` (and `insertSync`) carrying
what an engine ships: a chunk read before the sender's expunge, an `{id}`-only
upsert per locally scrubbed chunk, and the sender's erasure row. They cover: the
two-device expunge (receiver's chunks scrubbed, root NULL); a late pre-erasure
chunk stored scrubbed, and a held scrubbed chunk staying scrubbed; a post-erasure
chunk kept; two expunges writing two immutable rows whose folded frontier is the maximum stamp; re-ingest after erasure kept and recalled; the record surviving re-ingest,
`destroyRecallIndex` and a seam delete; a non-erased source unchanged; a held,
uncovered chunk of a non-erased source redelivered with different text, by upsert
and by insert, keeping its stored text and `content_hash` (G7b, write-once); the
local expunge's fields, `removed_at == now` and the NULL root after reopen; the
two-table manifest at version 2; the attached exclusion; a reopened expunging device
ingesting at an earlier `now` than the erasure and stamping every new chunk after it,
which a peer holding the erasure stores with text (G11); a receiver whose clock is
behind a received erasure stamping every later chunk after it (G12); an inbound
erasure row that is mis-keyed, or has an unreadable `source_id` or stamp, refused
with nothing written (`g13MalformedOrMiskeyedErasureIsRefused` / `g13_malformed_or_miskeyed_erasure_is_refused`); a
lower inbound erasure stamp leaving the held row (Swift `v3LowerIncomingStampKeepsHeld`,
Rust `v3_erasure_merge_keeps_the_maximum_stamp`), and the scrub with the stored stamp
still running after it (Swift `c3LowerInboundErasureScrubsWithTheStoredStamp`, Rust
`c3_lower_inbound_erasure_scrubs_with_the_stored_stamp`); a receiver holding a
source's chunks stamped ahead of its own clock expunging the source at an earlier
`now`, every held chunk scrubbed (text, `content_hash`, root) and its erasure
scrubbing the sender's copies (G14); a held chunk whose stamp cannot be read
(both ports: `logical_count` 2147483648; Swift also `node_id` 2147483648 and a text
`physical_time`) covered by an erasure at the same physical time, by the expunge and
by an erasure received at the seam (Swift also by the public
`scrubText(sourceID:coveredBy:)`) (R2); an erasure `id` in braced, simple or `urn:uuid:` text refused,
a chunk `id` so spelled refused with nothing written whether or not that UUID is
held, and the canonical text in upper or lower case accepted (R4); an uncovered
chunk delivered under a lower-case and under a mixed-case canonical text id, then
covered by a received erasure and, separately, by a local expunge, leaving no row of
the source with text or a `content_hash` (K1, Swift
`k1TextSpelledChunkKeysAreStoredTypedAndScrubbed`, Rust
`k1_text_spelled_chunk_keys_are_stored_typed_and_scrubbed`), and the same UUID redelivered in another
spelling with changed text leaving exactly one row, unchanged, with an erasure sent
under each spelling of its key staying one row under the typed key (K1, Swift `k1RedeliveryUnderAnotherSpellingIsWriteOnce`, Rust
`k1_redelivery_under_another_spelling_is_write_once`); a held erasure
whose stamp cannot be read failing `erasureStamp` / `erasure_stamp` and
`allErasures` / `all_erasures` with a structured error (§ 13.10) and failing an inbound
chunk of its source with nothing written (R5); an inbound chunk whose
`source_id` is missing or not text refused with nothing written (R6); and, on the
InMemory and SQLite backends, a new-key chunk and a new-key erasure upserted with
conflict columns `["source_id"]` and with `[]` each stored beside the held rows,
which are unchanged, and a held source's erasure then sent the same way contributing
to the folded frontier without updating held facts (M2, Swift `m2UpsertConflictsOnIDWhateverTheCallerNames`, Rust
`m2_upsert_conflicts_on_id_whatever_the_caller_names_for_chunks` and
`m2_upsert_conflicts_on_id_whatever_the_caller_names_for_erasures`). Both ports
gate the single transaction of the expunge on a SQLite estate (Swift
`k2ExpungeIsOneTransactionWithTheScrub` (K2), Rust
`k2_expunge_is_one_transaction_with_the_scrub` (K2)): a scrub refused by a
`BEFORE UPDATE ON chunks` trigger fails the expunge and leaves no erasure row, every
chunk row of the source (text and `content_hash` included) unchanged, the old root,
and no `removed_sources` row, so the source stays in recall. The clock suites gate
the unseeded floor (R7): a raise while unseeded,
then a seed below it, stamps after the raise (Swift
`EstateHLCClockTests.raiseWhileUnseededIsAppliedWhenTheSeedInstalls`, Rust
`estate_clock_tests::raise_while_unseeded_is_applied_when_the_seed_installs`). And
V1 (the golden of § 13.1), V2, and V3 (immutable rows folded to the maximum). The outbound fence is gated by the transport and fence scenarios of § 13.5 and § 13.6; § 13.10 gives the run status.

### 13.7 Chunk identity after erasure (S-249)

A chunk ingested on a device that holds a folded erasure frontier F for its source derives its
id from a fourth name field: `sourceID` US `startOffset` US `text` US `erasure:` followed by
`F.physicalTime`, `F.logicalCount` and `F.nodeID` in base-10 ASCII joined by `.` (for example
`...US erasure:100.0.1`). Namespace and algorithm are those of I-1. A source with no held erasure
derives exactly the three-field name, so every existing id and golden vector stands. Vectors c1
(no frontier) and c2 (frontier (100,0,1)) of the shared fixture are the examples; both ports run
c1 to c10.

Within one frontier a duplicate ingest derives the same id and is a no-op (I-3); a scrubbed row is
never overwritten. A re-add after a later erasure derives another id, and the old id stays
scrubbed. Inbound receivers need nothing new: the seam accepts any UUID-form chunk id and judges
coverage by the chunk's own stamp (§ 13.4).

Known limit (stated exactly, S-249): a device that never held the source's chunks and had not yet
received the erasure, ingesting identical text at the same offset, derives the old three-field
id. Its peers keep their scrubbed row (write-once), while it keeps the text until a later erasure
covers it. Closing this would need a remote update, which S-217 forbids. Two devices that
re-add identical text under different frontiers hold two copies; recall aggregates by source, so
the effect is storage only.

### 13.8 Ranking visibility and derived cleanup (S-251)

**Boundary.** From the commit of an inbound erasure on a device, no standalone ranking surface on
that device ranks a covered chunk, in the same process or after reopen. The surfaces are
`Corpus` recall (BM25, binary and float, including nearest and farthest where present) and
source aggregation, scoped reads included, and the direct public `HybridRecall` helper.

**Check.** A chunk is covered when its stored stamp is at or before the source's folded frontier
(V2). A chunk whose stamp cannot be read, under a source with a held frontier, is covered. Every
surface applies the check before its candidate limit, fusion and final limit. A reader whose
check cannot run (a read error) fails closed with a structured error and never returns covered
entries. The check reads stored rows, so it holds before cleanup has run. Float nearest admits
candidates through the public predicate search. Binary recall expands its search until enough
admitted candidates survive or the search is exhausted; float source aggregation exhausts the
admissible population (Swift nearest requests the canonical admission count, Swift farthest
expands the exact search, and Rust exhausts the predicate search for either direction).
No fixed overfetch bound is claimed. Rust standalone `Corpus` keyword reads and scoped engine keyword reads use the fallible `InvertedIndexStore::top_k_within` admission path; unscoped engine reads use `top_k`. A failed load is returned rather than cached as an empty index, as in Swift.

**Cleanup.** Cleanup removes the derived state of exactly the chunk ids that the scrub covered:
BM25 rows, chunk-source map entries, and every held model's vector rows, plus any vector row of
those chunk ids whose key does not decode. It is idempotent, and it
is re-run at open for any covered chunk that still carries derived state. It never marks the whole
source removed, so a later re-add stays visible. A failed or interrupted cleanup is retried, and
the check holds across the failure, the retry and reopen. A post-apply hook alone is not
sufficient; the check closes the window.

**Training and reindex.** A reindex or a training run never embeds a covered chunk, including an
empty-scrubbed input row.

**Scope.** This is the standalone surface only. The attached content engine (`CorpusContentEngine`)
is not changed by this contract.

### 13.9 Engine initialisation state (S-259)

The composition owns a durable local table, `corpus_sync_engine_state`, under the kit declaration
`CorpusKitSyncEngineState` version 1. It has `engine_kind` TEXT as its primary key and
`initialization_state` TEXT, holding `initializationIntent` or `initialized`; it has no Bool column and
no date column. It is local and is never replicated; the manifest is unchanged (§ 13.3). Swift engine
kinds are `federation` and `cloudKit`; Rust has only `Federation`, and no CloudKit backend is invented.
An unreadable row or an unsupported kind fails closed as an operational error (Swift
`StorageError.backendUnavailable`, CorpusSyncEngineStateStore.swift:31, 65; Rust
`StorageError::BackendUnavailable`, sync_engine_state_store/states_in.rs:10, 15, initialized_engines_in.rs:21, 26, operational.rs:3-4). Unresolved intent and an unbound side schema receive the same refusal (S-295). At the `Corpus` boundary, Rust `Corpus::expunge` returns this refusal as `CorpusKitError::StoreUnavailable` (R-220, section 6); Swift `Corpus.expunge` rethrows `StorageError.backendUnavailable` unchanged.

The standalone profile (`CorpusKitStandalone`) counts this declaration as one of its components, in both ports;
it stays its own kit declaration with its own ledger row.

**Profiles own no tables (ADR 0299).** CorpusKit's two profile declarations, `CorpusKitStandalone` and
`CorpusKitAttached`, list no tables and no indices; each records only its version under its own kit ID. Every
table belongs to exactly one component declaration, which creates it under its own kit ID with its own ledger row,
the rule GeniusLocusKit's composite follows (GENIUSLOCUSKIT_SPEC I-16, ADR 0290). The standalone passages table is
a component declaration of its own. A fresh store opens each component, then the profile. `Corpus`,
`InvertedIndexStore`, `CorpusDocumentStore` and `CorpusKitSync.enable` open their own declarations on a profile
store and are admitted. A caller outside CorpusKit reaches the components only through
`CorpusSchemaProfile.attachedComponentDeclarations` / `attached_component_declarations()` and
`standaloneComponentDeclarations` / `standalone_component_declarations()`, never by naming a component;
GeniusLocusKit's provision, its shared-content migration and its replicator table list take the attached
components through that call. The profile's version is the sum of its fixed components' versions: the standalone
profile is 20, or 21 in a build with standalone passages, and the attached profile is 17, in both ports.
`CorpusKitPassages` (version 1, the passage-indexing kit) is not a profile component: it is opened only when
passage indexing is turned on, as a kit new to the store with its own row, so turning passages on never makes a
store read as below current. A store whose profile is current but which lacks a component row is refused at open
as any older store is (I-20a).

A store from before the split (a profile row carrying the tables and no component rows) is converted only by
`Corpus.migrate` at upgrade. The legacy profile ladder brings it to the split point and ends there. Each component
is then recorded at its split version through PersistenceKit's admitted entry with a tables-free bootstrap
declaration carrying the component's kit ID and that version (PERSISTENCEKIT_SPEC, Who runs the ladder: a kit new
to the store with none of its declared tables present has its version recorded and gets no DDL, which is true here
because the legacy ladder has just laid those tables out). Each component's own ladder then runs any later hops in
the same run, and the profile moves by version only. The pre-split path uses frozen copies of each component's
version and layout as of the split, never the live ones, so a later component change needs nothing added to it.
The legacy ladder and the bootstrap declarations are internal to CorpusKit's migrations target. After the split
every schema change is a component hop.

Rules:

1. Intent first. `CorpusKitSync.enable` records `initializationIntent` for the kind durably
   before the engine's public normal initialisation of its side schema, and finalises the record to
   `initialized` on success.
2. A failed initialisation after intent leaves `initializationIntent` in place. An unresolved
   intent makes expunge and apply fail closed with a retryable operational error, not a
   constraint violation.
3. Disable never forgets. Disabling an engine keeps its recorded state, so expunge still fences
   its keys (§ 13.5).
4. Re-enable never downgrades `initialized`. A pending skew found during enable keeps the
   `initialized` state, and the retry applies.
5. A failure to write the state keeps the intent. The public disable attempt or error propagates.
6. The record is not a same-instance owner registration. After reopen, the composition requires
   the engine's normal public initialisation before any foreign operation, or returns a structured
   refusal.
7. No `tableExists` inference, no read of a foreign side declaration, and no schema ensure merely
   to fence. Matching an engine to its kind is a caller precondition, not a runtime guarantee. An
   engine never initialised has no queue and owes no fence.

The lifecycle refusal is gated by `lifecycleRefusalIsBackendUnavailable` /
`lifecycle_refusal_is_backend_unavailable`.

Runtime registrations use weak storage identities and do not retain estates or transfer to a
reopened storage instance. Inbound retry replay may use an in-progress binding after the engine's
public schema registration, but only if the durable record is already `initialized`; an unresolved
intent remains an operational refusal. For inbound chunk insert or upsert, malformed id refusal
precedes lifecycle validation; validation uses the transaction row store and wrapped storage identity
and precedes held-id write-once, source, coverage and write. An unreadable lifecycle or an
initialized-but-unbound instance likewise refuses even a held-id-only duplicate (Swift
`CorpusInboundRowStore+Rules.swift:6-53`; Rust `inbound_sync_storage/chunk_write.rs:6-62`).

The public surface is in INTERFACE § 7: `CorpusSyncEngineStateStore`, `CorpusKitSync.enable`,
`CorpusKitSync.pull` (engine pull, then reconcile; it returns the exact `SyncReceipt`, and fails
when the cleanup fails) and `Corpus.reconcileErasureDerivedState`.

### 13.10 Status and open items

**Implemented in both ports:** the fourth identity field (§ 13.7); the folded-frontier reads and the
insert-if-absent rule (§ 13.1, § 13.4); the ranking check and derived cleanup (§ 13.8); the composition
state and its APIs (§ 13.9); and the outbox drop and fence in expunge and on receipt (§ 13.5). The
public signatures are in INTERFACE § 7.

Final acceptance is not yet claimed.

**Not yet proven:** the real CloudKit engine and transport proof, which waits for the public
test-support product `ConvergenceKitCloudKitTestSupport`. The generic `enable` and `pull`, the
`cloudKit` kind included, are not blocked by it.

**Parity and caller-contract status:** the standing both-port parity contract (I-7) still applies.
Items 1 and 3 state R-315 caller contracts, not waivers or open parity gaps.

1. Unreadable or miskeyed stored erasure facts: a read or write that reaches the row fails closed;
   a refused write changes nothing. This per-port outcome is the R-315 caller contract in INTERFACE § 7.
   A source-scoped read, or an inbound chunk of that source under a key not already held (a held key
   is a write-once no-op that returns before the erasure check), reaches a corrupt fact stored under
   that source;
   whole-table reads and a fresh Corpus open reach every fact. A requested-key write also reaches the
   row occupying that key, even when a source-scoped read does not. This can arise only from storage
   corruption. Swift returns `StorageError.backendUnavailable` (CorpusErasureStore+StoredFact.swift:8, 18, 25);
   Rust returns `CorpusKitError::DecodingFailure` (erasure_store/stored_fact.rs:10, 12, 18), or `StorageError::BackendError`
   carrying that text inside the inbound seam (inbound_sync_storage/corpus_error.rs:5-6). Rust maps storage errors
   to `StoreUnavailable` (store_unavailable.rs:6-7).
2. Pending-skew retirement is implemented in both ports (§ 13.5).
3. Direct helper frontier contract (R-315): Swift `Chunk`'s content-addressed initializer,
   `Chunk.deriveID` and `Chunker.chunk` qualify the id when given a frontier and derive the legacy
   three-field id without one. Rust `Chunk::content_addressed`, `Chunk::derive_id`, `chunker::chunk`
   and `chunk_with_default_hlc` take no frontier, derive the three-field id and do not refuse an
   unqualified use; the chunker's only error remains `CounterExhausted`. Rust's public
   `Chunk::derive_id_with_erasure_frontier` supplies qualified derivation. Using an unqualified
   direct helper to write a source back into an estate after a held erasure is a caller error;
   estate writes go through the frontier-aware `Corpus` ingest path in both ports. This parity
   difference is a caller contract bounded by current callers, not enforced by the type system.
4. Engine availability: Swift has `cloudKit` and `federation`; Rust has `Federation` only, matching
   the existing backend availability rather than waiving parity for the shared Federation behavior.
Both ports validate each consumed stored fact's key against its source and full stamp
(`CorpusErasureStore+StoredFact.swift:6-21`, `erasure_store/stored_fact.rs:7-21`).

**Known limit:** § 13.7.

## The Neural Engine rule (2.37.0)

A compile that met a Neural Engine refusal is never cached or used under the
engine's label, for an encoder or a classifier. The compute fallback ladder keeps this guard on every
engine rung and makes the refusal a recorded step down: the next unit loads afresh (the GPU, then the CPU),
never a held or failed load.

**Swift (Core AI).** When the engine has no resources (`Code=54 "no ANE resources (transient;
retry)"`), Core AI does not throw: MPSGraph compiles the whole graph for the GPU and caches that
program under the asset's entry, which every later load reuses. The refusal is read where it is
recorded, the process's own unified log (`OSLogStore`, current process, subsystem
`com.apple.metalperformanceshadersgraph`): `ANE load failed!` and `Full compile with ANE as preferred
device failed. Falling back to full compile on GPU.` mark exactly the refused compiles (measured: 8 of
8 refused loads in a 24-model run, none of 16 clean; `Code=54` itself is on stderr only).
`CoreAIEngineGuard.compile` runs a load (one attempt; the load is the model open and the functions taken from it before it returns: the encoders' entrypoint probe, a fact-chain or lattice loader's functions through ModelRuntimeKit's `CoreAIModelLoad`, MODELRUNTIMEKIT_SPEC § The compute ladder; a function load that throws fails the load, and so its rung, as a failed open does), reads the log since the first attempt began (with a 50 ms margin), and on a
refusal removes the asset's compiled entry for this process (the install's exact-path rule,
ModelRuntimeKitProviders' `CoreAICompiledCache`) and throws `CoreAIEngineRefusal`; the value is dropped. The refusal carries
every marker line the read found, in logged order, not only the first, so a caller can tell Core AI's own GPU
fallback (`Full compile with ANE as preferred device failed`) wherever it falls (MODELRUNTIMEKIT_SPEC § The compute
ladder, Under Wait).
On Core AI 1.0.0b3 / macOS 27.3 macOS can purge a specialized model's Neural Engine program; every engine load then fails within milliseconds with `NSError` domain `Foundation._GenericObjCError`, code 0 (text `The operation couldn’t be completed. (Foundation._GenericObjCError error 0.)`; aned logs `isPreCompiledModel=1, existsInCache=0, errno=2`), and Core AI never respecializes. What is purged is aned's own copy of the program (under `/Library/Caches/com.apple.aned`, which the user cannot read), while the product's entry stays (measured by the ModelRuntimeKit order).
When the load throws that (ModelRuntimeKitProviders' `CoreAICompiledCache.isPurgedSpecialization`), `compile` clears the asset's compiled program through ModelRuntimeKitProviders' `CoreAICompiledCache.purge(package:root:)` with the guard's `cacheRoot`, which drops this process's entry under that root and, when that root is the default root, aned's copy, and fails the load with that error. The purge takes up to two steps: under the default root, Core AI's own `AIModelCache.deleteEntries`, which drops aned's copy; then the exact-path removal of the asset's directory under this process's cache folder, since `deleteEntries` alone leaves the product's entry in place (MODELRUNTIMEKIT_SPEC § The model worker program, When an entry goes missing; ADR 0235). A refusal's clear stays the exact-path removal above, since what a refusal cached is the GPU program under the product's entry. It does not load again (ADR 0062). With the entry gone, the unit is a missing entry, which `mootai` compiles ahead, out of any request (MODELRUNTIMEKIT_SPEC § The model worker program, Models compile at install, not on first use). At install, the install's compile follows the clear.
The purge signature itself is not a refusal (`ModelProcessPolicy.isEngineRefusal` and the encoders' `isRefusal` are false for it), so the ladder walks on as for any engine failure and a `.wait` process is not stopped. When the log read for that same load also finds a refusal, the refusal wins, as every doubt here discards more (below): `compile` clears through `CoreAICompiledCache.purge(package:root:)` with the guard's `cacheRoot`, as for the purge, and throws `CoreAIEngineRefusal`, whose `removedEntries` counts the assets the purge cleared, so a `.wait` process stops.
Any other error clears nothing. The match is the domain and code alone: Core AI's own load failures carry their own errors and never match; another Objective-C failure without an `NSError` inside an engine load would, costing one clear and one compile ahead. A
refusal logged by another compile of the process at the same moment refuses this one too, and a log
that cannot be read is a refusal: both discard more, never less. A log switched off reads empty, so the
reader proves it is live: it writes a canary with a fresh token under the product's subsystem and reads it
back with the MPSGraph lines; a missing canary is an unreadable log, whatever switched logging off
(`OS_ACTIVITY_MODE` set to `disable` or `off`, the measured values, is refused at once as a fast path). Every product Core AI compile runs
under it: the encoders here (`CoreAIEntrypointModel`, the engine attempt only, under the guard the process sets in
ModelRuntimeKit's `CoreAIModelLoad.engineGuard`, as `mootai` does when it starts: the GPU and CPU attempts are the
reported fallback and ask for no engine, so an unreadable log never takes the fallback away; a refusal is
`EncoderError.engineRefused`, whose text says "transient", so the engine rung retries it (§ 12.2), then takes
its explicit, reported fallback and re-attempts the engine later), and the engine rung of every
fact-chain load: the finders, the Arctic selector, the FDC classifier, the judge, the Tiny engine and
LLMLingua (FACTEXTRACTIONKIT_SPEC § The compute ladder: a refusal there is a recorded rung and the load moves
to the GPU, then the CPU; the GPU and CPU rungs are not guarded). An install recompile and a child-death clear
both recompile through those same loads; the product keeps no load sentinel, since every LLMLingua export loads in the `mootai` child (ADR 0155; Status: the in-process LLMLingua w8a16 load and its `CoreAILoadSentinel` recovery remain until that change lands). The product's process names are `mootai`, `mootx01` and `mootx01-daemon`, bare executables whose cache folder is their name; an install, an upgrade, and the clear after the `mootai` child dies remove an asset's entries under each of them and under no other program's name, while the engine guard removes only its own process's entry (with aned's copy of it, on the purge signature, and under the default root): the one in the folder Core AI writes for this process, which ModelRuntimeKitProviders' `CoreAICompiledCache.cacheFolderName()` names (the bundle identifier when the process has one, else its process name; MODELRUNTIMEKIT_SPEC § The model worker program, When an entry goes missing; ADR 0150). Those clears take no bundle identifier: the product compiles Core AI entries only in `mootai`, so a bundled product app, which loads in its own process and compiles nothing, keeps no entry to clear (MODELRUNTIMEKIT_SPEC § The model worker program; ADR 0153).
The purge recovery is Swift-only: the signature is Core AI's (Swift's Objective-C error bridge), and Rust loads through ONNX Runtime's Core ML execution provider, whose own compiled-graph cache (`onnx-coreml`, OnnxRuntimeLib's `default_cache_dir`, ONNXRUNTIMELIB_SPEC § 8) holds Core ML plans, not Core AI's precompiled engine entries, and carries no such error; it keeps only its refusal clear, `onnx_runtime_lib::remove_cached_graph` (ONNXRUNTIMELIB_SPEC § 8). A session whose build the engine refused is cleared by ModelRuntimeKit's rung outcome, which the set reads at load, at a later shape and at a re-attempt alike (MODELRUNTIMEKIT_SPEC § The compute ladder, Rust ONNX sessions; ADR 0095). The engine check's refusal (the session opened, and the process log shows the engine refused its plan, below) never reaches the rung outcome, since the set makes it itself, so the engine check clears that plan through `remove_cached_graph`, at load, at a later shape and at a re-attempt alike (ADR 0106). Either clear ends the refusal's reason the same way (below).

**Rust (ONNX Runtime, Core ML provider).** The provider asks for `CPUAndNeuralEngine`; with the engine
held elsewhere Core ML builds the plan for another unit and the session still reports the engine
(measured: the Arctic test passed reporting `neural-engine`). The provider exposes nothing to ONNX
Runtime; Core ML logs `Hardware fall back after plan build failure.` (subsystem `com.apple.coreml`) in
the process's log (4 such lines with the engine held, none with it free). Rust has no OSLog binding, so
`engine_refusal` reads it through `/usr/bin/log show` for the process id over the seconds since the
session's creation began; a log that cannot be read is a refusal, as is a read not done within 10 s (the
child is killed). The read proves the log is live the way Swift's does: a canary with a fresh token goes to
the unified log through `syslog(3)` and must come back with the Core ML lines (`OS_ACTIVITY_MODE` set to
`disable` or `off` is refused at once as a fast path). `syslog(3)` and `/usr/bin/log` are unix: on any other
platform (Windows) there is no unified log, so the canary is written to stderr, nothing reads it back, and the
read is an error: `refusal_since` reports a refusal ("the process log could not be read"), never a clean compile.
No product path reaches that answer there, since the check runs on macOS only and applies to an engine session whose provider the Neural Engine's list names (`onnx_runtime_lib::provider_lists(NeuralEngine)`, `coreml` on macOS); when that answer is a gap (the library has no Neural Engine list) or cannot be read, it applies to every engine session. A unix other than macOS writes the canary through `syslog(3)` and fails the read on the absent
`/usr/bin/log`, the same refusal. A cache entry that cannot be read is skipped, never
fatal, and `model.txt` is compared as bytes after a length check. The check runs outside the set's state lock, once for each engine session the set creates (per shape, and per engine re-attempt); the install after it takes the lock. A Core ML engine session that met a
refusal is dropped and its compiled entry removed (`<cache>/<digits>/` whose `model.txt` names exactly
the graph; no link followed): at load the walk moves to the next rung (the GPU, then the CPU) and reports
the refusal as the fallback's reason in the walk's form; a later shape's refused session moves the set to the fallback the same way (the
engine sessions dropped) and the run goes on there. A set that asked for the engine and is on a fallback
re-attempts the engine rung before a run, at most once every 60 s (`REATTEMPT_SECONDS`); a clean engine
session replaces the fallback. Each engine-rung list is tried once, where the Swift encoders retry a
transient refusal on the engine rung (§ 12.2). Under the wait rule
(`model_runtime_kit::process_policy::set_engine_refusal_rule(EngineRefusalRule::Wait)`, 2.47.0, read when the set opens) a refused
engine plan ends the open, or the run of the shape it was refused on, with `EncoderError::EngineRefused`, and the set
loads nothing on the GPU; a rung the library has no provider for (a gap, ONNXRUNTIMELIB_SPEC § 8) is skipped at the open and is no refusal. The check after an engine session is not skipped by a gap: a gap, or lists that cannot be read, checks every engine session, so a refusal the log shows for it still counts (`onnx_graph_set/engine_checked.rs`, `engine_check_applies`).
Every session's intra-op thread count is `model_runtime_kit::process_policy::onnx_intra_op_threads()` when the set opened: 1 unless the
process set it (`mootai` sets 75% of the cores); the inter-op count is 1.
The macOS lists are the ladder (Bob, 2026-10-13: every model has a GPU fallback): an engine request
registers Core ML with the engine, then Core ML with the GPU, and the CPU provider alone is the last resort;
a GPU request starts at the GPU list and never attempts the engine, and a CPU request tries the CPU alone (`ladder_walk_tests::the_walk_places_the_first_rung_that_opens`, its Gpu and Cpu rows).
LLMLingua's fp16 ONNX package walks the same three rungs in ModelRuntimeKit, its engine session checked by
this `engine_refusal` through the product's `with_engine_check` (MODELRUNTIMEKIT_SPEC § The compute ladder).
Measured live with the engine held, the reason in the walk's form: `gpu (fallback: neural-engine: the Neural Engine refused
.../ArcticEmbedS-r1_l32.onnx (transient; retry later): ... Hardware fall back after plan build failure.;
the plan was discarded and 1 cache entries removed)`.
When the clear fails, the refusal stands and its reason gives no count: it ends `the plan was discarded; its cache
entries could not be removed: <error>`, `<error>` being OnnxRuntimeLib's error text (`CacheDirNotListed`,
`CacheDirNotRemoved`), never `0 cache entries removed`.
