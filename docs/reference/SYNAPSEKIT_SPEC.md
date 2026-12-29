---
title: SynapseKit Specification
version: 7.4.1
status: accepted-1.1-target
date: 2026-12-28
description: "Behavioral specification for SynapseKit: invariants, conformance requirements, and the contract it guarantees. 2.1.0: I-10 schema-ledger continuity across the VectorKit → SynapseKit rename (prepareSchemaLedger before migrate; a conflicted ledger warns and opens). 2.0.0: the int8 quantisation policy is ratified (I-4a): int8 rows are written and read, the fail-closed rejection and its error case are gone, and the encoder span-row surface (writeSpanVectors / spanVectors / deleteSpanVectors) lands over the existing vectors table. 2.2.0: reclaimWholeRecordFloatRows, the whole-record float vacuum the GeniusLocusKit 1.6→1.7 capsule runs. 2.3.0: the .vec sidecar (format 0x0003) carries the serving-generation stamp it was built under and a store accepts it only when the stamp equals the registry and the live count equals the serving-row count, both ports. 2.11.0: B-13d, the HNSW graph serves cosine requests only; an L2 or dot nearest-float request takes the exact index whatever the row count. 2.13.0: B-4a, the batched payload read vectors(forItemIDs:modelID:vectorIndex:) / vectors_for_item_ids. 2.14.0: B-3e, the batched fingerprint write (addVectors / add_vectors) and resident-array appends that never copy the array. 2.18.0: B-13e, the HNSW bulk build runs in parallel in fixed batches and is deterministic across runs and thread counts within a port (cross-port graph identity is a non-goal); node norms are stored once (distances bit-identical). 2.18.1: combines two development lines (both changelogs kept). 2.19.0: brought into line with the code: the UNIQUE key includes generation (I-3), the vector ladder ends at v7 and the ledger regression pins are stated as the tests pin them (I-10), and the shadow-generation swap is in both ports. 2.20.0: B-16d, a building shadow generation is active across a reopen: reclaim never deletes it, it ends only by publish or abandon, and the owning re-embed job is responsible for finding it with buildingShadowGenerations() / building_shadow_generations; until an owner does, the owner's next begin ends it (R-62). 2.21.0: B-13f, a float lane's DenseHit raw distance is its f32 distance in lossless order-preserving integer form in both ports, so negative and near-tied distances keep their order; B-13e states each port pins its own bulk-build golden digest. 2.22.0: B-13g, every float write refuses a NaN or infinite float with the new error case nonFiniteVector / NonFiniteVector before any row is written (a batch with one such vector writes nothing), so the B-13f raw-distance encoding never sees NaN; the never-raised notFound / NotFound case is removed (approved 2026-10-16 18:39). 2.23.0: § 11, one VectorStore per storage instance: the lookup VectorStore.shared(for:sidecarURL:) / VectorStore::shared_for returns the same store for every caller with the same storage object, holds it weakly, and refuses a second opener asking for a different sidecar with the new error case storeConfigurationMismatch / StoreConfigurationMismatch; direct construction becomes non-public in a later step. 2.24.0: § 12, the float-index admission gate charges PersistenceKit's process-wide ResidentMemoryLedger (one cap for every store across every mounted estate) instead of a per-store residentIndexBudget ceiling; reserve before build, release at every drop and at deinit/Drop; the ledger is injectable and the shared-store lookup uses the shared ledger. 2.24.1: § 12 states there is no per-estate cap; EstateConfiguration carries none. 2.25.0: B-7, findByKeyword / find_by_keyword matches the query literally: %, _ and \\ in the query are ordinary characters (behaviour change; approved). 3.0.0 (MAJOR: public initializers removed): § 11, direct VectorStore construction is test-only: the Swift initializer is internal (reached through @testable import), the Rust constructors and with_resident_memory_ledger compile only under cfg(test) or the test-support feature; the shared lookup is the only production path, and a Storage conformer used with it must be a reference type because the registry keys on instance identity. 3.0.1: the v5→v6 vector migration has a PostgreSQL step in both ports: vectors is altered in place (generation column added, the UNIQUE constraint widened under PostgreSQL's own constraint name), so a v5 PostgreSQL estate reaches v7 instead of failing MigrationFailed(6). 3.1.0: B-13h, a query-path load of a persisted HNSW graph inserts missing serving-generation float rows in B-13b order and marks an installed graph dirty when it grows, so flush persists the reconciled membership; no inline bulk build or first graph, within-port determinism only, and BETA compaction converges topology and order, not membership (R-161). 3.2.0: § 10 names GeniusLocusKit destroy() as the one composed caller allowed to call destroyAllVectors, because retiring the estate proves exclusive ownership of the vector store; the prohibition stands for every other composed path (R-239). 4.0.0 (MAJOR: public Rust method removed): the Rust-only VectorStore::delete_payload is removed; the SPEC pair moves to 4.0.0 with the INTERFACE (R-240, K-320). 4.1.0: B-13h, graph membership follows every write: while an HNSW graph is resident for a model, every single-row float write (addPayload / add_payload, a replaced vector included) reaches that graph whether or not the model's float index is built, so a single write made after a shadow-generation swap and before the next float query is served (behaviour change, both ports; no surface change). 4.1.1: B-13h unchanged; the batch path (addPayloads / add_payloads) drops the model's HNSW lane under every residency hint, and Swift .diskBacked now matches Rust (K-328; code moves to the SPEC). 4.2.0: B-13h install guard: a graph a rebuild or query-path load installs holds every serving float row written before its install and no row deleted or invalidated before it; a rebuild or load whose table read a serving write or lane drop overtook abandons its install (no install, no persist) and the next qualifying query loads; a load installs only into a vacant slot, so it never replaces a graph installed while it read (K-330, both ports; no surface change). 4.3.0: B-16a: a shadow-generation write touches no resident structure of the serving generation; a float batch into a model's building shadow leaves the serving float index, HNSW graph, dirty flag, live float count and membership epoch as they were (R-251, K-345, the Rust batch path now matches Swift; no surface change). 4.3.1: B-13h names the query-path build of the exact float index under the install guard: a build whose table read a serving float write or a float-lane drop overtook abandons its install, holds no ledger charge, and the query answers from the table scan, so a deleted row is never served (K-349, the Swift fix; Rust holds the store lock from read to install); the Rust install-guard gates carry their Swift twins' names (K-348); no surface change. 4.4.0: B-13h mirror order and change of kind: the resident mirror of a single-row write applies the row the table holds at the key after the commit, so two writes that commit A then B leave the key served B whatever order their mirrors run in (K-352); a write that leaves a row of another kind at a key leaves nothing of the old kind serving it: a non-float row drops the model's float index and HNSW graph and moves its membership epoch, and a non-binary row retires the key's resident binary slots, in both directions and both ports (K-350, R-253); no surface change. 4.4.1: the § 12 list of builds that release their charge names the B-13h install-guard abandon (K-383); the Rust exact-build install-guard gate runs a real add_payload whose commit lands inside the build and fails when the build lets the lock go or the mirror is dropped (K-384); no surface change. 4.5.0: B-13h swap retry: a swap retries a rebuild the install guard abandons, three attempts in all, each taking a fresh flip epoch and membership stamp before its table read; only when all three abandon does the swap install and persist no graph, the exact index answering until a later standalone rebuild or the model's next swap builds one; the retry runs at swap time only and a standalone rebuild makes one attempt (K-351, R-254, both ports; behaviour change, no surface change). 4.5.1: § 8 defines the batch_size tag as the number of inputs the batch call was given; for addPayloads / add_payloads that includes the rows routed into a building shadow generation, and Swift now matches Rust (K-358; code moves to the SPEC); the batch metric's emitter list names addVectors / add_vectors and the parity paragraph counts five metric names; no surface change. 4.6.0: B-13i, the float table scan pages the model's serving-generation rows by item_id, scores each row from its payload bytes with no per-row vector decode, keeps a bounded top-k in the B-13 order and retries when the serving generation moves mid-scan, so its peak memory is a page and its result equals the same port's resident float index's, the overflowing-norm cosine cases included (synapse-scan-perf item 7, both ports); B-6a, each model's resident binary slots form runs of a run table so a model-scoped scan visits only its own slots, the memory-only batch merge lays its slots out one run per model as the table rebuild does, and the .vec sidecar is format 0x0004: an earlier sidecar, or one whose run table is not its key list's, is rebuilt once from the table at open (item 8, both ports; behaviour change, public-surface change on ResidentVectorArray and ModelPartitionEntry); B-6a and B-13i name where the ports differ (ids that are not byte-identical to their canonically equivalent forms, norms that overflow to infinity) and B-13i says the paged scan is not one snapshot; B-13h, a query-path HNSW load that a publish flip overlaps installs no graph and the exact index answers. 4.6.1: B-13d, clearing every HNSW graph (clearAllHNSWIndices / clear_all_hnsw_indices) keeps the float indexes and their live float counts in both ports, so the threshold check still reads every live row (Rust cleared the counts; behaviour fix, Rust only, no surface change). 5.0.0 (MAJOR, Rust only, ruling 2026-10-25): B-9 is corrected to epoch milliseconds, and the Rust timestamp parameters of add_vector, add_vectors, add_payload, add_ri_representation, write_container_vectors and upsert_container_vector, and the VectorPayloadInput field, are renamed filed_at_ms (i64 epoch milliseconds); no old name kept; no data, schema or behaviour change. 5.0.1 (PATCH, Rust only, conformance fix): the Rust batch merge replaces a resident slot by logical position (itemID, vectorIndex, modelID) as Swift does (B-3e); no surface, data, schema or stored-state change. 5.0.2 (PATCH, conformance fix): both ports retain only the last binary revision per logical position in one batch; Rust immediate sidecar replacement and live counts also use logical position (B-3b/B-3e). No API, schema, storage-key or format change; existing open validation (generation stamp and live count) rebuilds from the table an old ghost sidecar whose live count disagrees with it, as the two-live-slot sidecar against a one-row table does. 5.0.3 (PATCH, wording only): team attribution is removed from this document; no contract change. 5.0.4 (PATCH, statement of fact): the owners of FloatSimHash, kernel dispatch and Fingerprint256 are corrected to SubstrateML, SubstrateKernel and SubstrateTypes (not SubstrateLib), and the Depends-on list is stated per port from the manifests; no contract change. 5.1.0 (MINOR, additive): B-3a gains live recovery of a shared handle after a failed publication (publication owed, a full rebuild from committed rows, success only once the snapshot is installed) and states that publishing inside the caller's own open transaction is a documented caller error (R-315), neither detected nor deferred, with the per-backend outcomes in the INTERFACE; B-3f states that rows written through a caller-supplied row store install their resident state from commit notifications; no signature change. 5.2.0 (MINOR): both ports retain abandoned shadow numbers for forward-only non-reissue across reopen, with the pre-fix limitation (S-288); no signature change. 5.2.1 (PATCH, conformance fix): Swift binary reads through an open publish flip without a nested transaction; both ports tag binary matches from the serving pair's build generation, including inside a flip; Swift resolves delete-notification addresses so a non-serving-generation delete drops no serving float or HNSW lane; no surface change. 5.3.0 (MINOR, additive): shadow mutation transactions compose shadow transitions, payloads and claims with caller writes, with commit-only resident effects. 5.3.1: B-13h binds float lanes to their generation and scopes recovery invalidation. 5.3.3: the single container upsert is the one-element case of the container batch, all or nothing (S-445); no surface change. 5.3.4 (PATCH): B-16a/B-13h: Rust commit observation moves the membership epoch of a model whose registry the store has not read, whatever the write's generation, so a cold store's session-staged shadow write can make an in-flight HNSW rebuild or load abandon its install under the B-13h install guard; no resident structure changes; Swift unchanged; no surface change."
spec_type: kit
authors: MOOTx01 maintainers
relates_to:
  - SYNAPSEKIT_INTERFACE.md  (the API surface this spec contracts)
  - ENGRAMLIB_SPEC.md  (the typed 256-bit Engram and its similarity operations)
  - SUBSTRATEML_SPEC.md  (the canonical FloatSimHash projection this kit calls)
  - SUBSTRATEKERNEL_SPEC.md  (kernel dispatch, the kernel scalar reference, and the int8 codec the optional RI representations use)
  - SUBSTRATETYPES_SPEC.md  (the Fingerprint256 type that Engram is)
  - PERSISTENCEKIT_SPEC.md  (the Storage/RowStore backend the vector store wraps)
  - GENIUSLOCUS_ARCHITECTURE_SPEC.md  (rung-3 vectors, invariants I-4 and I-12)
  - the kit-ownership contract  (storage moved onto PersistenceKit)
purpose: |
  SynapseKit is the on-device embedding and approximate-nearest-neighbour
  layer for one estate. It defines the `EmbeddingProvider` abstraction
  (text → model-tagged 256-bit `Engram`), the built-in deterministic
  `FloatSimHashEmbeddingProvider`, and a PersistenceKit-backed
  `VectorStore` that holds model-tagged vectors per (item, index, model)
  pair and answers Hamming-distance nearest-neighbour and coarse keyword
  queries. Every stored vector carries the identity and version of the
  model that produced it, so mixed-version corpora stay filterable and
  cross-model comparisons are structurally prevented. The companion
  INTERFACE document carries the signatures.
---

# SynapseKit Specification

## Direct serving spans and container rows

The direct Arctic reader ranks admitted, current-version span rows from the
serving encoder generation beyond the lexical candidate head, taking the best
eligible span for each source. Container centroids use the existing vectors
table with a distinct container kind and a model namespace containing the span
model, its numeric serving generation and the container cohort revision.
Container nearest reads receive admitted node revisions before scoring and
refuse a changed span serving generation. Container writes are all or nothing:
`writeContainerVectors` / `write_container_vectors` applies a batch in one
transaction, and `upsertContainerVector` / `upsert_container_vector` is the
one-element case of that batch. Each checks the span serving generation against
the registry inside its transaction, so a write refused for a generation change
writes no row. Post-commit resident bookkeeping can fail after rows commit.
These are local derived rows, not a new encoding set or a default recall change.

## Scoped replacement and stored epochs

A scoped LSA provider uses the existing model partition and FP32 vector kind,
with model ID `lsa-v1/<wing>`. No vector kind, schema, sync behavior or scoring
default changes for scoped LSA. Its numeric storage epoch remains distinct from the
provider basis digest reported by CorpusKit/GLK.

`replaceModelVectors` / `replace_model_vectors` writes the building shadow epoch
when one exists, deleting/replacing only that model's shadow rows and preserving
its serving rows. Without a shadow, the existing full-model replacement applies
and writes the serving epoch. The owning provider publishes or abandons the
shadow using the existing lifecycle; replacing its payloads does not itself
publish a generation. Incomplete/cancelled scoped builds therefore retain the
old serving rows.

The admitted FP32 scan returns each match's actual storage epoch and applies
source admission before top-k. CorpusKit pairs it with that epoch's saved basis
and rejects a changed epoch or mismatched hit. SynapseKit does not interpret
wing membership, source state or sensitivity. Direct serving spans and container
rows are governed above; artifact import is not part of this contract.

## Optional RI representations

RI exposes three disjoint storage profiles: FP32/2048 (`random-indexing-v1`),
int8/2048 (`random-indexing-int8-2048-v1`) and int8/512
(`random-indexing-int8-512-v1`), all model version `1.1.0`. FP32 remains the
default. The 512-dimensional profile is a separately trained space; payloads
cannot be reinterpreted between profiles. Existing vector tables and serving
and replacement generations are reused; no representation migration is added.

Numeric reads admit the selected model, serving generation and authorized source
before decoding/scoring or selecting top-k. Binary co-rows cannot participate.
Int8 payloads require the matching dimensions, byte length, finite positive scale
and the symmetric [-127,127] codebook. Invalid payloads fail explicitly. A serving
generation change during a read refuses a mixed-generation answer. Int8 currently
supports nearest cosine; unsupported direction/metric combinations are rejected.

The bounded Q02 comparison establishes working optional paths, not improved
retrieval quality or total-memory savings. Training state and metadata remain
additional costs.


## § 1: What this package is

SynapseKit is the substrate kit that turns text into vectors and finds
the nearest stored vectors to a probe. It does two jobs and only two:
it generates embeddings through the `EmbeddingProvider` abstraction, and
it stores and retrieves those embeddings through `VectorStore`. A vector
in this kit is a 256-bit `Engram` (EngramLib's typed fingerprint), and
"nearest" means smallest Hamming distance over that engram.

Every embedding is tagged at generation with the producing model's
stable identity (`modelID`) and weights version (`modelVersion`), and
that tag is persisted on the storage row and carried back on every
match. This is the kit's organizing constraint: a Hamming distance is
only meaningful between two engrams produced by the same model at the
same weights, so the model tag is a first-class field on the provider,
on the stored row, and on the match result, never an out-of-band
bookkeeping concern. This realizes architecture invariant I-4 (every
model-generated rung carries `model_id` and `model_version`) for rung-3
vectors.

This package is a **Kit**: it manages persisted state (the `vectors`
table) and has a lifecycle (an opened `Storage` handle). It does not own
tokenizers, model bundles, model identity, or BM25 keyword scoring:
those live in CorpusKit. SynapseKit supplies the low-level building block
("host supplies inference, kit supplies the canonical projection and the
model-tagged store"); CorpusKit composes it into standalone or attached RAG
indexes.

## § 2: Scope

This specification defines:

- The `EmbeddingProvider` abstraction and its empty-input contract.
- The built-in `FloatSimHashEmbeddingProvider`: host-supplied inference
  closure projected through SubstrateML's canonical FloatSimHash.
- The `StoredVector` storage record and its model-tag fields.
- The `VectorStore` CRUD surface, its schema, and its
  one-row-per-(item, index, model) upsert semantics.
- The single-row write path (`addPayload` / `add_payload`) and its
  write-behind sidecar policy.
- The batch write path (`addPayloads` / `add_payloads`): amortised
  import/migration API that bounds sidecar writes and index builds to
  O(batches): one sidecar write and one index build per batch regardless
  of batch size.
- `flush()` / `flush()`: the quiesce-point method that persists the
  write-behind sidecar to disk; crash-safe because the `vectors` table
  is always the durable authoritative store.
- `VectorPayloadInput` / `VectorPayloadInput`: the batch-row input type
  that bundles a `VectorPayload` with its index metadata.
- Hamming-distance nearest-neighbour retrieval (`findNearest`) and its
  ordering, including the model-scoped query filter.
- The coarse keyword pre-filter (`findByKeyword`) and its boundary
  against CorpusKit's BM25 ownership.
- The `VectorMatch` result type and its ordering.

This specification does NOT define:

- API signatures: those live in `SYNAPSEKIT_INTERFACE.md`.
- The fingerprint representation, kernel dispatch, or the FloatSimHash
  projection math: those belong to three substrate kits. Fingerprint256 is
  SubstrateTypes' (`SUBSTRATETYPES_SPEC.md`), kernel dispatch and the kernel
  scalar reference are SubstrateKernel's (`SUBSTRATEKERNEL_SPEC.md`), and the
  FloatSimHash projection math is SubstrateML's (`SUBSTRATEML_SPEC.md`).
- Hamming distance, batch distance, and the k-nearest primitive over
  engrams: those are EngramLib's (`ENGRAMLIB_SPEC.md`); SynapseKit
  delegates to them.
- The storage backend (SQLite + sqlite-vec, PostgreSQL + pgvector,
  InMemory), backend selection, and the row/vector index protocols:
  those are PersistenceKit's (`PERSISTENCEKIT_SPEC.md`).
- Tokenization, model bundles, model identity assignment, BM25 keyword
  scoring, and RAG indexing/content-source composition: those are CorpusKit's.

## § 3: Position in the kit family

```
SubstrateML       SubstrateKernel   EngramLib           PersistenceKit
(FloatSimHash)    (int8 codec)      (Engram, distance)  (Storage / RowStore)
     ▲                   ▲              ▲                     ▲
     └───────────────────┴──────┬───────┴─────────────────────┘
                           SynapseKit    ← this package
                                ▲
                            CorpusKit    (standalone content or attached derived RAG index)
                                ▲
                         GeniusLocusKit  (composition layer, N estates)
```

The four top arrows show SynapseKit's direct substrate and persistence
dependencies; the diagram omits dependencies among those packages (for
example, EngramLib builds on SubstrateKernel). IntellectusLib and
MootProductIdentity are left out because the per-port lists below are
complete. The arrows below SynapseKit point at what each layer builds on.

**Depends on, per port.** Each port's list is the set its manifest declares
and its sources import. Swift (`Package.swift`, target `SynapseKit`):
EngramLib (the `Engram` type and the Hamming nearest-neighbour primitive),
SubstrateML (the canonical FloatSimHash projection), SubstrateKernel (the
shared int8 codec for the optional RI representations), PersistenceKit (the
`Storage` / `RowStore` backend), IntellectusLib (the metric sink, a no-op while
monitoring is off), and MootProductIdentity (the OSLog subsystem name).
Fingerprint256 reaches the Swift port only through EngramLib's `Engram`;
SubstrateTypes is a Rust dev-dependency only, not a Swift one. The system
modules are Foundation, OSLog and Synchronization, plus Darwin or Glibc
(whichever `#if canImport` finds) in `ResidentArrayStore.swift`. Rust (`rust/Cargo.toml`
`[dependencies]`): engram-lib (the `Engram` type and its Hamming distances),
substrate-ml (the canonical FloatSimHash projection), substrate-kernel (the
int8 vector codec), persistence-kit (the storage backend), intellectus-lib
(the telemetry floor), and uuid (record identifiers). substrate-types is a
Rust `[dev-dependencies]` entry used only by test code: the `#[cfg(test)]`
golden pin in `src/engine/mod.rs` and the test programs under `rust/tests/`;
the other dev-dependencies are test-only. The Rust port
does not declare MootProductIdentity; that dependency is Swift only.

**Consumed by:** CorpusKit. CorpusKit's `HybridRecall` takes a
`VectorStore` directly, and its three concrete embedding providers
(`MiniLMTextProvider`, `MPNetTextProvider`, `EmbeddingGemmaProvider`)
conform to SynapseKit's `EmbeddingProvider` directly, building on the
canonical FloatSimHash projection that
`FloatSimHashEmbeddingProvider` also uses. GeniusLocusKit composes
CorpusKit transitively.

## § 4: Invariants

**I-1 (model tag is mandatory):** every embedding generated and every
vector stored carries a `modelID` and `modelVersion`. The provider
declares them, `addVector` persists them, and `VectorMatch` carries the
`modelID` back. There is no path that stores or returns an untagged
vector. This is SynapseKit's realization of architecture invariant I-4.

**I-2 (cross-model comparison is forbidden):** a Hamming distance is
only meaningful between engrams produced by the same `(modelID,
modelVersion)`. `findNearest` therefore filters candidates to a single
`modelID` before scoring; it never compares a probe against a vector
from another model. Distinct FloatSimHash projection seeds enforce the
same separation at the projection layer: the same float vector under
two seeds yields two unrelated engrams.

**I-3 (multi-vector, UNIQUE per item/index/model/generation):** the `vectors`
table carries a UNIQUE constraint on `(item_id, vector_index, model_id,
generation)` (since schema v6). `vector_index` is 0 for the common
single-vector case; token indexes 0..N-1 support multi-vector (ColBERT) items.
A second write for the same triple at the same generation updates the existing
row in place; the stable `id` survives the upsert. One item may hold many rows
when they differ in `vector_index` or `model_id`, and a serving row and a
shadow row of the same triple coexist because their `generation` differs
(B-16).

**I-4 (typed payloads, three lanes):** the `vectors` table stores
typed payloads via `kind` (0=binary, 1=float32, 2=int8), `dim`,
`payload`, and `scale`. Binary payloads (kind=0) are the canonical
256-bit Engram wire form (32 bytes, 4×UInt64 LE). Float32 payloads
(kind=1) are dim×4 bytes, IEEE-754 little-endian: the pooled dense
float vector retained from the provider's inference pass (Lane D).
Int8 payloads (kind=2) carry `dim` quantized bytes plus a non-null
`scale` for dequantization. Each row declares its type; callers must
not compare payloads across kinds.

**I-4a (int8 quantisation policy, ratified):** int8 payloads follow the
symmetric per-vector policy implemented by SubstrateKernel `Int8Vec` /
`int8_vec` (ENCODER_RERANK_CONTRACT §4): for an L2-normalised float32
vector `v`, `scale = max_i |v_i| / 127` (`scale = 1` when the maximum is 0),
`q_i = clamp(round_half_away_from_zero(v_i / scale), -127, 127)`; the row
stores `q` (`dim` bytes, two's complement) and `scale` (REAL, never NULL).
Dequantisation is `q_i × scale`; a float query `u` scores a stored int8
vector as `(Σ u_i × q_i) × scale` with no renormalisation. Both ports match
`q` and `scale` bit for bit on the shared fixture
`Tests/Fixtures/encoder/int8_vectors.json` (20 vectors at each of dims 8, 384
and 768 (60), plus four edge vectors (zero, one-hot, negative one-hot, exact .5
ties)) and `dotQuery` within 1e-5 (C-15). `addPayload` /
`addPayloads` / `replaceModelVectors` / `reconcileModelVectors` accept int8
payloads and store them table-only, like float32: int8 rows never enter the
resident Hamming array or a float index. The read side (`decodePayload` /
`decode_payload`) treats an int8 row without a `scale` or with a byte count
other than `dim` as malformed and skips it.

**I-4b (encoder span rows):** the encoder-rerank stage stores ONE `vectors`
row per span of a drawer: `item_id` = the drawer UUID, `vector_index` = the
span index (0-based, span order), `kind = 2`, `dim` = the model dimension,
`payload` = the int8 bytes, `scale` = the per-vector scale, `generation` =
the model's serving generation, `ext` = the JSON object
`{"cv":"<content_version>","e":<end_word>,"s":<start_word>}` (sorted keys,
minimal escaping, byte-identical across ports) where `content_version` is
the drawer's `content_hash` at encode time. Whole-record encoder vectors are
never stored. `writeSpanVectors(itemID:modelID:modelVersion:spans:filedAt:)`
/ `write_span_vectors` replaces the item's span set under that model in ONE
transaction (delete the serving-generation int8 rows, insert the new set), so
a reader never sees a mix of old and new spans; a second write replaces,
never appends. `spanVectors(itemIDs:modelID:)` / `span_vectors` returns the
serving-generation rows keyed by item id in span order, chunking the id list
at 900 per statement; items with no rows are absent. `deleteSpanVectors` /
`delete_span_vectors` removes an item's span rows across all generations.
`reclaimRetiredVectorRows(retiredModelIDs:)` / `reclaim_retired_vector_rows`
is the `mootx01 upgrade` maintenance pass: it deletes every row of the named
model ids and every row at a non-serving generation (models with a shadow
build in flight are skipped), with the matching `hnsw_graph` rows, and
rebuilds the resident binary index from the table when anything was deleted.
`reclaimWholeRecordFloatRows()` / `reclaim_whole_record_float_rows` is the
GeniusLocusKit 1.6→1.7 capsule's pass: it deletes every `vectors` row of kind
1 (float32) and every `hnsw_graph` row, drops the resident float and HNSW
state, and always rebuilds the resident binary index and the `.vec` sidecar
from the surviving rows so the sidecar's live count and generation match the
serving table; kind 0 and kind 2 rows are never touched, and a second call
deletes nothing and rewrites an identical sidecar.

**I-5 (empty input is the zero engram):** every `EmbeddingProvider`
returns the substrate's canonical zero engram (`Engram.zero` /
`Engram::ZERO`) for the empty string, short-circuiting before the
inference closure runs. This is the cross-provider contract: empty-text
rows from any provider collide on the same Hamming-distance-0 partition.

**I-6 (kit does not see the backend):** `VectorStore` wraps an
already-opened `Storage` handle and issues only `RowStore` operations.
It does not select, name, or branch on the backend (SQLite, PostgreSQL,
InMemory); backend selection is an application-layer concern via
`EstateConfiguration`. Per architecture invariant I-12, the substrate
provides storage and the application does not bring its own.

**I-7 (delegation of distance):** SynapseKit performs no Hamming math of
its own. `findNearest` delegates the batch bitcount to EngramLib, which
routes to the substrate kernel (BNNS / NEON accelerated where
available). SynapseKit therefore inherits EngramLib's and SubstrateKernel's
kernel scalar-reference and cross-port parity guarantees.

**I-8 (`ext` forward-compat slot, the forward-compatible ext-slot contract):** the `vectors` table carries one
nullable `.json` column named `ext` (schema v3), reserving migration-free space
for future per-vector typed metadata. In 1.0 `ext` is inert: written NULL /
omitted on insert and never read; it carries no behavior. Provisioned during the
1.0.0 free-migration window. See the forward-compatible ext-slot contract.

**I-9 (GLK canonical identity and scoped ownership):** SynapseKit treats
`itemID` as opaque. In GLK, CorpusKit-derived vector rows use canonical
`Drawer.id`; passage/index-unit IDs are permitted only in standalone
CorpusKit. Every composed vector row also belongs to a declared lane/model
scope so Corpus rebuild, expunge, and migration can delete their own rows
without touching unrelated Drawer-keyed vectors.

**I-10 (schema-ledger continuity across a kit-id rename):** the vector
tier's two PersistenceKit schema-version ledger rows are keyed by stored kit
ids, `VectorStore.kitID` (`SynapseKit`, ladder at v7) and
`VectorRepresentationClaims.kitID` (`SynapseKitClaims`, v1). Both stores name
the ids those rows carried under earlier names of the kit, oldest first:
`formerKitIDs` / `FORMER_KIT_IDS` = `["VectorKit"]` and `["VectorKitClaims"]`
(the tier was renamed because the old name collides with Apple's MapKit
VectorKit framework). A populated estate opened before the rename keys its
rows by the former ids; a `migrate(to:)` under the current id that finds no
row treats the estate as version 0 and replays the ladder against the current
layout: on SQLite the v5→v6 step rebuilds `vectors` through a copy table that folds
every row's `generation` to 0 (darkening a swapped estate's recall) and fails
outright when a serving and a shadow row share a key. Therefore the upgrade
calls `prepareSchemaLedger(storage:)` / `prepare_schema_ledger` on each store
BEFORE any hop of that store's declaration, inside SynapseKit's upgrade routine
(I-10a); no open path calls it, because the move is a ledger write. Status: on
develop every open path calls it before `migrate(to:)`; the SynapseKit firewall
order moves it into the routine. The preparation moves
each former-id row to the current id through `Storage.renameSchemaKit(from:to:)`
(PERSISTENCEKIT_SPEC I-7a), keeping version and applied-at: `.renamed` and
`.noRow` (fresh estate, or one already on the current id) pass with nothing
else changed; `.conflict` (rows under both ids) leaves both rows in place,
emits one warning through the kit logger naming both ids and versions, and
returns normally: the estate stays openable, and the `migrate(to:)` that
follows reads its ladder position from the current-id row, so no step
replays. This is the same warn-and-leave-rows policy the GeniusLocusKit
1.4 → 1.5 capsule applies to the same ledger; refusing to open would remove
access to an estate's existing data. Only a failed rename call (storage
error) throws `SynapseKitError.storeUnavailable` / `StoreUnavailable`; the
operator resolves the duplicate row. CorpusKit's standalone constructors (`Corpus`,
`CorpusContentEngine`) and GeniusLocusKit's 1.4 → 1.5 capsule both read the
pair from these constants, so there is one source of the rename. Pinned
regressions, both ports (`SchemaLedgerPreparationTests` /
`schema_ledger_preparation_tests`). Ledger move: a `VectorKit` v6 row and a
`VectorKitClaims` v1 row move to `SynapseKit` v6 and `SynapseKitClaims` v1, and
the former ids keep no row. SQLite estate: the current `vectors` layout under a
`VectorKit` ledger row at the current declaration version (v7) plus one
`vectors` row at generation 3 → after preparation and migrate the row is at
generation 3 and the ledger carries one row for the store, under `SynapseKit`
at v7; without preparation the same estate replays and the row reads
generation 0. Conflict pin: the same estate plus a `SynapseKit` row at the
current version → preparation returns, both ledger rows keep that version, and
after migrate the row is still at generation 3.

**I-10a (the upgrade firewall; ADR 0203, ADR 0204, ADR 0210):** the vector
tier's hops run only inside `mootx01 upgrade`, through SynapseKit's
schema-migrations target (Swift `SynapseKitSchemaMigrations`, Rust crate
`synapse-kit-schema-migrations` at `SynapseKit/rust/schema-migrations/`), which
only `mootx01 upgrade` and the kits' public upgrade routines link; the SynapseKit
library does not depend on it. Its one public routine,
`upgradeSynapseKitSchema(storage:admission:)` /
`upgrade_synapse_kit_schema(storage, admission)`, takes PersistenceKit's
`SchemaUpgradeAdmission` (PERSISTENCEKIT_SPEC I-7) and is the one way a vector-tier
hop runs:
- The admission comes first, before any storage call. Without it the routine
  throws `SchemaUpgradeNotAdmitted` and changes nothing.
- It runs the former-id ledger move (I-10), then the `VectorStore` ladder to its
  declared version (7) and the `VectorRepresentationClaims` declaration (1), on
  that storage, each from its own ledger row. A store with no row and no table of
  the declaration is left alone (its first open creates it, PERSISTENCEKIT_SPEC
  I-7); a row at the declared version runs no hop and reads only the ledger.
- It returns the stored and reached version of each of the two declarations.

GeniusLocusKit's public upgrade routine calls it for a composed estate's store,
with the admission it was given, before any capsule or step that opens the
store's `VectorStore`; the capsules that touch the vector tier (the 1.4 → 1.5
ledger rename) call it rather than `migrate(to:)` or the preparation themselves.
`Corpus.migrate` calls it for a standalone corpus store.

*Opening (ADR 0214).* The store lookups open nothing: `VectorStore.shared(for:sidecarURL:)`
(synchronous) and `VectorStore::shared_for` return the one store for the storage
and make no storage call, and `VectorRepresentationClaims` has no opener in either
port. The caller opens each declaration it uses (`VectorStore.schemaDeclaration`,
`VectorRepresentationClaims.schemaDeclaration`; Rust `schema_declaration()`) with
PersistenceKit's `open(schema:)` (frozen: `openExisting`) before it uses the store.
Rust `VectorStore::open_shared` is the one SynapseKit opener: it opens the
`VectorStore` declaration, then resolves the store as `shared_for(storage, None)`
does. `open(schema:)` runs no hop (PERSISTENCEKIT_SPEC I-7): at the declared
version it opens; a store new to the tier is created there; any other stored
version, a row still under a former id included, is refused with
PersistenceKit's frozen-schema refusal naming the kit id and `mootx01 upgrade`,
and the file is left unchanged. Where SynapseKit makes the open (Rust
`open_shared` and the test-only `open` and `open_with_hnsw_threshold`) or a
storage call fails inside the upgrade routine (both ports), every such failure,
the frozen-schema refusal included, is
`SynapseKitError.schemaStoreFailed(StorageError)` /
`SynapseKitError::SchemaStoreFailed(StorageError)`, which keeps PersistenceKit's
error as its typed cause. Where the caller makes the open (every Swift open), the
caller receives PersistenceKit's error itself. `storeUnavailable` /
`StoreUnavailable` stays for a failed ledger rename and the shadow-mutation busy
refusal. GeniusLocusKit maps the frozen-schema refusal, in either form, to its
`migrationRequired`, cause `kitSchema`. The schema hops run in the upgrade routine,
and both ports carry `schemaStoreFailed` / `SchemaStoreFailed`.

## § 5: Behavioral contracts

**B-1 (provider determinism):** for a fixed inference closure and
projection seed, `embed(text)` is deterministic, the same text yields
the same engram across calls and across the Swift and Rust ports
(FloatSimHash is bit-identical per the substrate conformance harness).

**B-2 (provider error surface):** `embed` surfaces inference failure as
`embeddingFailed` carrying the underlying reason, and an unloaded /
unavailable model as `modelUnavailable`. The empty-input short-circuit
(I-5) cannot fail.

**B-3 (upsert in place):** `addPayload(itemID:vectorIndex:payload:modelID:
modelVersion:filedAt:)` (and its `addVector` binary convenience wrapper)
for an existing `(itemID, vectorIndex, modelID)` triple updates that row,
`model_version`, `payload`, `kind`, `dim`, `scale`, and `filed_at`
take the new values; the stable `id` is preserved (I-3).

**B-3a (write-behind sidecar for single-row writes):** `addPayload` /
`add_payload` uses a write-behind sidecar policy for the binary lane.
The in-memory resident array is updated immediately; the `.vec` sidecar
is marked dirty and NOT rewritten on each call. The caller persists the
sidecar by calling `flush()` at a quiesce point (e.g. end of an import
loop, before process exit, on a periodic checkpoint). Crash safety is
preserved: the `vectors` table is the durable authoritative store; a stale
or absent sidecar is rebuilt from the table on the next store open
(detected by two checks, both required: the sidecar's serving-generation
stamp, the `vector_generations` registry (model_id, serving_generation) it
was built under and written into the format 0x0004 header, must equal the
registry read at open; and the sidecar `live_count` header field must equal
the table's serving-generation binary-row count: the same row set the
sidecar is built from, so superseded rows still awaiting reclaim after a
shadow swap do not count; both ports apply the serving-generation predicate
to the count exactly as they apply it to the rebuild fetch). The stamp is
what tells a sidecar built from the previous generation apart from the
current one when the two generations hold the same number of rows, which a
full reindex commonly does: a crash between the registry flip of
`publishShadowGeneration` and its sidecar rebuild leaves the old vectors in
the sidecar under the new generation's name, and the count alone accepted
them. Every rebuild passes the registry it fetched the rows with
(`rebuild(from:generations:)` / `rebuild_from(records, generations)`), so the
stamp and the rows are always written together. A sidecar at format 0x0001,
0x0002 or 0x0003 fails to parse, and so does a 0x0004 sidecar whose model run
table (B-6a) is not the run table of its own key list; the store starts empty
and the sidecar is rebuilt once from the table under the current format, at
open, with no upgrade step.

**Live recovery of a shared handle (5.1.0):** reopen is not the only recovery.
A `VectorStore` that is shared (§ 11) and stays open recovers live when a
publication fails. A `publishResidentIndex` / `publish_resident_index` that
fails after it has taken its deferred window leaves the handle in the
*publication owed* state. The mark is held in memory only: a reopen starts
without it and the reopen rule above applies as before. While the mark is set,
a publish never returns early on an empty window.

The next publish, or the first publish after an aborted caller transaction that
staged rows into the window, first rebuilds the resident state from the
committed `vectors` rows alone, and installs the serving generation's rows, as
the generation registry selects it at the read. A building shadow generation
has no resident state (B-16a, R-251), so recovery rebuilds none of it.
Outside any transaction the caller holds open, the rebuild reads inside its own
storage transaction and sees committed rows only, so staged rows that were never
committed, including residue of an aborted transaction, are not installed.

A binary index build or rebuild made while this store's own publish flip is open
uses plain reads that may see the flip's rows. Binary queries it serves tag each
match with the generation selected when that index was built. The index is not
kept as built: the first binary-index access after the flip ends, unless a
committed install has already replaced it, rebuilds it from committed rows. A
`.vec` sidecar rewritten by Rust carries the generation stamp read by the build;
on open, the stamp and live count must match the registry and serving-row count.
The
committed-snapshot, revision and notification guarantees below apply to every
install that is kept.

The rebuild rewrites only the regenerable caches (the `.vec` sidecar and the HNSW
graph cache). It never writes a `vectors` row or a shadow row. The shared handle
keeps its identity, and the generation registry is unchanged.

A rebuild installs only if the store revision it started under is still current.
The store revision is bumped by every durable vector write and by every change to
the serving or shadow selection that the rebuild reads. Swift checks the revision
again after each suspension point; Rust checks it and installs under the same
mutex. If the revision has moved, the rebuild runs again instead of installing
the stale snapshot.

The rebuild linearizes at the committed snapshot it reads. A publish reports
success only after that snapshot is installed, and it clears the owed mark at
that point. A failure leaves the mark set and throws the `SynapseKitError` the
rebuild or its install raised; the next publish repeats the rebuild. Success
acknowledges that one snapshot only. It does not acknowledge any commit made
after the snapshot was read. Such a commit reaches the resident state through its
own commit notification, as described next.

A row change that PersistenceKit reports after an outermost commit is applied to
the resident state. A notification that arrives while a rebuild is in flight is
queued and applied after the snapshot is installed (or after the retry that
installs it). It is never dropped, and the older snapshot never overwrites it.
Applying a notification for a row the installed snapshot already holds changes
nothing: there is no duplicate entry and no resurrected entry. Every publish,
the early return on a clean store with an empty window included, leaves the
commit observer started; starting it is idempotent.

No commit made after the store's first committed read of `vectors` goes
unapplied, in both ports. Every row committed after that read reaches the
resident state, either because the commit observer was already started when the
read ran, or because the next publish catches up from that read's store revision
before it returns. A full re-read of the table on every clean publish is not
required. Until one of the two holds, such a row would be missing from search
until some later recovery ran (ADR 0269).

Status: neither port meets the first-read rule yet. Both start the observer at
the store's first write or publish (Rust `ensure_commit_observer`, called from
`add_payloads`, `upsert`, the shadow write and `publish_resident_index`), not at
its first read, so a row another writer commits between the first read (for
example the index build in `begin_deferred_index`) and that call reaches the
resident state only through a later recovery. On develop, Swift also returns
early on a clean store without starting the observer; Rust starts it on every
publish.

Healthy ordinary
writes and deferred windows keep the amortised batch paths of B-3b and B-3e.
Post-commit installation for caller-supplied row stores (B-3f) and recovery can
rebuild the full resident binary index; they do not promise a delta-only update
for each row change.

**Publishing inside the caller's own open transaction (documented caller error, R-315):**
a `publishResidentIndex` / `publish_resident_index` call made while the caller
holds a storage transaction open is a caller error. The caller publishes after
its transaction has ended. SynapseKit does not detect such a call and does not
defer it. What the call does depends on the backend, and the INTERFACE states
each port's outcome. The committed-rows rebuild described above does not hold
for such a call: on the backends that nest the rebuild into the caller's
transaction, the installed rows can include the caller's uncommitted rows.

**B-3b (batch write amortisation):** `addPayloads(_ batch:)` /
`add_payloads(batch)` is the import and migration path. For a batch of
N items it performs exactly:
  - O(N) upserts to the `vectors` table (each row, unavoidable).
  - ONE tombstone pass for replaced keys in the resident array.
  - ONE append pass to the resident array (via `ResidentArrayStore.
    appendBatch` / `ResidentArrayStore::append_batch`).
  - ONE sidecar write.
  - ONE index build for both `BruteForceIndex` and `MIHIndex`.
  Float32 rows at the serving generation reach the model's resident Lane D
  structures as single writes do (B-13h): each row is inserted into a
  resident exact float index and HNSW graph, a replaced vector supersedes its
  old entry, and a model with neither resident builds or loads them lazily
  on its next float query.
  The memory-only (no-sidecar) path merges the batch in one pass and
  builds both indexes once: no per-row array clone.
  Search output is identical to N sequential `addPayload` calls (the
  total ordering (distance ASC, vecHash ASC, itemID ASC) is applied at
  query time).

**B-3e (batched fingerprint write; appends never copy the resident array):**
`addVectors(_:modelID:modelVersion:filedAt:)` / `add_vectors(items, model_id,
model_version, filed_at_ms)` writes the same `vectors` rows and leaves
the same resident array and search results as one `addVector` per element
(replacement is decided by logical position (itemID, vectorIndex, modelID); a
repeated item in the batch keeps the last engram), paying the per-write fixed
costs once per batch. Appending K records to a resident array of N costs O(K)
amortised, never O(N): the store owns the array in a lock-guarded cell
(`ResidentArrayCell` / `ResidentCell`), the brute-force index follows the cell
instead of holding a snapshot of it, and an append mutates the cell's buffers
in place under the lock. A search that overlaps an append reads the array
either before or after it, never an emptied or half-grown one, and its results
are bit-identical to a search over a separately built array (the scalar
reference is unchanged). Pinned by the append-copy assertions (Swift
`BatchedVectorWriteTests`, Rust `append_tests` and the `resident_store`
append tests).

**B-3d (replaceModelVectors: bulk re-embed path):**
`replaceModelVectors(modelID:_:)` / `replace_model_vectors(model_id, batch)` is
the bulk re-embed path for a single model. It performs:
1. A bulk-delete of all rows whose `model_id` equals `modelID`, followed by a
   plain-INSERT of the replacement batch, in ONE transaction (one fsync;
   INSERT is used (not upsert) because after the bulk delete nothing conflicts,
   eliminating the per-row existence SELECT).
2. ONE resident binary index rebuild from the table after the transaction commits
   (O(N): avoids the O(N²) cost of N individual `addPayload` removes and adds
   each of which rebuilds the full index partition).

Invariants: Int8 payloads are accepted and written table-only (I-4a), same as `addPayloads`.
Any in-flight deferred-index window is published before the table write, so the
resident index is consistent at the point the transaction begins. Float (Lane D)
index state for the model is invalidated and rebuilt lazily on the next
`findNearestFloat` call, as for any delete (B-13h): the bulk delete leaves
nothing resident to insert into.
The method is deliberate NOT a superset of `addPayloads`: live-capture writes
continue to use `addPayload` / `addPayloads` (which mutate the resident index
incrementally per key); `replaceModelVectors` is reserved for the full re-embed
case where the prior set is rendered obsolete by a model weights change.

**B-3c (flush: sidecar quiesce):** `flush()` (both ports) writes no sidecar
when there is no sidecar, when the in-memory array already matches the
file (`isDirty == false`), or after a `addPayloads` call (which writes
the sidecar eagerly). In Swift, `flush()` writes the sidecar under the
store's publication turn: it waits while a publish, delete, warm load or
recovery holds the turn, and then writes the sidecar of the resident
store the handle serves, so it never writes an older array over a
sidecar a recovery or warm load installed. In Rust the store's one
resident array and its sidecar sit behind the store lock, which flush
holds while it writes, so the same holds. Crash safety never depends on
`flush()`: the `vectors` table is authoritative; the sidecar is a
regenerable cache.

**B-3f (rows written through a caller-supplied row store, 5.1.0):**
`addPayloads(_:into:)` / `add_payloads_into` with a caller-supplied row store
writes its `vectors` rows through that store, so they commit or roll back with
the caller's transaction. Such a call does not mirror its rows into the resident
state when it stages them. The resident effect of each row is installed from
PersistenceKit's change notification, delivered once after the outermost commit.
A rolled-back transaction delivers no notification, so its rows never become
resident. Shadow routing is unchanged. The bare `addPayloads` / `add_payloads`
(no caller-supplied store) keeps the mirror path of B-3b. A serving row whose
payload or `model_version` does not decode is installed as absent: its binary
slot is retired and its float lane dropped (B-13h). A queued change that cannot
be resolved installs a full recovery snapshot, which drops every float lane.
Neither is an error, and nothing installs while a deferred-index window is open.

**B-4 (point read):** `getPayload(itemID:vectorIndex:modelID:)` returns
the stored `VectorPayload` for that exact triple at the model's serving
generation, or `nil` / `None` when no row exists there. A row at another
generation is never returned, in both ports. The `getVector` convenience
wrapper decodes a binary payload into an `Engram`. Neither method falls
back to another model.

**B-4a (batched point read):** `vectors(forItemIDs:modelID:vectorIndex:)` /
`vectors_for_item_ids` returns, for every id in the list, the payload
`getPayload` returns for `(id, vectorIndex, modelID)` at the serving
generation, keyed by id. Ids with no row and rows that fail to decode are
absent from the map. The read is one statement per 900 ids (the `IN`
bound the span reader uses; SQLite caps expression depth at 1000), so a
list of up to 900 ids is one statement. The result is independent of the
order and multiplicity of the ids. `UNIQUE(item_id, vector_index,
model_id, generation)` holds one row per key at the serving generation,
so no id maps to two rows. The recall director's back-fill reads every
candidate's engram and float payload through it, one call per signal,
instead of one point read per row. Swift `BatchedPayloadReadTests` and
Rust `vectors_for_item_ids_*` pin it.

**B-5 (item listing order):** `vectors(forItemID:)` / `vectors_for_item`
returns the item's rows at each model's serving generation (one per
distinct `(vectorIndex, modelID)` pair there), ordered by `filed_at`
ascending. A row of a superseded generation not yet reclaimed, or of a
building shadow, is never returned, in both ports. Rows that fail to
decode are skipped, not surfaced as errors. A row whose key does not decode
(an `item_id` or `model_id` that is missing or not text, or a `vector_index`
that is missing, not an integer, or outside 0 to 4294967295), or whose binary
payload is not 32 bytes, is skipped by every serving read, by recovery and by
every resident build, in both ports: it is never a trap, a wrapped key or an
error. B-5b is the first SynapseKit
read that spans generations; every earlier read (B-4a, B-5, `spanVectors`,
`recentItemIDs`) answers at the serving generation only.

**B-5b (any-generation exact-key reads):** `vectorPositions(itemIDs:in:)` /
`vector_positions` return the `VectorExactKey` of every `vectors` row whose
`item_id` is in the given ids, and
`vectorKeys(modelID:vectorIndex:modelVersion:in:)` / `vector_keys` return it
for every row matching all three values. Both read at every generation:
serving, a building shadow, and a superseded generation not yet reclaimed.
Neither reads the registry, applies a serving-generation filter, consults
resident state, or takes a shadow admission permit. Both read only through
the RowStore the caller passes, so they see rows staged in the caller's open
transaction. Several generations of one position collapse to one key.
`vectorPositions` reads each id once, in IN-list chunks of
`InList.chunkSize` / `IN_LIST_CHUNK_SIZE` (900); an empty id list returns an
empty set without reading. Only rows the read's predicate matches are
decoded: a row whose `item_id` is missing or not text never matches
`vectorPositions`, and a row whose `model_id` is missing or not text never
matches `vectorKeys`; such a row is not returned and is not an error.
`vectorKeys` also skips a matched row whose `item_id` is missing or not
text, in both ports: it returns no key for that row and does not fail. Such
a row has no exact key, so no delete by key can reach it, and every serving
read already skips it (B-4a, B-5). Any other matched row that cannot be
decoded fails the read with `decodingFailure` / `DecodingFailure`; unlike
B-4a and B-5, it is not skipped. For `vectorPositions` that is a row whose
`model_id` is missing or not text, or whose `vector_index` is missing, not
an integer, or outside 0 to 4294967295; `vectorPositions` keeps this
refusal because it guards the erasure check. For `vectorKeys` it is, in
Swift only, a row whose `vector_index` is outside 0 to 4294967295 (matched
only by a `vectorIndex` argument above 4294967295; Rust's `u32` argument
cannot match one). Status: the `vectorKeys` skip of a row with no text
`item_id` is in SynapseKit's fix-forward, not yet on develop; until it
lands, `vectorKeys` fails on such a row. A negative `vectorIndex` argument to Swift
`vectorKeys` throws `invalidPayload` before any read; Rust's `u32` cannot
express it. These reads are the exception to B-16a.

**B-5c (undecodable rows of given items):**
`deleteUndecodableVectors(itemIDs:in:)` / `delete_undecodable_vectors`
delete every `vectors` row whose `item_id` is in the given ids and that has
no decodable exact key: its `model_id` is missing or not text, or its
`vector_index` is missing, not an integer, or outside 0 to 4294967295. The
delete covers every generation and goes through the RowStore the caller
passes, in the caller's transaction; it returns the number of rows deleted.
An empty id list deletes nothing and does not read. A row with a decodable
key is never touched. No serving read returns such a row (B-4a, B-5 skip
it), so the delete changes no read result. It is the way a caller that
removes or erases an item clears that item's undecodable rows before it
calls `vectorPositions`, which keeps its refusal (B-5b). Both ports.

**B-5d (serving-generation presence):** `hasServingVectors(modelID:)` /
`has_serving_vectors` answers whether at least one `vectors` row of the
model exists at the model's serving generation. A row of a building shadow
or of a superseded generation does not count. It reads under the same rules
as B-4a and B-5, and B-16a applies to it. Both ports.

Status: B-5c and B-5d are owed by SynapseKit's next change and are not yet
built.

**B-6 (nearest ordering):** `findNearest(probe:modelID:limit:)` scans
only binary rows tagged with the given `modelID` via the resident
DenseIndex (BruteForceIndex below the MIH threshold, MIHIndex at/above
it, both exact), scores each by Hamming distance to the probe, and
returns up to `limit` matches sorted by the universal tie-break order:
distance ascending, then `vecHash` ascending (FNV-1a 64 over the stored
vector payload bytes, content-derived, so the order is identical
across independent provisionings of the same content even though item
UUIDs differ), then `itemID` ascending as the final backstop. Rows with
byte-identical vectors (identical content) still fall to the per-run
`itemID`; such rows are interchangeable for every ordering consumer.
`limit <= 0` / `k == 0` or an empty model partition → empty. The
ordering is stable across equivalent corpora AND across independent
imports of the same corpus.

**B-6a (model-major resident layout, 4.6.0):** the binary lane keeps ONE
resident array across models, and a model-scoped scan reads only that model's
slots. The array carries a run table: ordered runs `(modelID, [start, end))`
that tile the slots `[0, count)` in slot order, where two neighbouring runs
never share a model and a model's slots are the union of its runs.
Tombstoned slots stay inside their run and the scan skips them. A
model-scoped `findNearest` / `find_nearest` brute-force scan visits exactly
the runs of the requested model, so its cost follows the model's own slot
count and not the size of the array, however many other models' rows are
stored between its first and its last row. The writers group by model: a
rebuild from the table and a `ResidentArrayStore` batch append order the
records by model id (UTF-8 byte order, stable), and compaction keeps the live
slots ordered by (model id, key). A single-record append of a model other than
the last run's opens one new run; when the run table passes 64 runs and more
than one run per 32 slots the array is compacted back to one run per model
(`isFragmented` / `is_fragmented`, `ResidentVectorArray.compacted()`), in the
same places a high tombstone ratio compacts it. The memory-only batch merge
(`addPayloads` / `add_payloads` on a store with no sidecar, the deferred
publish and its back-pressure flush) keeps the live slots the batch does not
replace, in slot order, then the batch in batch order, and lays the result out
grouped by model, stable, in the same UTF-8 order: one run per model however
the batches interleave their models, with a clear tombstone bitmap. Swift's
merge does the grouping itself; Rust's merge appends and its index build
(`BruteForceIndex::build`) regroups the merged live records the same way, so
the two ports reach the same layout. The layout is not observable in results:
the order of B-6 and the matches do not depend on it, only the cost of the
scan does. Model ids order by their UTF-8 bytes in both ports
(`modelIDPrecedes` in Swift, `str` ordering in Rust); compaction then orders
a model's slots by key, which Swift compares as `String`s (canonical
equivalence) and Rust compares as bytes. The two ports therefore write the
same sidecar bytes for keys whose ids are byte-identical to their canonically
equivalent forms (ASCII, or NFC throughout); for other ids the key order, and
which keys count as equal, can differ. The `.vec` sidecar stores the key list and
the run table; a sidecar whose run table is not the run table of its own key
list is rejected at open (B-3a). The MIH index is unaffected: it is built from
the array's live records and does not read the run table.

**B-7 (keyword pre-filter):** `findByKeyword(query, limit)` returns up
to `limit` distinct `itemID`s whose `item_id` contains `query` as a
substring, ordered by `itemID` ascending. The query matches literally:
`%`, `_` and `\` in it are ordinary characters, not LIKE wildcards or
escapes (the store escapes the query with PersistenceKit's
`escapeLikeLiteral` / `escape_like_literal` and matches
`LIKE '%' || escaped || '%' ESCAPE '\'`), so `"a_c"` matches `a_c` and
not `abc`, and `"50%"` matches `50%off` and not `50xoff`. ASCII letters
compare case-insensitively, per PersistenceKit's LIKE rule (B-30). This is a
coarse identifier pre-filter for hybrid-retrieval callers, not tokenized
BM25 scoring: full BM25 is CorpusKit's.

**B-8 (delete is idempotent):** `deleteVector(itemID:modelID:)` removes
the single-index (vectorIndex=0) row for that `(itemID, modelID)` pair
and is a no-op when no such row exists. `deleteAllVectors(itemID:
modelID:)` removes every row regardless of `vector_index`.

**B-9 (filed-at fidelity):** `filedAt` is round-tripped through storage.
The Swift version persists it as a TEXT ISO8601 timestamp (sub-millisecond
precision is lost in the round trip); the Rust version carries it as `i64`
Unix epoch milliseconds matching PersistenceKit's `TypedValue::Timestamp`.
The caller supplies `filedAt` (determinism: time is passed in, never
read inside the kit).

**B-10 (match tag fidelity):** every `VectorMatch` carries the `modelID`
of the stored vector it matched, which equals the `modelID` the caller
passed to `findNearest` (a consequence of the I-2 filter).

**B-11 (batch embedding):** `embedBatch(texts:)` (Swift) /
`embed_batch(texts:)` (Rust) returns one engram per input text in the
same order: `output[i]` is the engram for `input[i]`. The default
implementation calls `embed` sequentially over the input array, so the
empty-input zero-engram short-circuit (I-5) applies per element and the
per-call determinism (B-1) and error surface (B-2) carry through
unchanged. Providers MAY override for throughput (batched CoreML graphs
on Swift, ONNX batch-dim inference on Rust); overriding implementations
MUST preserve order, per-element determinism, and the empty-input
contract. `embedBatch` is part of SynapseKit's `EmbeddingProvider` so the
three CorpusKit providers (MiniLM, mpnet, EmbeddingGemma) consume one
batched surface across both ports.

**B-12 (float lane source, Lane D):** `embedFloat(text)` returns the
provider's pooled dense float vector, the SAME vector `embed(text)` computes
on the way to the SimHash projection (retained, not recomputed: one inference
pass feeds both lanes). The default implementation OPTS OUT by throwing
`embeddingFailed` (Swift) / erroring (Rust) so a provider with no dense float
vector forces callers to handle the unsupported case explicitly rather than
receive a silently-wrong projection of the binary fingerprint. The three
CorpusKit providers and the internal `CorpusTextProvider` override it.
Empty input returns `[]`: there is no dense direction for the empty string,
and surfacing a zero-filled vector would make every empty row a
cosine-distance-1 spurious neighbour.

**B-13 (float nearest: Lane D):** `findNearestFloat(probe:modelID:
limit:metric:)` searches only the float32 rows tagged with `modelID`, scoring by
the selected metric (cosine by default in Swift), and returns up to `limit`
matches sorted by distance ascending, then `vecHash` ascending (the same
FNV-1a content-derived tie key as B-6), then item id ascending.
`VectorMatch.distance` is the selected distance ×10_000 (the
integer scale both ports share). Lane D maintains ONE `FloatBruteForceIndex` PER
modelID, each built lazily on the first `findNearestFloat` for that model from
that model's float rows only (uniform stride) and updated incrementally on float
writes for that model. This is required because different models emit different
float dimensions and `FloatBruteForceIndex` requires a single stride per index;
spec I-4 keeps models on disjoint partitions, so a per-model index is the only
correct structure when one `vectors` table holds several models' float rows
(e.g. an N-provider corpus). `limit <= 0` / `k == 0`, an empty probe, or no
float rows for the model → empty. The float lane is
reproducible-within-config, NOT four-way bit-identical (arch spec §6): rank
order is stable across languages on shared fixtures; raw cosine values are not
asserted bit-identical.

**B-13a (float farthest, anti-similarity):** `findFarthestFloat(probe:
modelID:limit:metric:)` is the FARTHEST sibling of B-13: same per-model
`FloatBruteForceIndex`, same `modelID` partition scope (I-4), and same
`VectorMatch` ×10_000 quantisation. It ranks by largest distance under the
selected metric first (cosine by default in Swift). It is not a negated
nearest-list: the farthest rows need not be in the nearest top-K.
The ranking direction is named by the `SearchDirection` enum
(`nearest`/`farthest`); the tie-break stays (vecHash, item-id) ascending
in BOTH directions, so the nearest path is byte-identical. Same emptiness conditions
and the same reproducible-within-config (not four-way bit-identical) boundary
as B-13.

**B-13b (HNSW bulk build order, content-stable):** every BULK HNSW graph
build, a build from a row set, i.e. `rebuildHNSWIndex(for:)` /
`rebuild_hnsw_index` (run for each retrained model by CorpusKit's post-publish
loop, and by `publishShadowGeneration` post-flip) and `HNSWIndex.compact()` / `HNSWIndex::compact` (BETA duty):
inserts rows in the content-stable order `(vecHash ASC, key ASC)`, where
`vecHash` is the same FNV-1a 64 content tie key as B-6/B-13.
Neighbour-truncation cuts inside the build (forward-edge selection and
back-edge shrink at the M/M0 caps) break distance ties by `(vecHash,
itemID)`, never by internal node index (arrival order). Consequence:
building from the same content twice (including on independently
provisioned estates where item UUIDs differ) yields the identical graph
topology, per port. Rows with byte-identical vectors still fall to the
per-run `itemID` and are interchangeable. CAVEAT: incremental single-row
inserts (the write-path mirror into an active graph) keep ARRIVAL order:
only bulk rebuilds guarantee cross-run graph identity; the next bulk rebuild
(a retrain's post-publish rebuild or a shadow swap) or BETA compaction
converges an incrementally-grown graph. Cross-PORT graph identity
remains a non-goal (the float lane is reproducible-within-config, not
four-way bit-identical).

**B-13e (HNSW bulk build: stored norms, parallel and deterministic, 2.18.0):**
every HNSW node stores its vector's Euclidean norm, computed once when the node
is created as the index-order f32 sum of squares; every cosine distance uses
the stored norm. Every distance is bit-identical to recomputing the norm per
call, so a graph built one row at a time (`insert`) and every search result are
unchanged by the stored norm. Every bulk build (B-13b: `rebuildHNSWIndex` /
`rebuild_hnsw_index`, `HNSWIndex.compact` / `HNSWIndex::compact`) runs through
`HNSWIndex.buildBulk(_:threads:)` / `HNSWIndex::build_bulk(items, threads)`,
which links rows in fixed batches of `hnswBuildBatch` / `HNSW_BUILD_BATCH` =
256. Per batch: (0) rows are admitted in order (level, vector, norm, hash), with
no edges; (1) on worker threads, each row searches the graph as it stood at the
batch start exactly as `insert` does, adds every earlier row of the batch as an
exact candidate at each layer both reach, and cuts each layer to its cap by the
(dist, vecHash, itemID) truncation order; (2) forward edges are written and the
entry point promoted sequentially in row order, recording back-edge proposals;
(3) on worker threads, each (target, layer) applies its proposals in row order
by the `insert` append-or-shrink rule, and the lists are written back
sequentially. No parallel task writes shared state and every graph write
happens in a fixed order, so within a port the same rows in the same order
yield the same graph on every run and at every thread count (each port pins its
own golden digest). Cross-port graph identity is a non-goal: callers see the
same results in both ports through the exact paths, not through the graph. A
repeated itemID in a bulk build
keeps its last occurrence; a vector of the wrong dimension is skipped. The
batch graph differs from the one-row-at-a-time graph; its recall@10 against
brute force is no lower (pinned by the bulk recall tests). The batch size is a
constant, never derived from the core count, because the batch boundaries
define the graph.

**B-13c (admitted exact float nearest, 2.8.0):** the additive
`findNearestFloat(probe:modelID:limit:metric:acceptingItemID:)` /
`find_nearest_float_accepting` scans the named model's serving-generation FP32
rows exactly. Apply the caller's item-key predicate before decoding/scoring and
before the candidate top-k. Rejected nearer rows cannot exhaust the admitted
candidate budget. Do not obtain an unfiltered resident/HNSW top-k and filter it
afterwards. The existing unfiltered query keeps its behavior.

The metric defaults to cosine in Swift and is explicit in Rust; use the existing
`FloatMetric` distance and ×10_000 `VectorMatch.distance` scale. Results are
nearest-first and carry their model and the serving vector generation. Empty
probe, nonpositive Swift limit / zero Rust k, or no admitted compatible rows yields
an empty list. The admitted overload orders equal distances by the existing content-derived
`vecHash`, then item ID, both ascending. Apply that full order while retaining
the bounded candidate set, not only after truncation. The existing unfiltered
scan is unchanged by this additive overload. The admitted overload always uses
the serving-generation paged table scan of B-13i.

SynapseKit owns vector/model/generation selection. The predicate sees item keys;
canonical source mapping, authorization, sensitivity and provider-basis coverage
belong to CorpusKit/GLK. No schema or sync change is required by this overload.

**B-13d (HNSW serves cosine only, 2.11.0):** the HNSW graph is built on cosine
distance and its search walks cosine neighbourhoods, so `findNearestFloat` /
`find_nearest_float` routes a request through the graph only when the requested
`FloatMetric` is cosine and the live float count is at or above
`hnswThreshold`. An L2 or dot request takes the exact `FloatBruteForceIndex`
whatever the row count; the exact index scores the requested metric and records
no served graph generation. The table-scan path (`.diskBacked`, admission
refused, no rows) scores the requested metric as before. A Shape's float metric
therefore means the same thing on either side of the threshold and in both ports.

**B-16 (shadow-generation swap):** `VectorStore` supports write-under-shadow semantics.
While a shadow generation is in flight for a model, `addPayload` and `addPayloads` writes
for that model are tagged with the shadow generation and do NOT update any resident
structure (binary array, float index, HNSW graph). The serving lane continues to answer
queries from the current serving generation. `publishShadowGeneration` atomically flips
`serving_generation` to `shadow_generation` in a single storage transaction and then
rebuilds resident structures from the new serving rows. After publish, queries answer from
the new generation. `reclaimSupersededGenerations(batchLimit:)` idempotently deletes
vectors rows and hnsw_graph rows whose generation is neither the current serving generation
nor an active shadow build. `batchLimit: nil` (unbounded, production path) deletes all
superseded rows in one pass and clears the registry state. `batchLimit: Int` (bounded,
incremental path) deletes at most `n` rows per model and leaves the registry
'pending-reclaim' so a subsequent unbounded pass can finish: enabling crash-safe
resumability across mid-reclaim kills.

**B-16a (no-serving-gap guarantee):** During a shadow build, all read paths (binary lane,
float/HNSW lane, findByKeyword, recentItemIDs, vectors(forItemID:)) (except the B-5b
any-generation reads, which see every generation by contract) filter to the current
serving generation. Shadow rows are invisible to callers until `publishShadowGeneration`
commits.

Shadow writes (4.3.0, R-251, K-345): A shadow-generation write touches no resident structure of the serving generation.
A row `addPayload` / `add_payload` or `addPayloads` / `add_payloads` routes into a model's
building shadow lands in the table only: the serving generation's binary array and
indexes, float index, HNSW graph and its dirty flag, live float count and HNSW membership
epoch (B-13h) stay as they were, so the next serving query answers from the same resident
structures at the same generation.

PATCH (5.3.4): In Rust, a commit observed for a model whose registry the store has not yet read moves that model's HNSW membership epoch whatever the write's generation (for example, a session-staged shadow write after reopen). The bump changes no resident structure; it only advances the B-13h install guard, so an HNSW rebuild or load of that model whose table read it overtook abandons its install exactly as B-13h states for a serving write, and what then serves is as B-13h states. Swift is unchanged.

**B-16b (crash safety):** A crash mid-build leaves the shadow in `building` state; calling
`beginShadowGeneration` again allocates a new shadow generation strictly above the
abandoned one, making the abandoned rows reclaimable. A crash mid-publish leaves the
registry in a consistent state: either the old or the new `serving_generation` is
authoritative, never a partial flip. A crash mid-reclaim is safe to re-run (`reclaimSupersededGenerations`
is idempotent and resumes without error).

**B-16c (HNSW generation coherence):** The HNSW graph carries a `generation` tag. A graph
whose generation mismatches the model's `serving_generation` at query time is treated as
absent (falls back to exact scan). `publishShadowGeneration` rebuilds the graph from the
new serving rows and stamps it with the new `serving_generation` before any query can use
it. `lastServedGraphGeneration(for:)` returns the generation of the graph instance that
last answered a float nearest-neighbour query.

**B-16d (a building shadow is active until published or abandoned, 2.20.0):**
"active" in B-16 is the `vector_generations` registry state, not the set of
shadows the current process began (R-62). A shadow the registry records as
`building` is active across a reopen, whichever process began it:

- Writes keep routing into it (B-16): a write on a reopened store reads the
  shadow from the registry and tags the row with the shadow generation, and the
  row stays invisible to reads until publish (B-16a).
- `reclaimSupersededGenerations` / `reclaim_superseded_generations` never
  deletes it. A pass deletes `vectors` rows (and, when unbounded, `hnsw_graph`
  rows) whose generation is neither the serving generation nor the building
  shadow generation, and leaves the registry's `building` row in place. Reclaim
  deletes superseded generations only; an abandoned shadow's rows are deleted
  by the abandon itself.
- It ends only by `publishShadowGeneration` / `publish_shadow_generation`
  (the shadow becomes the serving generation and its rows, including those
  written after the reopen, are served) or by an explicit
  `abandonShadowGeneration` / `abandon_shadow_generation` (its rows are
  deleted, the registry records its number as abandoned, the in-memory caches
  drop it, and later writes land at the serving generation). `beginShadowGeneration` /
  `begin_shadow_generation` on a model with a building shadow abandons it first
  (B-16b).

**Allocation and abandonment (5.2.0, S-288).** In both ports, a new shadow
is `max(serving_generation, shadow_generation) + 1`, using the serving
value alone when `shadow_generation` is NULL. The registry's shadow number is
that of the building shadow or the last abandoned shadow. Abandon deletes that
shadow's `vectors` and `hnsw_graph` rows and records `(serving, N, 'abandoned')`,
where serving is unchanged and N is the abandoned number. An `abandoned` row
is not a shadow: publish, write routing, `buildingShadowGenerations` /
`building_shadow_generations`, and reclaim ignore it as a shadow; reclaim leaves
its registry row in place. Thus numbers issued from this fix forward are not
reissued, including across a reopen. A number abandoned before 5.2.0 left no
stored trace and can be reissued once (S-288). This adds no column, table or
format change, and no conversion runs (R-287).

**Who finds and ends an unfinished build.** Because reclaim never ends a
building shadow, a build left by a process that stopped stays open until its
owner ends it. The owner is the re-embed job that began it (in this line,
CorpusKit's reindex in `CorpusContentEngine` and the scoped LSA and topic
providers in `CorpusKitProviders` / `rust/providers`). The owner is responsible
for calling `buildingShadowGenerations()` / `building_shadow_generations()` on
start, which reads the registry (not the in-memory caches) and returns every
model with a `building` shadow mapped to its shadow generation, and for
resuming the build of each model it owns (its writes keep routing into the
shadow; publish promotes it) or abandoning it. SynapseKit does not decide
between the two. No owner calls this method today. Until one does, a building
shadow left by a stopped process stays active and writes for that model route
into it. The owner's next `beginShadowGeneration` / `begin_shadow_generation`
ends it (B-16b): it deletes those rows, and the re-embed restores the
content. Tests (both
ports): a write after reopen survives reclaim and is served after publish; an
explicit abandon after reopen ends the shadow and later writes land at the
serving generation; reclaim keeps the building shadows of a prior and of the
current process; `buildingShadowGenerations` lists unfinished builds after a
reopen until publish and abandon end them.

**B-16e (shadow mutation transaction):** A caller composes shadow mutations,
claims and its own table writes in one serializable transaction through session
rows. The caller must not open the boundary inside its own transaction on the
same Storage. The INTERFACE states the backend-specific caller-error outcomes.
Admission is non-waiting and keyed by Storage reference identity: ordinary
operations share admission, while a shadow boundary requires exclusive admission.
A boundary is refused while an ordinary operation is in flight, and ordinary
operations are refused while the boundary is open.

The session participants read the supplied transaction rows, not resident caches.
Begin allocates a building generation and removes stale non-serving building rows;
publish flips building registry rows and deletes retired graph rows; owned clear
removes only the expected non-serving building generation's vectors and graph;
abandon deletes building rows and retains the abandoned number. Payloads route
according to the transaction's registry and claims register or release through the
same rows. Owned clear inherits the S-288 limit (S-293): an estate open under an
old and a new build at the same time can reissue an old abandoned number.

Resident effects apply only after a successful transaction, in log order. Begin
starts a fresh accounting epoch; building payloads credit their epoch; serving
payloads owe publication. Clear retains cumulative bytes; publish drops the
model's float and graph lanes and owes publication; abandon retires its epoch.
Rollback applies no resident effects. The commit worker is refused while the
boundary holds exclusive admission and resumes after release. After a registry
publish the caller publishes the resident index, then rebuilds each published
model's HNSW index, outside any transaction. The exact float index answers until
a rebuild applies (B-3a).

Session rows refuse direct writes to the four SynapseKit-owned tables; the
participants make those writes. A session-gate refusal poisons the boundary,
which rolls back even if the refusal is caught. Participant validation failures
do not poison it. A session operation still running when the body returns is
drained and the boundary rolls back. The INTERFACE states the errors and context
ownership rules.

**B-13f (float raw distance: lossless and order-preserving, 2.21.0):** a
`DenseHit` from a float lane (cosine, L2, dot) and from Jaccard carries its
f32 distance `d` in `rawDistance` / `raw_distance` (Int32 / i32) in
order-preserving integer form: read the IEEE-754 bit pattern of `d` as a
signed 32-bit integer `b`; if `d` is -0.0 the value is 0; otherwise if `b` is
negative (the sign bit is set) the value is `b XOR 0x7FFFFFFF` (the 31 non-sign
bits flipped); otherwise it is `b`. Integer order then equals float order for
every sign, including the negated dot product, and the encoding is lossless:
`floatDistance` / `float_distance()` and `jaccardDistance` /
`jaccard_distance()` decode with the same XOR and return the exact f32 the
engine ranked by. Both ports expose the pair as
`DenseHit.encodeFloatDistance(_:)` / `DenseHit.decodeFloatDistance(_:)` and
`DenseHit::encode_float_distance` / `DenseHit::decode_float_distance`. Every
reader of a float `rawDistance` decodes through them; `VectorMatch.distance`
for the float lane stays the decoded distance × 10 000, rounded, on the
resident-index, HNSW and table-scan paths. The raw distance is a query-time
value and is never stored. One shared fixture,
`Tests/Conformance/float_raw_distance_order.json`, pins the encoding value by
value and a dot-metric search over negative, zero and near-tied distances
(order, raw values, decoded distances and `VectorMatch.distance`); both ports
read it.

**B-13g (finite floats only, 2.22.0):** the store holds finite floats only, so
the B-13f raw-distance encoding never sees NaN and every stored float ranks.
Every write refuses a NaN or infinite float with `nonFiniteVector` /
`NonFiniteVector` before any row is written: a float32 or container payload
element and a payload `scale` (`addPayload`, `addPayloads`,
`replaceModelVectors`, `reconcileModelVectors`), a span scale
(`writeSpanVectors`), container coefficients (`upsertContainerVector`,
`writeContainerVectors`) and an RI representation vector
(`addRIRepresentation`). A batch is checked whole before its first row, so one
bad vector writes nothing; `replaceModelVectors` and `reconcileModelVectors`
leave the model's rows as they were. Int8 elements and binary payloads are
integers and bits and cannot hold NaN, so only the int8 and span `scale` (a
float that a non-finite value would carry into every dequantised element) is
checked for them; binary payloads are not checked.

**B-13h (HNSW load reconciles membership, 3.1.0):** the query-path load of a
persisted HNSW graph inserts every serving-generation float row of the model
that is not a node of the persisted topology. It inserts missing rows one at a
time in `(fnv1a64(bytes) ASC, key ASC)` order (B-13b). A load that inserts any
row marks the partition dirty when the reconciled graph is installed, so the
next `flush()` persists the grown topology. The load does not run an inline
bulk build or build a first graph when no persisted topology exists: the
exact index answers until a swap of the model builds one. Given the same
persisted topology and table rows, reconciliation is deterministic within a
port; cross-port graph identity is a non-goal. BETA compaction converges
topology and order, not membership: it rebuilds from the graph's own nodes.
Graph membership follows every write (4.1.0, K-325): while a graph is resident for a
model, every single-row float write (`addPayload` / `add_payload`) reaches it
whether or not the model's float index is built. A new row is inserted, a
replaced vector supersedes its old node, and the partition is marked dirty for
the next `flush()`. The batch path (`addPayloads` / `add_payloads`) follows the
same rule, on the B-3b mirror path and on the B-3f notification path alike:
each serving float row in the batch reaches a resident graph and exact index as
a single write does, and the row a batch leaves at a key is its last input's. A
batch drops a model's float lane only where a single write would, when it
leaves a row of another kind at a key (change of kind below); a delete and a
shadow publish drop the lane as before, and a shadow row drops nothing (B-16a).
Mirror order (4.4.0, K-352): the resident mirror of a single-row write follows
the table's commit order, not the order the writes return. Once a write to a
key has committed, its mirror reads the serving row the table holds at that key
and applies that row, not the payload the write carried. When two writes to one
key commit A then B and their mirrors run B then A, both mirrors apply B, and
the state read after the last mirror equals the table: the key is served B,
from one live slot of the float index and one live node of the HNSW graph when
B is a float, or from the binary lane when B is binary.
Change of kind (4.4.0, K-350, R-253): when a write leaves a row of another kind
at a key, nothing of the old kind keeps serving the key, in both directions and
in both ports. A write that leaves a non-float row (binary, int8 or container)
drops the model's float lane, which is its float index and HNSW graph with their
live float count and dirty flag, and moves the model's membership epoch, so the
next qualifying query rebuilds or reloads from the table. A write that leaves a
non-binary row (float32, int8 or container) retires the key's resident binary
slots from the resident array, both binary indexes and the live binary count.
This holds for the single-row write, the batch write (the kind a batch leaves
at a key is its last input's), the batched binary write (`addVectors` /
`add_vectors`) and the container-vector writes. A retire that meets a pending
deferred binary burst holding the key publishes the burst first, as a delete
does, and that publish ends the burst. With the binary index not built there is
nothing resident to retire: the build reads the table.
Install guard (4.2.0, K-330): a rebuild (`rebuildHNSWIndex` /
`rebuild_hnsw_index` standalone, or each attempt of a swap's rebuild under the
swap retry below) and a query-path load both
read the table before they install the graph they build. A graph either one
installs holds every serving float row written before its install and no row
deleted or invalidated before its install. A serving float write, single or
in a batch, and every drop of a model's HNSW lane after a durable mutation of
its rows (delete, replace, reconcile, a write that leaves a non-float row at a
key, span-vector retire, swap, the all-model clears), invalidates every rebuild or
load of that model whose table read it
overtook: that rebuild or load abandons its install, neither installing nor
persisting its graph, and the next qualifying query loads. A stale graph is
never served. A load installs only when no graph is resident for the model, so
it never replaces a graph a rebuild or another load installed while it read.
A query-path load that a publish flip overlaps (the flip is still open when
the load would install, or the registry flip epoch moved while the load read)
installs no graph, since its rows may belong to a generation that rolls back:
the exact index answers that query, and the next query loads the persisted
graph.
The query-path build of the exact float index is under the same guard (4.3.1,
K-349): when a serving float write or a drop of the model's float lane lands
between its table read and its install, it abandons, installing no index and
holding no resident-memory charge, and the query answers from the table scan,
so a row deleted before the install is never served and a row written before
it is never missed.
Swap retry (4.5.0, K-351, R-254): when the install guard abandons a swap's own
rebuild of a model, `publishShadowGeneration` / `publish_shadow_generation`
retries that rebuild, three attempts in all. Each attempt takes a fresh
registry flip epoch and a fresh membership stamp before its table read, so a
retry reads every row the write that overtook the previous attempt committed,
and a graph it installs holds that row. The first attempt that is not abandoned
ends the model's retry, so a swap no write overtakes makes one attempt. An
attempt that fails with an error ends the publish with that error; only an
abandon is retried. When all three attempts abandon, the swap itself installs
no graph for the model and persists none for its new generation, and the exact
index answers its queries (correct, O(N)), and a load finds no
persisted rows to load. A later standalone `rebuildHNSWIndex` /
`rebuild_hnsw_index` or the model's next swap may still build one. The retry
runs at swap time, inside the publish call after its flip commits; the query
path never rebuilds a graph. A standalone `rebuildHNSWIndex` /
`rebuild_hnsw_index` makes one attempt and does not retry.

Lane generation (5.3.1): each resident float lane, the exact float index or
HNSW graph of one model, holds rows of the generation its build or load fetched
with. It records that generation at install; an install is rejected if a cached
selection exists and differs from the fetched generation. At use the lane's
stamp is checked against the store's selection; a mismatch falls through to
another checked lane or a table scan. A stale exact lane detected before a build
is dropped and rebuilt. Every match carries the generation of the rows that
answered. A mirror adds a row only when the generation the row was read under
matches the lane stamp; a mismatch drops the lane rather than mixing generations.

Scoped invalidation (5.3.1): when resident recovery invalidates float lanes, it
drops the lanes of models whose serving rows the queued changes name, models
named by owed publication, and lanes whose recorded generation differs from the
committed snapshot. Unknown change or debt scope, including an unresolved change
address, drops every lane and moves the store-wide membership epoch. A failed
publication or mirror, or a dirty deferred window, can create unknown debt.
A publish of one model preserves another model's lane and membership epoch when
no queued change, owed scope or stale generation requires its invalidation.

**B-13i (float table scan: paged, scored from payload bytes, 4.6.0):** the
table scan that answers a float query when no resident float index does
(`.diskBacked` residency, an admission refusal, a model with no resident
rows, a query that overlaps a publish flip) reads the model's
serving-generation Float32 rows in keyset pages and scores each row straight
from its payload bytes, in both ports (`_floatScanFromTable` /
`float_scan_from_table`). It reads three columns, `item_id`, `vector_index`
and `payload`, with the predicate (kind = Float32, model_id, generation = the
serving generation), ordered by `item_id` and limited to one page. A page is
`clamp(256 KiB / (4 * dim + 512), 32, 4096)` rows for probe dimension `dim`
(the byte budget keeps a page near 256 KiB whatever the dimension), and the
next page resumes by `item_id`. A page is never split inside an item:
when a full page ends mid-item, that last item's rows are dropped from the
page and the next page starts at that item (`item_id >=`); an item whose rows
fill a whole page is read by one unpaged query on that item (`item_id =`) and
the scan continues after it (`item_id >`), so the peak grows by that item
only. Item ids are compared byte for byte, as the storage layer orders and
matches them.

A candidate is scored from its payload bytes in place: no vector is decoded
for it and no key is built for it. A bounded best-first top-k holds the `k`
best candidates, rejects a candidate that cannot enter by distance alone
before it hashes the payload, and copies a candidate's bytes and item id only
when it earns a place. The peak heap is one page plus the `k` retained
candidates, not the table. Equal distances order by (vecHash, itemID,
vectorIndex) ascending, the engine order of B-13, so the scan returns the same
list as the same port's resident float index on the same rows, for all three
metrics (cosine, l2, dot), ties included. Each metric accumulates in the order
`FloatBruteForceIndex` does, and the cosine zero guard and clamp are the
resident kernel's own, so the distances are bit-identical to the same port's
resident index's, NaN included. The two ports differ from each other on
inputs whose norm overflows to infinity, which the conformance vectors do not
carry: an infinite norm times a zero one makes `denom` NaN, which Swift's
`denom > 0` guard turns into 1.0 and Rust's `denom == 0.0` guard passes on to
a NaN distance; an infinite dot over an infinite `denom` makes the quotient
NaN, which Swift's clamp (`max(-1, min(1, q))`) turns into a distance of 0.0
and Rust's `f32::clamp` keeps as NaN. Swift compares the item ids of the tie
order as `String`s (canonical equivalence) and Rust compares them as bytes,
so the ports agree on the order for ids that are byte-identical to their
canonically equivalent forms (ASCII, or NFC throughout); for other ids two
canonically equivalent ids tie in Swift and not in Rust, and the order can
differ. Within one port the scan and the resident index compare the same
way. The scan skips, without error, a row whose payload is not
`dim` floats, a row whose `vector_index` is outside the unsigned 32-bit
range, and every row of an item the `acceptingItemID` predicate rejects (the
predicate runs before the row is scored). `limit <= 0` / `k == 0` returns
nothing without reading the table. What remains per row is the storage layer's
own row object: PersistenceKit returns each page as owned rows.

A scan is several queries, so a publish flip can land between two pages. The
serving generation is read before the scan and again after it; when it moved,
the scan runs again under the new generation, three attempts in all, and a
generation that never settles ends the call with `storeUnavailable` /
`StoreUnavailable` ("the serving generation of model M kept changing during a
float table scan") rather than a ranking over two generations. The result
carries the generation the settled scan read. The paged scan is not a single
snapshot: an upsert in the serving generation that commits between two pages
is seen by the scan when its item falls in a later page and not when it fell
in an earlier one, so one scan can see the rows at different states. Each
item is read in one query, so one item's rows come from one state; only a
generation flip is detected. The Swift port's gates are
`FloatTableScanTests` and `FloatScan` and the Rust port's are
`float_table_scan_*` and the `float_scan` tests, under the same names (R-14):
a parity gate against the resident index on random and on tied vectors, the
accepting filter, the probe-dimension filter, an item wider than a page, a
peak-memory gate (a page, not the table) and an allocation-count gate.

## § 6: Error model (conceptual)

SynapseKit surfaces all failures through `SynapseKitError` (per the
MOOTx01 standard: structured enum cases, never optionals plus logging).
The concrete cases and their per-language shapes are in
`SYNAPSEKIT_INTERFACE.md § 4`.

| Category | Trigger | Recovery posture |
|---|---|---|
| `embeddingFailed` | The provider's inference closure throws (CoreML / ONNX inference error). | Surface to caller; retry is the caller's decision. |
| `modelUnavailable` | The requested model is not loaded or not available on this platform. | Abort the embed; the model must be provisioned first. |
| `schemaStoreFailed(StorageError)` | An open SynapseKit makes (Rust `open_shared`, the test-only opens) failed, the file not opening and PersistenceKit's frozen-schema refusal included, or a storage call failed inside the upgrade routine (I-10a). It keeps PersistenceKit's error as its typed cause. Where the caller makes the open (every Swift open), the caller gets PersistenceKit's error itself. | Surface; a frozen-schema refusal is fixed by `mootx01 upgrade` (GeniusLocusKit maps it to `migrationRequired`); any other cause is a storage fault. |
| `storeUnavailable` | A row failed to decode (e.g. a typed payload whose byte count disagrees with its declared `kind`/`dim`: a binary payload that is not 32 bytes, or a float32 payload that is not `dim × 4`), a ledger rename failed (I-10), a shadow mutation was refused as busy, or a serving generation kept changing through three scan attempts. No open failure is `storeUnavailable` (I-10a). | Surface. A generation that kept changing may be retried by the caller; every other cause is a storage or schema fault, not transient. |
| `nonFiniteVector` | A write carried a NaN or infinite float: a float32 or container element, an int8 or span `scale`, container coefficients or an RI representation vector (B-13g). | Fix the producer; nothing was written (the check precedes the first row, for a whole batch). |
| `storeConfigurationMismatch` | `VectorStore.shared(for:sidecarURL:)` / `shared_for` was asked for the store of a storage that already has a live store, with a different sidecar (§ 11). | Fix the caller: every opener of one storage passes the same sidecar. Nothing was constructed. |
| `invalidPayload` (span rows) | A `writeSpanVectors` set disagrees on dimension, carries an empty vector, repeats a span index, or inverts a word range (I-4b). | Fix the caller; nothing was written (the check precedes the transaction). |

Point reads (`getVector`) and listings (`vectors`, `findByKeyword`,
`findNearest`) model "nothing matched" as `nil` / empty, not as an
error; there is no "not found" error case.

## § 7: Conformance requirements

**C-1 (model tag round-trips):** a vector written with `(modelID,
modelVersion)` reads back with the identical tag through `getVector`
(engram) / `getPayload` (typed payload) and `vectors(forItemID:)` (full
`StoredVector`); every `findNearest` / `findNearestFloat` match carries
the queried `modelID` (I-1, B-10).

**C-2 (model isolation):** with two models' vectors stored for the same
drawer, `findNearest` under one `modelID` never returns a distance
computed against the other model's engram, and `getVector` for one model
never returns the other's engram (I-2, B-4).

**C-3 (upsert preserves id):** two `addPayload` calls for the same
`(itemID, vectorIndex, modelID)` triple leave exactly one row whose `id`
is unchanged and whose other fields reflect the second write (I-3, B-3).

**C-4 (nearest ordering):** `findNearest` results are sorted by distance
ascending then `itemID` ascending, truncated to `limit`; `limit`/`k`
of zero and the empty corpus both yield empty (B-6).

**C-5 (empty-input zero engram):** `embed("")` returns the canonical
zero engram in both ports without invoking the inference closure (I-5,
B-1).

**C-6 (provider determinism):** for a fixed seed and closure, `embed`
yields the same engram on repeated calls, and distinct seeds yield
distinct engrams for the same float vector (I-2, B-1).

**C-7 (keyword pre-filter):** `findByKeyword` returns distinct
substring-matching `itemID`s up to `limit`, ordered ascending, and the
empty set when nothing matches; `%`, `_` and `\` in the query match
only themselves (B-7).

**C-8 (cross-port):** the Swift and Rust ports agree on `embed` engrams
(for shared seeds and float vectors), on `findNearest` ordering, and on
`findByKeyword` results for every shared test vector: inheriting
SubstrateML's bit-identical FloatSimHash and EngramLib's
nearest-neighbour parity.

**C-9 (batch parity):** `embedBatch([t_1, t_2, ..., t_n])` /
`embed_batch(&[t_1, t_2, ..., t_n])` returns the same engrams in the
same order as `[embed(t_1), embed(t_2), ..., embed(t_n)]` for a
provider using the default implementation, and the same outputs as the
per-element calls for any overriding implementation under conformance
test. An empty element at position `i` in the input array yields
`Engram.zero` / `Engram::ZERO` at position `i` in the output (I-5,
B-11).

**C-10 (batch equivalence):** `addPayloads(batch)` / `add_payloads(batch)`
produces the same `findNearest` results as N sequential `addPayload` /
`add_payload` calls for the same inputs (B-3b).

**C-11 (batch sidecar cost):** a bulk ingest of N binary vectors via
`addPayloads` costs O(batches) sidecar writes, not O(N): the conformance
suite asserts `sidecarWriteCount <= expectedBatches + 1`.

**C-12 (crash-safe write-behind):** a store opened after a process kill
mid-write-behind-batch recovers correctly: the sidecar `live_count`
mismatches the table's serving-generation binary-row count, the stale sidecar is discarded,
and the array is rebuilt once from the `vectors` table. Search results
after recovery are identical to results before the kill.

**C-12a (crash-safe publish, equal counts):** a store opened after a process
kill between the registry flip of `publishShadowGeneration` and its sidecar
rebuild, where the retired and the new generation hold the same number of
rows, rebuilds once from the table and serves the new generation: the
sidecar's generation stamp differs from the registry even though the live
count matches. The rebuilt sidecar is accepted by the next open. Pinned by
`SidecarFreshnessTests+StaleGeneration.swift` and `rust/tests/sidecar_freshness_tests/`.

**C-13 (GLK identity and selective deletion):** attached Corpus fixtures write
only Drawer-keyed vector items. Deleting/rebuilding the Corpus-owned scope
leaves an unrelated GLK lane for the same Drawer byte-identical and recallable.

**C-14 (top-K boundary ties, shared vector):** both ports assert the shared
fixture `packages/kits/SynapseKit/Tests/Conformance/hamming_topk_boundary_ties.json`
(300 fingerprints around one probe: a 45-way tie at the K=10 boundary and a
50-way tie at the K=80 boundary, with byte-identical payload pairs inside the
tie groups; insertion order is a deterministic shuffle) on every binary engine:
BruteForceIndex, MIHIndex at m=16 and m=4, and `findNearest` / `find_nearest`
on the brute-force tier and on the MIH tier (MIH forced active below the
default threshold through the init threshold). Each engine returns exactly K
hits in the B-6 order (distance ASC, vecHash ASC, itemID ASC). The expected
lists are one shared file with the vecHash of every entry recorded, so the
ports are pinned to one list and one hash definition, not to each other.

**C-15 (int8 quantisation, shared fixture):** both ports assert the shared
fixture `packages/kits/SynapseKit/Tests/Fixtures/encoder/int8_vectors.json`
(20 vectors at each of dims 8, 384 and 768 (60), plus four edge vectors (zero,
one-hot, negative one-hot, exact .5 ties)): the quantised `q` and
`scale` of every vector match the fixture bit for bit, and `dotQuery` matches
within 1e-5.

**C-SIG (admitted exact nearest):** reject several nearer rows while admitting a
farther row and request k=1; the admitted row must be returned. Equal-distance
fixtures in opposite insertion orders must retain the same content-hash/item-ID
winner even at k=1. Cover empty
admission, another model, shadow versus serving rows, reopen, distance ordering
and returned generation in both ports. Compare contract outcomes rather than
requiring raw floating-point distances to be bit-identical.

**C-16 (float table scan equals the resident index, and holds a page, 4.6.0):**
for cosine, l2 and dot, over random vectors and over vectors tied at the top-k
boundary, the table scan (B-13i) returns the list, order and `VectorMatch`
distances the resident float index returns on the same rows; the admitted
overload equals the resident result filtered by the same predicate; a probe of
another dimension ranks only the rows of that dimension; an item whose rows
fill more than a page is scored whole. A table scan holds at its peak a small
fraction of the table's payload bytes (one page and `k` candidates), and the
scoring step allocates nothing per row. Pinned in both ports under the same
names by `FloatTableScanTests.swift` (and its `FloatTableScanTests+*.swift` pieces) and `rust/tests/float_table_scan_tests/`
(`floatTableScanMatchesResidentIndexOnRandomVectors` /
`float_table_scan_matches_resident_index_on_random_vectors`, `...OnTiedVectors`,
`...PeakMemoryIsAPageNotTheTable`, `...AllocationsPerRowStayBounded`,
`...ScoringSeamAllocatesNothingPerRow`). The Swift allocation gate counts heap
blocks through libmalloc's `malloc_logger` hook, scoped to the measuring task,
where the Rust gate uses a counting global allocator; the peak-live-bytes
assertion is the gate that does not depend on the build's optimisation level.

**C-17 (model-scoped scan visits only its model, 4.6.0):** with two or more
models interleaved by item id in one store, with and without a sidecar and
after single-record alternating adds, a scan scoped to a model visits exactly
the model's own slots (`modelScanSlotCount` equals the model's slot count) and
returns the results it returned before the layout change; a store opened over
a sidecar of an earlier format rebuilds it from the table at open and then
serves the same results. Pinned in both ports by `ModelContiguityTests.swift` and
`ModelContiguityTests+SidecarAndSingleAdds.swift` and `rust/tests/model_contiguity_tests/` (`modelScopedScanTouchesOnlyItsOwnSlots` /
`model_scoped_scan_touches_only_its_own_slots`,
`oldFormatSidecarIsRebuiltFromTheTableOnOpen` /
`old_format_sidecar_is_rebuilt_from_the_table_on_open`) and by the
`ResidentModelLayout` suite and `engine::resident` tests for the run table.

## § 8: Self-report telemetry

VectorStore emits
`synapsekit.*` metrics via IntellectusLib when monitoring is enabled. Off
by default (the global enabled gate is `false`); the off-path cost is
one `AtomicBool` load + branch per emit site (~1 ns, negligible).

**Design invariant:** telemetry MUST NOT affect results. `addVector`,
`findNearest`, and `findByKeyword` return byte-identical values whether
monitoring is on or off. The emit call is placed after the operation
completes, at the operation boundary; it never participates in the
result computation path.

### Metrics emitted

| Metric name | Value | Tags | Emitted by |
|---|---|---|---|
| `synapsekit.index.insert_latency_ms` | Wall time for the upsert round-trip (ms) | `kit="SynapseKit"`, `model_id=<modelID>` | `addVector` / `addPayload` / `add_vector` / `add_payload` |
| `synapsekit.index.batch_insert_latency_ms` | Wall time for the full batch (table writes + one index build), in ms | `kit="SynapseKit"`, `batch_size=<N>` | `addPayloads(_:)` / `add_payloads`, `addVectors` / `add_vectors` |
| `synapsekit.search.latency_ms` | Wall time for the full findNearest scan + top-K + sort (ms) | `kit="SynapseKit"`, `model_id=<modelID>` | `findNearest` / `find_nearest` |
| `synapsekit.search.result_count` | Number of matches returned (≤ limit) | `kit="SynapseKit"`, `model_id=<modelID>` | `findNearest` / `find_nearest` |
| `synapsekit.search.keyword_result_count` | Number of distinct item IDs returned | `kit="SynapseKit"` | `findByKeyword` / `find_by_keyword` |

### Tags

- `kit`: always `"SynapseKit"`, identifies the emitting kit.
- `model_id`: the `modelID` argument to the operation. Present on insert
  and search metrics; absent from keyword metrics (keyword search is not
  model-scoped).
- `batch_size`: the number of inputs the batch call was given, in decimal.
  Present on `synapsekit.index.batch_insert_latency_ms` only. For
  `addPayloads` / `add_payloads` it counts every input, the rows routed into
  a model's building shadow generation (B-16a) as well as the serving rows,
  in both ports (K-358).
- `estate` tag is **not** emitted. VectorStore wraps a `Storage` handle
  and has no access to estate identity. If estate attribution is required,
  the consumer installs a wrapping sink that injects the tag.

### Off-path cost

When monitoring is disabled (the default):
- Swift: `Intellectus.report(_:)` evaluates its `@autoclosure` argument
  only when `_enabled.load(.relaxed) == true`. One atomic load + branch.
  The `Date().timeIntervalSince1970` start-time capture in `addVector`
  and `findNearest` is unconditional; this is the only added overhead on
  the disabled path.
- Rust: the `report!` macro expands to `if Intellectus::is_enabled() { … }`.
  One `AtomicBool::load(Acquire)` + branch. The `Instant::now()` start
  capture is unconditional.

### Parity

The Swift and Rust ports emit the same five metric names with the same
tag keys and values. The `ts` field is epoch seconds (f64) in both ports.
Value semantics: latency_ms is wall-clock milliseconds (f64);
count metrics are f64 with integer values.

## § 9: Bulk ingest API and write-behind sidecar policy

The bulk-ingest path bounds the cost of large binary-vector ingests with
an amortised batch path and a write-behind sidecar policy for single-row
writes.

### Problem addressed

Without amortisation, each `addPayload` call rewrites the entire `.vec`
sidecar (O(N) bytes per write), so a bulk import of N vectors costs O(N²) bytes
written. At import scale (tens of thousands of vectors) this was the
dominant cost.

### Solution: two amortised paths on ResidentArrayStore

**`appendBatch(records:)` / `append_batch`**: the import/migration path.
Extends the in-memory array with all N records in one pass and calls
`writeSidecar` / `write_sidecar` EXACTLY ONCE. A batch of N binary
vectors costs one sidecar write regardless of N.

**`appendDeferred(key:bytes:)` / `append_deferred`**: the write-behind
single-add path. Mutates the in-memory array and sets `isDirty` /
`is_dirty` WITHOUT writing the sidecar. The caller (`VectorStore`) flushes
via `flush()` at a quiesce point.

**`appendBatchDeferred(records:)` / `append_batch_deferred`**: the
deferred-window path. The window's records are appended IN PLACE: the
array's buffers are moved out of the store before the append so they are
uniquely owned and grow amortised, instead of being copied whole for every
batch, and the run table (B-6a) is extended for the appended keys only
(`extendPartitions` / `extend_partitions`); `tombstoneDeferred` /
`tombstone_deferred` only sets tombstone bits, and a tombstoned slot stays
inside its model's run. The window appends its records grouped by model (B-6a)
and the extended run table equals `buildPartitions` / `build_partitions` over
the whole array, which stays the reference. No sidecar write; `publishResidentIndex` /
`publish_resident_index` flushes once per window, takes the array-store
snapshot into the brute-force index (a reference swap, never a per-record
re-add) and adds the window's records to the MIH index incrementally, and
the window's live-key map outlives the publish so a run of windows seeds
it once. Measured before this path (2026-09-20, a 152k-record estate,
both ports): the span-encode duty published per drawer through the eager
path, and every drawer cost a copy of the array, a partition rebuild, a
whole-sidecar rewrite and a full MIH rebuild, ten hours over the import.

The single-add path (`addPayload` / `add_vector`, the encode lane's
fingerprint write per drawer) is the same shape: `appendDeferred` /
`append_deferred` appends in place through the batch path, a tombstone by
key resolves through the store's live-slot index (`keyIndex` / `key_index`,
built on first use after a wholesale replacement of the array and
maintained by the in-place paths) instead of a scan of every slot,
replacement detection reads the store's live-key map instead of scanning
the array, the brute-force index takes the store's snapshot instead of
re-adding, and `BruteForceIndex.add` / `remove` themselves append and
tombstone in place (`add` extends the run table, and compacts the array when
it is fragmented, B-6a; `remove` only sets the tombstone bit). Measured
(2026-09-20, the same estate): the encode lane paid a copy of the array
per drawer through this path, the ten hours the window fix alone did not
reach.

The `append(key:bytes:)` / `append` immediate-write method is retained for
callers that need eager per-write persistence.

### Crash-safety invariant

Crash safety is independent of the sidecar amortisation policy.
The `vectors` SQLite table is the single durable authoritative store at all
times. The `.vec` sidecar is a regenerable cache. On next open,
`VectorStore._ensureIndexBuilt` / `ensure_index_built_locked` compares the
sidecar `live_count` header field against the table's serving-generation
binary-row count: if they disagree the sidecar is discarded and the array is
rebuilt from the table. A sidecar that is current is NOT rebuilt on an estate
whose table still holds superseded generations pending reclaim. The rebuild is paid once per process start in the stale path; on the
happy path (sidecar current) the array is loaded with one OS read (mmap).

### Cross-restart persistence (both ports): conformance requirement

Both ports persist vector state across a process restart over the on-disk
SQLite backend, with no full rebuild required on the happy path. A
`VectorStore` constructed over the PersistenceKit SQLite backend
(`SQLiteStorage` / `SqliteStorage`) (a backend the kit holds behind
`any Storage` / `Arc<dyn Storage>` and never names) writes every vector to
the durable `vectors` table. After the writing store is dropped, a NEW
`VectorStore` opened on the SAME file MUST reconstruct the resident state so
that:

- `findNearest` / `find_nearest` (binary Hamming lane) returns the persisted
  vectors with bit-identical Hamming distances: the identical probe ranks at
  distance 0. This is the four-way bit-identical lane (I-7).
- `findNearestFloat` / `find_nearest_float` and `findFarthestFloat` /
  `find_farthest_float` (Lane D float lane) return the identical RANK order
  produced before the close (reproducible-within-config, arch spec §6).
- When a `.vec` sidecar is supplied and is current (`live_count` matches the
  table), the binary array loads from the sidecar with no table rebuild
  (`sidecarRebuildCount` / `sidecar_rebuild_count` stays 0); the reopened
  top-k equals the pre-close top-k.

This requirement is gated in both ports: Swift
`findNearestSurvivesReopenSQLite` / `floatIndexSurvivesReopenSQLite`
(SynapseKitTests) and Rust `find_nearest_survives_reopen_sqlite`,
`find_nearest_survives_reopen_sqlite_with_sidecar`,
`float_index_survives_reopen_sqlite`. The row decoders MUST tolerate the
primitives the SQLite backend returns on read-back (`id` as TEXT, `filed_at`
as INTEGER); decoding only the in-memory backend's native `Uuid` / `Timestamp`
would silently drop every persisted row on reopen and blank the recall lane.

PostgreSQL persistence is the remote-backed v1.1 path (ships with federation)
and is out of scope here.

### `sidecarWriteCount` / `sidecar_write_count` (test instrumentation)

`ResidentArrayStore.sidecarWriteCount` / `sidecar_write_count()` is
incremented once per `writeSidecar` call (rebuild, appendBatch, tombstone,
compact, flush). It is exposed for test assertions only: the import-scale
regression test asserts a bulk ingest costs O(batches) sidecar writes,
not O(N). Callers must not drive application logic from this value.

Similarly, `VectorStore.sidecarWriteCount` / `sidecar_write_count` proxies
the value from the underlying `ResidentArrayStore` (returns 0 for
memory-only stores). The `sidecarRebuildCount` / `sidecar_rebuild_count`
field counts stale-sidecar rebuilds from the table (0 in the normal path).

## § 10: VectorStore lifecycle (destroyAllVectors)

`destroyAllVectors` (Swift) / `destroy_all_vectors` (Rust) deletes all rows
from the `vectors` table. It is a standalone SynapseKit administrative primitive
for a store whose caller owns every row. It is forbidden for a composed GLK
store because multiple lanes/models can share the table; GLK uses exact
item/lane/model deletion or a CorpusKit-owned scope delete instead.

The one exception is GeniusLocusKit's `destroy()`: it is the one composed caller
allowed to call `destroyAllVectors`, because retiring the whole estate proves
exclusive ownership of its vector store (R-239). The prohibition stands as
written for every other composed path.

**Invariants:**
- The backing storage schema is preserved; only data rows are deleted.
- The caller must prove exclusive ownership of the entire vector store.
- The method does not close or remove the backing storage file.
- Parity: Swift uses `StoragePredicate.like(column("id"), "%")` (any non-null id);
  Rust uses `StoragePredicate::IsTrue` (always-true predicate). Both delete all rows.

## § 11: One store per storage

A `VectorStore` keeps per-instance in-memory state over its storage: the
per-model generation caches, the open-publish flip guard, the resident binary
index, and the float and HNSW indexes. That state is only coherent if every
write and read on the storage goes through the one store that holds it. A
second store over the same storage does not see the first one's open
`publishShadowGeneration` flip, so it can cache a serving generation that has
not committed and keep serving it after the flip rolls back.

**Rule:** one storage instance has at most one live `VectorStore`.

**Lookup:** `VectorStore.shared(for:sidecarURL:)` (Swift) /
`VectorStore::shared_for(storage, sidecar_path)` (Rust) returns THE store for
a storage instance:

- Every caller holding the same storage object gets the same store. The key is
  the storage's identity, never its configuration: Swift `ObjectIdentifier` of
  the storage object (the parameter is `any Storage & AnyObject`, since only a
  class instance has a stable identity); Rust the address of the object behind
  the `Arc<dyn Storage>`. Two storages over the same file are two keys.
- A `Storage` conformer used with the lookup must be a reference type, and a
  host must hand every opener of an estate the same instance. The registry
  keys on instance identity: a value-type conformer would be boxed afresh on
  every call and get a new store each time, and two instances over one estate
  get two stores, which is the state this section forbids. Swift enforces the
  first half in the signature (`AnyObject`); Rust's `Arc<dyn Storage>` is
  always a heap object, so the obligation there is the second half.
- The first caller, and the first caller after the previous store was
  released, gets a new store with the default thresholds and no other
  configuration than its sidecar, charging `ResidentMemoryLedger.shared`
  (§ 12). A store with a private ledger is obtained only by direct
  construction, which is test-only.
- The registry holds the store weakly and the storage not at all, so it keeps
  neither alive; a closed estate frees its store. Released entries are swept on
  every call, so the registry is bounded by the number of live stores.
- Concurrent callers on one storage get one store: the look-up-or-create runs
  under one process-wide lock.
- A storage has one store and a store has one sidecar. A caller asking for a
  sidecar different from the one the live store was opened with is refused with
  `storeConfigurationMismatch` / `StoreConfigurationMismatch`, rather than
  handed a store configured differently from what it asked for.
- Two sidecars are the same sidecar when their lexically normalised absolute
  paths are equal, in both ports. Normalising makes a relative path absolute
  against the current directory, drops `.` components, lets each `..` remove
  the component before it (a `..` at the root stays at the root), and ignores
  repeated and trailing `/`. It is purely lexical: symlinks are not resolved
  and the filesystem is not read. So `/x/./y`, `/x/sub/../y` and `/x/y/` are
  the sidecar `/x/y`, and `/x/z` or `/x/sub/y` is a different one. No sidecar
  equals only no sidecar.
- The lookup does not open the schema: the caller opens
  `schemaDeclaration` / `schema_declaration()` on the storage first. The Rust
  port also has `VectorStore::open_shared(storage)`, which opens the schema,
  then returns `shared_for(storage, None)`. The Swift port has no
  schema-opening entry point, so it has no twin.

**Direct construction is test-only.** The lookup (`shared(for:sidecarURL:)` /
`shared_for` / `open_shared`) is the only production path to a store. Swift
`init(storage:sidecarURL:mihThreshold:mihBandCount:deferredPendingLimit:hnswThreshold:residentMemoryLedger:)`
is `internal`: tests reach it through `@testable import SynapseKit`. The Rust
constructors `new`, `new_with_threshold`, `new_with_deferred_limit`,
`new_no_sidecar`, `open` and `open_with_hnsw_threshold`, and the consuming
setter `with_resident_memory_ledger`, are compiled only under `cfg(test)` or
the crate's `test-support` feature, which a consuming crate enables in its
`[dev-dependencies]` only. A test that constructs a store directly owns the
obligation not to construct a second one over a storage that already has a
store.

## § 12: Resident memory admission is process-wide

A float index is held in heap only under a charge on PersistenceKit's
`ResidentMemoryLedger` (PERSISTENCEKIT_SPEC I-22a), so every store in the
process, across every mounted estate, shares one cap. No store measures itself
against its own fraction of RAM, and there is no per-estate cap:
`EstateConfiguration` carries none (PERSISTENCEKIT_SPEC I-22). Both ports:

- A store charges `ResidentMemoryLedger.shared` / `ResidentMemoryLedger::shared()`
  unless directly constructed with another ledger (test-only, § 11): Swift
  `init(..., residentMemoryLedger:)`, Rust
  `VectorStore::with_resident_memory_ledger(ledger)` (which drops and releases
  any float index already built on the previous ledger). The shared-store
  lookup (§ 11) always uses the shared ledger. A host sets the shared ledger's
  cap once at startup.
- Charges are keyed by owner = the estate ID plus a per-instance UUID, and key
  = the modelID. The charge is the projected footprint of the model's float
  index (the formula pinned by the admission tests, B-13c context), counted
  from the serving rows before any payload is fetched.
- The charge is reserved before the build. A refused charge leaves nothing
  charged, increments the store's admission refusal count, and the query is
  answered from the table scan; a refusal is a cache miss, not an error.
- A build that ends without caching an index (no rows, an error, a publish
  flip open or closed during the build, or the B-13h install-guard abandon of
  a build whose table read a serving float write or a drop of the model's
  float lane overtook) releases its charge.
- Every drop of a cached float index releases its charge: invalidation by a
  write, delete, replace, reconcile, reclaim or publish; `evictFloatIndices` /
  `evict_float_indices`; `destroyAllVectors`; and the store's `deinit` / `Drop`,
  which releases every charge the store holds. A charge is never released
  twice and a resident index is never uncharged.
- An incremental insert into a resident index keeps the charge made when it was
  built; the next rebuild charges the new projection.
