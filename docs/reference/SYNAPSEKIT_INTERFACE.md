---
title: SynapseKit Interface
status: accepted-1.1-target
version: 7.4.1
date: 2026-12-28
description: "Public API surface for SynapseKit in both the Swift and Rust ports. 2.1.0: kitID / formerKitIDs / prepareSchemaLedger on VectorStore and VectorRepresentationClaims (both ports). 2.0.0: int8 payloads are persistable under the ratified quantisation policy, the int8QuantizationPolicyUndefined error case is removed, and the encoder span-row API (SpanVectorInput, SpanVectorRow, writeSpanVectors, spanVectors, deleteSpanVectors, reclaimRetiredVectorRows) is added. 2.2.0: reclaimWholeRecordFloatRows / reclaim_whole_record_float_rows on VectorStore, and the Swift sidecarRebuildCount is public. 2.3.0: ResidentArrayStore.rebuild(from:generations:) / rebuild_from(records, generations), the GenerationStamp type, currentGenerationStamp() / generation_stamp(), and the sidecar codec signatures carrying the stamp (format 0x0003). 2.11.0: findNearestFloat / find_nearest_float document the metric parameter: the HNSW graph answers cosine requests only, other metrics take the exact index (SPEC B-13d). 2.12.0: vectors(forItemIDs:modelID:vectorIndex:) / vectors_for_item_ids, the batched payload read (SPEC B-4a). 2.13.0: addVectors / add_vectors, the batched binary Engram write (SPEC B-3e), and the resident-array cell (ResidentArrayCell / ResidentCell, ResidentArrayStore.residentCell / resident_cell, BruteForceIndex.follow) that lets the store append without copying the array. 2.17.0: HNSWIndex.buildBulk(_:threads:) / HNSWIndex::build_bulk, hnswBuildBatch / HNSW_BUILD_BATCH and hnswDefaultBuildThreads() / default_build_threads(), the parallel deterministic bulk build (SPEC B-13e). 2.17.1: combines two development lines (both changelogs kept). 2.19.0: brought into line with the code in both ports: schema v7, seven SynapseKitError cases, the shadow-generation methods in both ports, the corrected engine-type rows, a parity table, and the exact-key delete, HNSW maintenance, serving-generation, centroid and strict span snapshot methods. 2.20.0: buildingShadowGenerations() / building_shadow_generations(), and reclaimSupersededGenerations keeps every building shadow, including one begun before a reopen (SPEC B-16d). 2.21.0: DenseHit.encodeFloatDistance / decodeFloatDistance and DenseHit.init(key:floatDistance:metric:) (Swift), DenseHit::encode_float_distance / decode_float_distance (Rust): a float lane's raw distance is lossless and order-preserving in both ports (SPEC B-13f). 2.21.1: FloatSimHashEmbeddingProvider lists embedFloat / embed_float and embedPair / embed_pair; embedPair runs the inference closure once in both ports. 2.22.0: SynapseKitError gains nonFiniteVector / NonFiniteVector, thrown by every float write before any row is written (SPEC B-13g), and loses the never-raised notFound / NotFound; writeContainerVectors checks the span generation inside its transaction; the float-lane VectorMatch.distance saturates; rebuildHNSWIndex does nothing while a publish flip is open. 2.23.0: VectorStore.shared(for:sidecarURL:) / VectorStore::shared_for, the one-store-per-storage lookup (SPEC § 11), and the error case storeConfigurationMismatch / StoreConfigurationMismatch; direct construction becomes non-public in a later version. 2.24.0: Swift VectorStore.init(..., residentMemoryLedger:) and Rust VectorStore::with_resident_memory_ledger, the ledger the float-index admission gate charges (default ResidentMemoryLedger.shared, SPEC § 12). 2.24.1: version kept equal to SYNAPSEKIT_SPEC 2.24.1; no surface change. 2.25.0: findByKeyword / find_by_keyword matches the query literally (%, _ and \\ are ordinary characters; SPEC B-7); signatures unchanged, behaviour change. 3.0.0 (MAJOR: public initializers removed): direct VectorStore construction is test-only: Swift VectorStore.init is internal (reached through @testable import SynapseKit) and the Rust constructors and with_resident_memory_ledger compile only under cfg(test) or the test-support feature; shared(for:sidecarURL:) / shared_for / open_shared are the only public way to a store, and a Storage conformer used with them must be a reference type (SPEC § 11). 3.0.1: version kept equal to SYNAPSEKIT_SPEC 3.0.1; no surface change (the VectorStore 5->6 hop gains its PostgreSQL step in both ports). 3.1.0: addPayloads / add_payloads drops the model's HNSW lane with its float index, and the next qualifying findNearestFloat / find_nearest_float reloads persisted topology with every batch row (SPEC B-13h); exact-path output is identical to sequential writes below hnswThreshold, while HNSW results are approximate for either write path; signatures unchanged, behaviour change (R-161). 3.2.0: the destroyAllVectors / destroy_all_vectors entry names GeniusLocusKit destroy() as the one composed caller allowed (R-239); no surface change. 4.0.0 (MAJOR: public Rust method removed): VectorStore::delete_payload is removed; deleteVectors(keys:) / delete_vectors with one VectorExactKey deletes the same rows in both ports, and every VectorStore method in § 3 now exists in both ports (R-240, K-320). 4.1.0: no surface change; behaviour note on addPayload / add_payload: while an HNSW graph is resident for the model, a float32 write, a replaced vector included, is inserted into that graph whether or not the model's float index is built (SPEC B-13h, graph membership follows every write). 4.1.1: no surface change; addPayloads / add_payloads drops the model's HNSW lane with its float index under every residency hint, and Swift .diskBacked now matches Rust (K-328). 4.2.0: no signature change; behaviour note on rebuildHNSWIndex(for:) / rebuild_hnsw_index (signature now listed with the HNSW maintenance methods) and the findNearestFloat / find_nearest_float load: a rebuild or load whose table read a serving float write or HNSW lane drop overtook abandons its install, installing and persisting nothing, and a load installs only into a vacant slot (SPEC B-13h install guard, K-330). 4.3.0: no surface change; behaviour note on addPayloads / add_payloads: a row routed into a model's building shadow generation lands in the table only and touches no resident structure of the serving generation, so a shadow float batch no longer drops the serving model's lane in Rust (SPEC B-16a, R-251, K-345). 4.3.1: no surface change; behaviour note on findNearestFloat / find_nearest_float and findFarthestFloat / find_farthest_float: the query-path build of the exact float index is under the SPEC B-13h install guard, so a build whose table read a serving float write or a float-lane drop overtook installs nothing and the query answers from the table scan (K-349; the Rust install-guard gate names match their Swift twins, K-348). 4.4.0: no surface change; behaviour note on addPayload / add_payload, addPayloads / add_payloads, addVectors / add_vectors and writeContainerVectors / write_container_vectors: the single-row mirror applies the row the table holds at the key after the commit, so the resident lanes follow the commit order (K-352), and a write that leaves a row of another kind at a key drops the model's float lane (non-float row) or retires the key's resident binary slots (non-binary row), so nothing of the old kind keeps serving the key (SPEC B-13h, K-350, R-253). 4.4.1: no surface change; the resident-memory admission paragraph says a build that ends without caching its index, including the SPEC B-13h install-guard abandon, releases its charge (SPEC § 12, K-383); the Rust exact-build install-guard gate is discriminating (K-384). 4.5.0: no signature change; behaviour note on publishShadowGeneration(modelIDs:) / publish_shadow_generation: a model's HNSW rebuild the install guard abandons is retried, three attempts in all, each with a fresh flip epoch and membership stamp before its table read, and only when all three abandon does the call return with no graph installed or persisted, the exact index answering until a later standalone rebuild or the model's next swap builds one; rebuildHNSWIndex(for:) / rebuild_hnsw_index still makes one attempt (SPEC B-13h, K-351, R-254). 4.5.1: no surface change; § 8 says batch_size is the number of inputs the batch call was given, and for addPayloads / add_payloads that includes the rows routed into a building shadow generation, Swift now matching Rust (SPEC § 8, K-358); the Rust emit-site list names add_payload and add_vectors. 4.6.0: the run-table surface on ResidentVectorArray (modelRuns, modelScanSlotCount, isFragmented, buildPartitions, extendPartitions, compacted; partitionRange removed; buildPartitions moves from ResidentArrayStore to ResidentVectorArray), the Rust engine::float_scan module and the float-scan page-size test seam, kVecVersion / VEC_VERSION 0x0004, and the paged table scan behind findNearestFloat (SPEC B-6a, B-13i, synapse-scan-perf items 7 and 8); the install-guard paragraph names the query-path HNSW load a publish flip overlaps (SPEC B-13h). 4.6.1: no signature changed; clearAllHNSWIndices / clear_all_hnsw_indices keeps the per-model live float counts in both ports (Rust cleared them), the port-difference wording is removed, and the entry says the clear has no caller in the product (behaviour: SPEC B-13d 4.6.1). 5.0.0 (MAJOR, Rust only, ruling 2026-10-25): the Rust timestamp parameters of add_ri_representation, add_vector, add_vectors, add_payload, write_container_vectors and upsert_container_vector, and the VectorPayloadInput field, are renamed filed_at_ms (i64 epoch milliseconds); no old name kept; no data, schema or behaviour change. 5.0.1 (PATCH, Rust only, conformance fix): no signature changed and no error case added; the Rust addPayloads / add_payloads batch merge replaces by logical position (itemID, vectorIndex, modelID) as Swift does (SPEC B-3e); no data, schema or stored-state change. 5.0.2 (PATCH, conformance fix): both ports retain only the last binary revision per logical position in one batch; Rust immediate sidecar replacement and live counts also use logical position (B-3b/B-3e). No API, schema, storage-key or format change; existing open validation (generation stamp and live count) rebuilds from the table an old ghost sidecar whose live count disagrees with it, as the two-live-slot sidecar against a one-row table does. 5.0.3 (PATCH, wording only): team attribution is removed from this document; version kept equal to SYNAPSEKIT_SPEC 5.0.3; no surface change. 5.0.4 (PATCH, statement of fact): the Rust dependency list is corrected to the manifest, the Swift dependency list is added from its manifest, and the FloatSimHash projection is named as SubstrateML's (not SubstrateLib's); version kept equal to SYNAPSEKIT_SPEC 5.0.4; no surface change. 5.1.0 (MINOR, additive): publishResidentIndex / publish_resident_index states its outcome (success only once the rebuilt resident state is installed; a failed publish leaves the handle publication owed, and the next call rebuilds from committed rows); addPayloads(_:into:) / add_payloads_into states that rows written through a caller-supplied row store install their resident state from commit notifications; a publish inside the caller's own open transaction is a documented caller error (R-315), with each backend's outcome stated under publishResidentIndex; no signature change. 5.2.0 (MINOR): both ports retain abandoned shadow numbers for forward-only non-reissue across reopen, with the pre-fix limitation (S-288); no signature change. 5.2.1 (PATCH, conformance fix): binary matches carry the generation of the rows the serving index was built from, including inside a publish flip; Swift in-flip read-through and delete-notification address resolution conform to Rust (SPEC B-3a); version kept equal to SYNAPSEKIT_SPEC 5.2.1; no surface change. 5.3.0 (MINOR, additive): shadow mutation transactions compose shadow transitions, payloads and claims with caller writes, with commit-only resident effects. 5.3.1: float matches carry the answering generation; no surface change. 5.3.3: the single container upsert is the one-element case of the container batch, all or nothing (S-445); no surface change. 5.3.4 (PATCH): SPEC B-16a/B-13h: Rust commit observation moves the membership epoch of a model whose registry the store has not read, whatever the write's generation, so a cold store's session-staged shadow write can make an in-flight HNSW rebuild or load abandon its install under the B-13h install guard; no resident structure changes; Swift unchanged; no surface change."
spec_type: kit
authors: MOOTx01 maintainers
package: SynapseKit
languages: [swift, rust]
relates_to:
  - SYNAPSEKIT_SPEC.md
purpose: |
  Public API surface of SynapseKit in both ports: the EmbeddingProvider
  abstraction, the built-in FloatSimHashEmbeddingProvider, the
  StoredVector record, the VectorPayloadInput batch-input type, the
  VectorStore CRUD surface (schema v7: item_id/vector_index/kind/payload
  plus the generation column; single-row write-behind path addPayload/add_payload;
  batch amortised path addPayloads/add_payloads; flush quiesce),
  the VectorMatch result type, and the SynapseKitError enum. The companion
  SPEC carries the behavioral contracts (invariants I-1…I-10, conformance
  C-1…C-15, C-12a and C-SIG).
---

# SynapseKit Interface

## Span and container reads

`VectorStore.nearestSpans` / `nearest_spans` ranks current, caller-admitted
serving span rows and returns source/span evidence. `ContainerVectorRow` carries
node ID, coefficients and score. `containerModelID` / `container_model_id`,
`upsertContainerVector` / `upsert_container_vector`,
`deleteContainerVector` / `delete_container_vector` and
`nearestContainers` / `nearest_containers` store and rank one container
revision under the selected span model and generation.
`writeContainerVectors(_:now:)` / `write_container_vectors` applies a batch of
`ContainerVectorWrite` upserts and deletes in one transaction, all or nothing,
so a caller publishing many containers pays one commit. `upsertContainerVector`
/ `upsert_container_vector` is the one-element case of that batch, all or
nothing as well: a span generation that is not, or stops being, the serving one
before its transaction commits refuses the call with `generationChanged` (Rust:
`InvalidPayload`) and writes no row. Post-commit resident bookkeeping can fail
after rows commit. After the commit, each
serving upsert's key leaves the binary lane and the float lane of its container
model drops with a membership bump, so no binary or float row the container row
replaced keeps serving the key (SPEC B-13h change of kind, 4.4.0). The caller
supplies admitted node revisions before top-k; generation changes fail the
read.

`centroidContributions(itemIDs:)` / `centroid_contributions` reads, for the
requested source IDs only (deduplicated, 256 per query), the rows at each
model's serving generation as `CentroidVectorContribution` values (item ID,
model ID and version, generation, space ID, content version, coefficients,
vector index). Binary rows contribute -1/+1 bit coordinates so they never mix
with a float lane, and container rows never feed back into a centroid.

The space ID is
`<model byte length>:<model>|<version byte length>:<version>|<generation>|<kind>|<slot>|<dim>`,
where `kind` is the row kind (0 binary, 1 float32, 2 int8) and `slot` is the
vector index for a whole-item row and `-1` for a span row (an int8 row whose
`ext` carries span metadata), so every span of one model, version, generation
and dimension shares one space while unrelated whole-item slots never do. The
result is sorted by item ID, then space ID, then vector index.

A row with no integer `kind` is skipped, as is a container row (kind 3). For
every other row, in both ports, a missing or wrongly typed `item_id`,
`model_id`, `model_version`, `generation`, `vector_index`, `dim` or `payload`,
a non-positive dimension or a negative vector index throws before the
serving-generation filter, so even a row outside the serving generation throws.
Rows outside the model's serving generation are then skipped. For serving rows,
a payload of the wrong length, a missing, non-finite or negative int8 `scale`,
undecodable span metadata (a non-empty `ext` that does not decode) or a
non-finite coefficient throws. An unknown kind (not 0 to 3) throws in both
ports, at a different point: Swift checks it with the field checks, before the
serving-generation filter, so a non-serving row of unknown kind throws; Rust
checks it after the filter, so it throws only for a serving row and skips a
non-serving one (a port difference). A model whose serving generation changed
between the per-model read and the final check also throws. Swift throws
`ContainerVectorError.invalidVector` for the first group and
`ContainerVectorError.generationChanged` for the second; Rust returns
`SynapseKitError::InvalidPayload` for both (a port difference in the error
type). Storage failures propagate (`StoreUnavailable` in Rust).

`strictSpanVectorSnapshot(itemIDs:modelID:)` / `strict_span_vector_snapshot`
reads every requested serving-generation span row without discarding malformed
rows, and returns a `StrictSpanVectorSnapshot` (model ID, serving generation,
rows by item ID, malformed rows). It is separate from `spanVectors`, which keeps
its tolerant behaviour. A strict caller rejects a non-empty `malformedRows` and
calls `revalidatesStrictSpanVectorSnapshot(_:)` /
`revalidates_strict_span_vector_snapshot`, which returns whether the model's
serving generation still equals the snapshot's (no content claim), before it
publishes a result.

```swift
public func centroidContributions(itemIDs: [String]) async throws -> [CentroidVectorContribution]
public func strictSpanVectorSnapshot(itemIDs: [String], modelID: String) async throws
    -> StrictSpanVectorSnapshot
public func revalidatesStrictSpanVectorSnapshot(_ snapshot: StrictSpanVectorSnapshot) async throws -> Bool
```

```rust
pub fn centroid_contributions(&self, item_ids: &[String])
    -> Result<Vec<CentroidVectorContribution>, SynapseKitError>;
pub fn strict_span_vector_snapshot(&self, item_ids: &[&str], model_id: &str)
    -> Result<StrictSpanVectorSnapshot, SynapseKitError>;
pub fn revalidates_strict_span_vector_snapshot(&self, snapshot: &StrictSpanVectorSnapshot)
    -> Result<bool, SynapseKitError>;
```

## Existing vector lifecycle for scoped LSA

The existing public pair is used; no new vector kind or sync API is added.

```swift
public func replaceModelVectors(
    modelID: String, _ batch: [VectorPayloadInput]
) async throws
```

```rust
pub fn replace_model_vectors(
    &self, model_id: &str, batch: &[VectorPayloadInput],
) -> Result<(), SynapseKitError>;
```

The write target is the model's building shadow epoch, if present, otherwise
its serving epoch. Shadow replacement preserves serving rows. Callers continue
to use `beginShadowGeneration`, `publishShadowGeneration` and
`abandonShadowGeneration` (Rust snake_case counterparts) to own publication;
batch replacement alone does not publish. The existing admitted nearest-float
pair returns `VectorMatch.generation` as the actual numeric storage epoch.
CorpusKit/GLK validate that epoch against their pinned wing basis and separately
report the basis digest. The separate container/span surfaces are governed above and are not extended by this section.

## RI profile surface

Both ports expose `RIRepresentation` with `fp32/2048`, `int8/2048`, `int8/512`;
profile properties define model ID/version, dimensions and payload kind. Encoding
and decoding validate exact shape, finite numbers, scales and codebook values.
`storagePayload` / `storage_payload` changes numeric encoding only for reserved
int8 RI model IDs; other producers keep their existing representation.

`VectorStore.addRIRepresentation` / `add_ri_representation` writes through the
existing generation-aware payload store. `findNearestRIRepresentation` /
`find_nearest_ri_representation` accepts the profile, probe, limit and an item
admission predicate. It returns only that profile's serving rows. `VectorMatch`
continues to carry a numeric storage epoch; the higher signal receipt's generation
is the provider basis digest. These are distinct values, not interchangeable IDs.

Both methods are `VectorStore` extensions (Swift `RIRepresentationStore.swift`,
Rust `ri_representation/vector_store_ri.rs`, a child module of `ri_representation.rs`). `addRIRepresentation` encodes the vector under the
profile and writes it with `addPayload` under the profile's model ID and version.
`findNearestRIRepresentation` validates the probe, returns `[]` for a zero limit,
and ranks the profile's admitted serving rows.

```swift
public func addRIRepresentation(
    itemID: String, vectorIndex: UInt32, vector: [Float],
    representation: RIRepresentation, filedAt: Date
) async throws
public func findNearestRIRepresentation(
    probe: [Float], representation: RIRepresentation, limit: Int,
    acceptingItemID: @escaping @Sendable (String) -> Bool = { _ in true }
) async throws -> [VectorMatch]
```

```rust
pub fn add_ri_representation(
    &self, item_id: &str, vector_index: u32, vector: &[f32],
    representation: RIRepresentation, filed_at_ms: i64,
) -> Result<(), SynapseKitError>;
pub fn find_nearest_ri_representation(
    &self, probe: &[f32], representation: RIRepresentation, limit: usize,
    accepting_item_id: impl Fn(&str) -> bool,
) -> Result<Vec<VectorMatch>, SynapseKitError>;
```


## § 1: Package layout

### GLK identity and ownership rule (1.1 target)

`itemID` remains an opaque SynapseKit string. The composition layer assigns its
meaning: GLK Corpus rows always use canonical `Drawer.id`, while standalone
CorpusKit may use document or optional passage index-unit IDs. GLK never stores
a passage/chunk ID in a Corpus vector row. Composed callers delete vectors by
declared item/lane/model ownership; whole-table destruction is not a GLK
cleanup or migration operation.

**Swift:** `packages/kits/SynapseKit/`

- `Sources/SynapseKit/SynapseKit.swift`: module documentation only (no
  symbols; the kit's surface is the types below)
- `Sources/SynapseKit/EmbeddingProvider.swift`: the `EmbeddingProvider`
  protocol
- `Sources/SynapseKit/EmbeddingProvider+Defaults.swift`: the default
  implementations of `embedFloat`, `embedPair` and `embedBatch`
- `Sources/SynapseKit/FloatSimHashEmbeddingProvider.swift`: the built-in
  provider
- `Sources/SynapseKit/StoredVector.swift`: the storage record
- `Sources/SynapseKit/VectorMatch.swift`: the nearest-neighbour result
- `Sources/SynapseKit/VectorStore.swift`: the PersistenceKit-backed actor
  (stored properties, `init` and `_buildResidentCandidate`; the rest is in
  `Sources/SynapseKit/VectorStore/`)
- `Sources/SynapseKit/SynapseKitError.swift`: the error enum
- depends on `EngramLib`, `SubstrateML`, `SubstrateKernel`, `PersistenceKit`, `IntellectusLib`, and `MootProductIdentity`, plus the system modules Foundation, OSLog and Synchronization, and Darwin or Glibc as conditional platform modules chosen by `#if canImport` in `ResidentArrayStore.swift` (`Package.swift`)
- `Tests/SynapseKitTests/`, `Package.swift`

**Rust:** `packages/kits/SynapseKit/rust/`, crate `synapsekit`

- `src/lib.rs`: re-exports
- `src/embedding_provider.rs`: the `EmbeddingProvider` trait
- `src/simhash_embedding_provider.rs`: `FloatSimHashEmbeddingProvider`
- `src/vector_store.rs`: `VectorStore`; `src/vector_store/stored_vector.rs`:
  `StoredVector`; `src/vector_store/vector_match.rs`: `VectorMatch`
- `src/error.rs`: `SynapseKitError`
- depends on `engram-lib`, `substrate-ml`, `substrate-kernel`, `persistence-kit`, `intellectus-lib`, `uuid` (the `[dependencies]` of `rust/Cargo.toml`); `substrate-types` is a `[dev-dependencies]` entry used only by test code: the `#[cfg(test)]` golden pin in `src/engine/mod.rs` and the test programs under `rust/tests/`

Both ports are backend-agnostic: `VectorStore` holds `any Storage` (Swift) /
`Arc<dyn Storage>` (Rust) and never names a backend. Over the on-disk SQLite
backend (`SQLiteStorage` / `persistence_kit::SqliteStorage`) the resident
binary array and the Lane D float lane persist across a process restart:
rebuilt from the durable `vectors` table, or loaded from the `.vec` sidecar
when one is supplied and current. This cross-restart persistence is a
conformance requirement gated in both ports (SYNAPSEKIT_SPEC, "Cross-restart
persistence"). PostgreSQL is the remote-backed v1.1 path (federation).

## § 2: Public types

### `EmbeddingProvider`

The abstraction over on-device embedding generation: text →
model-tagged `Engram` (SPEC § 4, I-1; § 5, B-1/B-2; I-5 empty-input
contract).

**Swift:**

```swift
public protocol EmbeddingProvider: Sendable {
    var modelID: String { get }
    var modelVersion: String { get }
    func embed(_ text: String) async throws -> Engram

    // Float lane source (Lane D): the pooled dense float vector the provider
    // computes on the way to the SimHash projection — retained, not recomputed.
    // Default impl throws (float lane is opt-in); providers that run a real
    // inference pass override to return the pooled vector. Empty input → [].
    func embedFloat(_ text: String) async throws -> [Float]

    // Batched embedding; default sequential impl in a public extension.
    // Providers with batched CoreML graphs override for throughput.
    // Order of outputs matches the order of inputs; empty entries in
    // the input array yield Engram.zero per the embed contract.
    func embedBatch(_ texts: [String]) async throws -> [Engram]
}
```

**Rust:**

```rust
pub trait EmbeddingProvider: Send + Sync {
    fn model_id(&self) -> &str;
    fn model_version(&self) -> &str;
    fn embed(&self, text: &str) -> Result<Engram, SynapseKitError>;

    // Float lane source (Lane D): the pooled dense float vector. Default
    // impl errors (float lane is opt-in); providers that run a real
    // inference pass override to return the pooled vector. Empty input → [].
    fn embed_float(&self, text: &str) -> Result<Vec<f32>, SynapseKitError>;

    // Batched embedding; default sequential impl in the trait body.
    // Providers with batched inference (e.g. ONNX with a batch dim)
    // can override. Order of outputs matches the order of inputs;
    // empty entries yield `Engram::ZERO` per the `embed` contract.
    fn embed_batch(&self, texts: &[&str]) -> Result<Vec<Engram>, SynapseKitError> {
        let mut out = Vec::with_capacity(texts.len());
        for t in texts { out.push(self.embed(t)?); }
        Ok(out)
    }
}
```

### `FloatSimHashEmbeddingProvider`

The built-in deterministic provider: a host-supplied inference closure
produces a dense `[Float]` / `Vec<f32>`, which is projected to a 256-bit
`Engram` through SubstrateML's canonical FloatSimHash using a stable
per-provider seed (SPEC § 4, I-4; § 5, B-1).

**Swift:**

```swift
public struct FloatSimHashEmbeddingProvider: EmbeddingProvider {
    public let modelID: String
    public let modelVersion: String
    public let projectionSeed: UInt64
    public let inference: @Sendable (String) async throws -> [Float]

    public init(
        modelID: String,
        modelVersion: String,
        projectionSeed: UInt64,
        inference: @escaping @Sendable (String) async throws -> [Float]
    )

    public func embed(_ text: String) async throws -> Engram
    public func embedFloat(_ text: String) async throws -> [Float]
    public func embedPair(_ text: String) async throws -> (engram: Engram, floats: [Float])
}
```

`embedPair` / `embed_pair` calls the inference closure once and returns the
projected engram with the vector it projected, equal to `(embed(text),
embedFloat(text))`. Empty input returns the zero engram and an empty vector
without calling the closure; an inference error is thrown
(`EmbeddingFailed` in Rust), as from `embed`.

**Rust:**

```rust
pub struct FloatSimHashEmbeddingProvider { /* model_id, model_version, projection_seed, inference */ }

impl FloatSimHashEmbeddingProvider {
    pub fn new(
        model_id: impl Into<String>,
        model_version: impl Into<String>,
        projection_seed: u64,
        inference: impl Fn(&str) -> Result<Vec<f32>, String> + Send + Sync + 'static,
    ) -> Self;
}

impl EmbeddingProvider for FloatSimHashEmbeddingProvider { /* model_id, model_version, embed, embed_float, embed_pair */ }
```

### `StoredVector`

One row of the `vectors` table: the record returned by
`vectors(forItemID:)` (SPEC § 4, I-1/I-3; § 5, B-5/B-9). Lane F rename:
`drawerID` → `itemID` (mirrors the `drawer_id` → `item_id` column rename).
`vectorIndex` (0 for single-vector items; 0..N-1 for ColBERT token vectors)
was added in schema v2.

**Swift:**

```swift
public struct StoredVector: Sendable, Equatable {
    public let id: String            // UUID string, stable across upserts
    public let itemID: String        // GLK: Drawer UUID; standalone: opaque item id
    public let vectorIndex: UInt32   // 0 for single-vector; token slot for ColBERT
    public let modelID: String
    public let modelVersion: String
    public let engram: Engram        // binary payloads only; float/int8 via getPayload
    public let filedAt: Date         // round-tripped through TEXT ISO8601

    public init(id: String,
                itemID: String,
                vectorIndex: UInt32 = 0,
                modelID: String,
                modelVersion: String,
                engram: Engram,
                filedAt: Date)
}
```

**Rust:**

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct StoredVector {
    pub id: String,
    pub item_id: String,        // was drawer_id (Lane F rename)
    pub vector_index: u32,      // 0 for single-vector
    pub model_id: String,
    pub model_version: String,
    pub engram: Engram,         // binary payloads only
    pub filed_at: i64,          // Unix epoch milliseconds (TypedValue::Timestamp)
}
```

**Parity delta:** `filed_at`, Swift `Date` (TEXT ISO8601 round-trip, sub-ms
precision lost) / Rust `i64` (Unix epoch milliseconds). Value-equivalent across
ports; sanctioned date-storage seam.

### `VectorMatch`

A nearest-neighbour result: one matched item, the distance, and the
producing model's id (SPEC § 4, I-2; § 5, B-6/B-10). Engine output is
ordered by the universal tie-break (distance ASC, vecHash ASC, itemID
ASC: SPEC 1.9.0); the type's own `Comparable` remains (distance,
itemID) for within-estate sorting, so consumers MUST NOT re-sort an
engine result (a re-sort of tied rows discards the content-stable
order). Lane F rename: `drawerID` → `itemID`.

**Swift:**

```swift
public struct VectorMatch: Sendable, Comparable, Equatable {
    public let itemID: String    // GLK: Drawer UUID; standalone: opaque item id
    public let distance: Int     // Hamming 0…256 (binary lane) or float distance × 10_000, rounded, saturating to the Int32 range, NaN → 0 (float lane: cosine, L2, dot)
    public let modelID: String

    public init(itemID: String, distance: Int, modelID: String)
    public static func < (lhs: VectorMatch, rhs: VectorMatch) -> Bool  // by distance asc, itemID asc tiebreak
}
```

**Rust:**

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VectorMatch {
    pub item_id: String,    // was drawer_id (Lane F rename)
    pub distance: i32,      // Hamming 0..=256 or float distance × 10_000, rounded, saturating to the i32 range, NaN → 0
    pub model_id: String,
}

impl Ord for VectorMatch { /* distance asc, then item_id asc */ }
impl PartialOrd for VectorMatch { /* delegates to Ord */ }
```

### `DenseHit`

One engine search result (SPEC B-6, B-13f). `rawDistance` / `raw_distance`
is one 32-bit integer for every lane and integer order on it is distance
order. Binary Hamming: the popcount, 0…256. Float lanes (cosine, L2, dot) and
Jaccard: the f32 distance through `encodeFloatDistance` /
`encode_float_distance`: the bit pattern when non-negative, the 31 non-sign
bits flipped when negative, -0.0 as 0. The encoding is lossless; the typed
accessors decode it exactly.

**Swift:**

```swift
public struct DenseHit: Sendable, Equatable {
    public let key: VectorRecordKey
    public let rawDistance: Int32
    public let metric: DenseMetric

    public init(key: VectorRecordKey, rawDistance: Int32, metric: DenseMetric)
    public init(key: VectorRecordKey, jaccardDistance: Double)
    public init(key: VectorRecordKey, floatDistance: Float, metric: DenseMetric)
    public init(key: VectorRecordKey, hammingDistance: Int)

    public static func encodeFloatDistance(_ distance: Float) -> Int32
    public static func decodeFloatDistance(_ raw: Int32) -> Float

    public var hammingDistance: Int { get }
    public var jaccardDistance: Double? { get }   // nil unless .binary(.jaccard)
    public var floatDistance: Float? { get }      // nil unless .float(_)
}
```

**Rust:**

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DenseHit {
    pub key: VectorRecordKey,
    pub raw_distance: i32,
    pub metric: DenseMetric,
}

impl DenseHit {
    pub fn encode_float_distance(distance: f32) -> i32;
    pub fn decode_float_distance(raw: i32) -> f32;
    pub fn jaccard(key: VectorRecordKey, distance: f64) -> Self;
    pub fn jaccard_distance(&self) -> Option<f64>;  // None unless Binary(Jaccard)
    pub fn hamming_distance(&self) -> Option<u32>;  // None unless binary
    pub fn float_distance(&self) -> Option<f32>;    // None unless Float(_)
}

impl Ord for DenseHit { /* raw_distance asc, then key asc */ }
```

### `VectorPayloadInput`

One row of input for the bulk `addPayloads(_:)` / `add_payloads` path.
Bundles a `VectorPayload` with the index metadata that a single
`addPayload` call would otherwise take as separate arguments (SPEC §5,
B-3b). The import and migration path builds an array/slice of
these and submits them in one batch so the resident array, sidecar, and
both indexes are updated once for the whole batch rather than once per row.

**Swift:**

```swift
public struct VectorPayloadInput: Sendable, Equatable {
    public let itemID: String          // GLK: Drawer UUID; standalone: opaque item id
    public let vectorIndex: UInt32     // 0 for single-vector; token position for ColBERT
    public let payload: VectorPayload  // binary, float32, or int8 typed payload
    public let modelID: String
    public let modelVersion: String
    public let filedAt: Date           // passed in — never read from Date() inside the engine

    public init(
        itemID: String,
        vectorIndex: UInt32,
        payload: VectorPayload,
        modelID: String,
        modelVersion: String,
        filedAt: Date
    )
}
```

**Rust:**

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct VectorPayloadInput {
    pub item_id: String,
    pub vector_index: u32,
    pub payload: VectorPayload,
    pub model_id: String,
    pub model_version: String,
    pub filed_at_ms: i64,   // Unix epoch milliseconds — never read from system clock
}
```

**Parity delta:** `filedAt`, Swift `Date` / Rust `i64` Unix epoch
milliseconds. Sanctioned date-storage seam (same as `StoredVector`).

### `VectorStore`

The PersistenceKit-backed store. A Swift `actor` (async surface mirrors
PersistenceKit's `RowStore`); a Rust `struct` holding `Arc<dyn Storage>`
behind a `Mutex`. Constructed against an already-opened `Storage`; the
caller opens the schema (SPEC § 4, I-6). Methods are in § 3.

**Swift:**

```swift
public actor VectorStore {
    public static let schemaDeclaration: SchemaDeclaration
    public static let kitID: String              // "SynapseKit" — schemaDeclaration.kitID's single source
    public static let formerKitIDs: [String]     // ["VectorKit"] — ledger ids the row carried before kitID, oldest first
    /// Move the ledger row under any former id to `kitID` before `migrate(to: schemaDeclaration)`
    /// (SPEC I-10). `.renamed` / `.noRow` pass; `.conflict` leaves both rows, logs one warning,
    /// and returns. Throws `SynapseKitError.storeUnavailable` only when the rename call itself fails.
    public static func prepareSchemaLedger(storage: any Storage) async throws
    public let mihThreshold: UInt32   // default 50_000; promotion boundary BruteForce→MIH

    /// Internal, test-only (SPEC § 11): reached through `@testable import SynapseKit`.
    init(
        storage: any Storage,
        sidecarURL: URL? = nil,        // optional .vec packed binary sidecar
        mihThreshold: UInt32 = 50_000,
        mihBandCount: MIHBandCount = .m16,
        deferredPendingLimit: Int = 50_000,      // pending records before a deferred window flushes early
        hnswThreshold: UInt32 = hnswDefaultThreshold,  // live float count at which HNSW serves cosine
        residentMemoryLedger: ResidentMemoryLedger = .shared  // float-index admission charges this ledger (SPEC § 12)
    )
    /// THE store for `storage` (SPEC § 11): same instance per storage object, held weakly.
    /// Throws `storeConfigurationMismatch` when the live store has a different sidecar.
    public static func shared(for storage: any Storage & AnyObject,
                              sidecarURL: URL? = nil) throws -> VectorStore
    // CRUD + query methods: see § 3
}
```

**Rust:**

```rust
pub struct VectorStore { /* Arc<Mutex<HotState>>, storage: Arc<dyn Storage>, … */ }

impl VectorStore {
    pub fn schema_declaration() -> SchemaDeclaration;
    pub const KIT_ID: &'static str;                 // "SynapseKit"
    pub const FORMER_KIT_IDS: &'static [&'static str]; // &["VectorKit"]
    /// Twin of `prepareSchemaLedger(storage:)` (SPEC I-10); `Conflict` warns and returns `Ok`,
    /// only a failed rename call → `SynapseKitError::StoreUnavailable`.
    pub fn prepare_schema_ledger(storage: &dyn Storage) -> Result<(), SynapseKitError>;
    // Test-only (SPEC § 11): new .. with_resident_memory_ledger below compile
    // only under #[cfg(any(test, feature = "test-support"))].
    pub fn new(storage: Arc<dyn Storage>, sidecar_path: Option<PathBuf>) -> Self; // MIH 50_000 / M16
    pub fn new_with_threshold(storage: Arc<dyn Storage>, sidecar_path: Option<PathBuf>,
                              mih_threshold: u32, mih_band_count: MIHBandCount) -> Self;
    pub fn new_with_deferred_limit(storage: Arc<dyn Storage>, sidecar_path: Option<PathBuf>,
                                   mih_threshold: u32, mih_band_count: MIHBandCount,
                                   deferred_pending_limit: usize) -> Self;
    pub fn new_no_sidecar(storage: Arc<dyn Storage>) -> Self;          // new(storage, None)
    pub fn open(storage: Arc<dyn Storage>) -> Result<Self, SynapseKitError>; // opens schema, returns store (no sidecar)
    pub fn open_with_hnsw_threshold(storage: Arc<dyn Storage>, hnsw_threshold: u32)
        -> Result<Self, SynapseKitError>;                             // test seam: opens schema, custom HNSW threshold, no sidecar
    /// Charge `ledger` instead of `ResidentMemoryLedger::shared()` (SPEC § 12). Float indexes
    /// already built are dropped and released on the previous ledger.
    pub fn with_resident_memory_ledger(self, ledger: &'static ResidentMemoryLedger) -> Self;
    /// THE store for `storage` (SPEC § 11): same Arc per storage object, held weakly.
    /// `StoreConfigurationMismatch` when the live store has a different sidecar.
    pub fn shared_for(storage: Arc<dyn Storage>, sidecar_path: Option<PathBuf>)
        -> Result<Arc<VectorStore>, SynapseKitError>;
    /// Opens the schema, then `shared_for(storage, None)`.
    pub fn open_shared(storage: Arc<dyn Storage>) -> Result<Arc<VectorStore>, SynapseKitError>;
    // CRUD + query methods: see § 3
}
```

**One store per storage (SPEC § 11).** Every production opener of a storage
obtains its store through `shared(for:sidecarURL:)` / `shared_for` /
`open_shared`; these are the only public way to a store. Direct construction is
test-only: the Swift initializer is `internal` (tests use
`@testable import SynapseKit`), and the Rust constructors and
`with_resident_memory_ledger` are compiled only under `cfg(test)` or the
`test-support` feature, which a consuming crate enables in `[dev-dependencies]`
only. A `Storage` conformer used with the lookup must be a reference type, one
instance per estate: the registry keys on instance identity, so a value-type
conformer, or a second instance over the same estate, would get a second
store.

**Float scan page size (SPEC B-13i, test seam).** A table scan reads
`clamp(256 KiB / (4 * dim + 512), 32, 4096)` rows a page. Tests that must
cross a page boundary on a small table force the page size with Swift
`setFloatScanPageRowsForTesting(_ rows: Int)` (`internal`, reached through
`@testable import SynapseKit`) or Rust
`set_float_scan_page_rows_for_testing(&self, rows: usize)` (compiled only under
`cfg(test)` or the `test-support` feature); zero restores the byte-budget
default. Neither is production surface.

**Recovery candidate adoption hold (S-488, test seam, Swift only).** Tests
that must act inside resident recovery's adoption window set a hold with Swift
`_setRecoveryCandidateAdoptionHoldForTesting(_ hold: (@Sendable () async -> Void)?)`
(`internal`, reached through `@testable import SynapseKit`); nil clears it.
When set, resident recovery awaits it after each recovery candidate is built,
and before the revision check that gates its adoption and the adoption itself
(the swap of the serving resident store and indexes). When the candidate was rebuilt, its
sidecar file is already written at that point; a memory-only store has no
sidecar. The recovering caller holds the publication turn while it waits, so a
flush or other publication work started meanwhile waits for the release. The
warm load of a current sidecar does not pass through it. The hold stays set
until cleared; unset, recovery is unchanged. Rust has no twin: it installs
its recovery snapshot under its `HotState` lock and never swaps its array store, so it has no such
window. It is not production surface.

**Resident memory admission (SPEC § 12).** Every float index is charged on a
PersistenceKit `ResidentMemoryLedger` before it is built and released when it
is dropped, when its build ends without caching it, or when the store is
released. SPEC § 12 lists the builds that end without caching an index: no
rows, an error, a publish flip during the build, and a build whose table read
a serving float write or a drop of the model's float lane overtook (the SPEC
B-13h install-guard abandon). The default is the process-wide
`ResidentMemoryLedger.shared` / `ResidentMemoryLedger::shared()`, whose cap a
host sets once at startup; the shared-store lookup always uses it. A private
ledger (`residentMemoryLedger:` / `with_resident_memory_ledger`) isolates a
store's accounting; both are on the test-only construction path.

**`vectors` table schema: schema version 7 (multi-vector + forward-compatible ext slot + `filed_at` index + `generation` column and indices):**
declared by `VectorStore.schemaDeclaration` / `VectorStore::schema_declaration()`.

| Column | Type | Nullable | Notes |
|---|---|---|---|
| `id` | UUID / TEXT | NOT NULL | Primary key. Stable across upserts. |
| `item_id` | TEXT | NOT NULL | Opaque item identity; canonical Drawer UUID for every GLK Corpus row. (Renamed from `drawer_id`.) |
| `vector_index` | INTEGER | NOT NULL DEFAULT 0 | 0 for single-vector; 0..N-1 for ColBERT token vectors. |
| `model_id` | TEXT | NOT NULL | Embedding model identifier. |
| `model_version` | TEXT | NOT NULL | Model weights version. |
| `kind` | INTEGER | NOT NULL DEFAULT 0 | `VectorKind` raw value: 0=Binary, 1=Float32, 2=Int8. |
| `dim` | INTEGER | NOT NULL DEFAULT 256 | Number of logical dimensions. |
| `payload` | BLOB | NOT NULL | Vector bytes: 32 bytes (binary); dim×4 (float32); dim (int8). (Renamed from `engram`.) |
| `scale` | REAL | NULL | Int8 dequantization scale. NULL for binary and float32. |
| `filed_at` | TIMESTAMP TEXT | NOT NULL | ISO8601 text (TEXT, not REAL). |
| `ext` | JSON | NULL | the forward-compatible ext-slot contract forward-compat slot (schema v3). Inert in 1.0: written NULL / omitted on insert, never read. |
| `generation` | INTEGER | NOT NULL DEFAULT 0 | Storage epoch of the row (schema v6). Serving and shadow rows of one model differ only here. |

UNIQUE constraint: `(item_id, vector_index, model_id, generation)` (schema v6).
Indices: `idx_vectors_item` on `(item_id)`; `idx_vectors_model_item` on `(model_id, item_id)`;
`idx_vectors_filed_at_item` on `(filed_at, item_id)` (schema v4: covers `recentItemIDs` ORDER BY, enabling an ordered index scan rather than full-table filesort);
`idx_vectors_model_generation` on `(model_id, generation)` (schema v6: generation-filtered scans);
`idx_vectors_item_model_kind_generation` on `(item_id, model_id, kind, generation)` (schema v7).
The same declaration carries the `hnsw_graph` table (schema v5, `generation` since v6) and the
`vector_generations` registry table (schema v6: per-model `serving_generation`, `shadow_generation`, `shadow_state`; states `building`, `pending-reclaim` and `abandoned`).

(SPEC § 4, I-3/I-4; declared by `schemaDeclaration` / `schema_declaration()`.)

**Schema-ledger preparation (SPEC I-10).** `VectorRepresentationClaims`
carries the same trio for its own ledger row: `kitID` / `KIT_ID` =
`"SynapseKitClaims"`, `formerKitIDs` / `FORMER_KIT_IDS` = `["VectorKitClaims"]`,
and `prepareSchemaLedger(storage:)` / `prepare_schema_ledger(storage)`. Every
consumer that applies a SynapseKit declaration to a storage it did not just
create calls the matching preparer first; CorpusKit's `Corpus` and
`CorpusContentEngine` constructors do, and the GeniusLocusKit 1.4 → 1.5
capsule reads its `(from, to)` pairs from these constants.

### `VectorRepresentationClaims` session participants

Register refreshes a claim; release removes it or does nothing if absent. Both
use the supplied open session rows for the same Storage and share its gate.
Foreign or non-session rows refuse with `invalidPayload` / `InvalidPayload`.
Swift propagates an underlying row-store error unchanged. Rust maps a
`StorageError` to `SynapseKitError::StoreUnavailable` with the error's string.

```swift
/// Register a representation claim in this Storage's shadow mutation session.
public func registerClaim(
    consumer: String, key: VectorRepresentationKey, now: Date, into rows: any RowStore
) async throws
/// Release a representation claim in this Storage's shadow mutation session.
public func releaseClaim(consumer: String, key: VectorRepresentationKey, into rows: any RowStore) async throws
```

```rust
/// Register a claim through the open shadow session belonging to this storage.
pub fn register_claim_into(
    &self, consumer: &str, key: &VectorRepresentationKey, now_millis: i64,
    rows: &Arc<dyn RowStore>,
) -> Result<(), SynapseKitError>;
/// Release a claim through the open shadow session belonging to this storage.
pub fn release_claim_into(
    &self, consumer: &str, key: &VectorRepresentationKey, rows: &Arc<dyn RowStore>,
) -> Result<(), SynapseKitError>;
```

## § 3: Public functions

### `embed`

Generate a model-tagged engram for text (SPEC § 5, B-1/B-2; I-5). See
`EmbeddingProvider` / `FloatSimHashEmbeddingProvider` in § 2 for the
signatures.

### `VectorStore.defaultSidecarURL(for:)` / `default_sidecar_path` (static sidecar helper)

Returns the conventional `.vectors.vec` sidecar URL / path for a SQLite-backed
storage, or `nil` / `None` for non-file backends (in-memory, PostgreSQL) where a
local sidecar does not apply. The filename convention (same base name as the
SQLite file, `.vectors.vec` extension) lives in SynapseKit so every caller derives
the same stable path. Pass the result as the `sidecarURL` / `sidecar_path`
argument to `VectorStore.shared(for:sidecarURL:)` / `VectorStore::shared_for` to enable
sidecar persistence.

**Swift:**

```swift
public static func defaultSidecarURL(for storage: any Storage) -> URL?
```

**Rust:**

```rust
pub fn default_sidecar_path(storage: &Arc<dyn Storage>) -> Option<PathBuf>;
```

### `VectorStore.shared(for:sidecarURL:)` / `shared_for` (one store per storage)

Returns THE `VectorStore` for a storage instance (SPEC § 11). Every caller
holding the same storage object gets the same store; the first caller, or the
first after the previous store was released, gets a new one with default
thresholds. This is the only public way to a store (direct construction is
test-only, SPEC § 11). Keyed on the storage's identity (Swift `ObjectIdentifier`,
Rust the address behind the `Arc`), never on its configuration, so the
`Storage` conformer must be a reference type and the host must hand every
opener of an estate the same instance. The registry holds the store weakly and
sweeps released entries on every call; concurrent callers on one storage get
one store. The caller opens the schema first.

Sidecars are compared as lexically normalised absolute paths (SPEC § 11): a
relative path resolves against the current directory, `.` is dropped, `..`
removes the component before it, repeated and trailing `/` are ignored, and
neither symlinks nor the filesystem are consulted. `/x/./y` and `/x/y` are one
sidecar; `/x/z` is another.

Errors: `storeConfigurationMismatch` / `StoreConfigurationMismatch` when the
storage already has a live store opened with a different sidecar URL / path.

**Swift:**

```swift
public static func shared(for storage: any Storage & AnyObject,
                          sidecarURL: URL? = nil) throws -> VectorStore
```

**Rust:**

```rust
pub fn shared_for(storage: Arc<dyn Storage>, sidecar_path: Option<PathBuf>)
    -> Result<Arc<VectorStore>, SynapseKitError>;
```

### `VectorStore::open_shared` (Rust: open the schema, then the shared store)

Opens `schema_declaration()` on the storage,
then returns `shared_for(storage, None)`, so it hands back the same `Arc` as
every other `open_shared` or `shared_for` caller on that storage object. The
schema open runs on every call; a schema already at its declared version
migrates nothing.

Errors: `StoreUnavailable` when the schema open fails (nothing is registered);
`StoreConfigurationMismatch` when the storage already has a live store opened
with a sidecar.

Swift has no twin: no Swift constructor opens the schema. The Swift caller
opens `schemaDeclaration` on the storage, then calls `shared(for:)`.

**Rust:**

```rust
pub fn open_shared(storage: Arc<dyn Storage>) -> Result<Arc<VectorStore>, SynapseKitError>;
```

### `VectorStore.addVector` / `add_vector` (binary convenience)

Upsert a binary (Engram) vector at `vectorIndex=0`; updates in place on
`(itemID, 0, modelID)` (SPEC § 5, B-3). For multi-vector items use
`addPayload` / `add_payload` directly.

**Swift:**

```swift
public func addVector(
    itemID: String,       // was drawerID (Lane F rename)
    engram: Engram,
    modelID: String,
    modelVersion: String,
    filedAt: Date
) async throws
```

**Rust:**

```rust
pub fn add_vector(
    &self,
    item_id: &str,        // was drawer_id (Lane F rename)
    engram: &Engram,
    model_id: &str,
    model_version: &str,
    filed_at_ms: i64,
) -> Result<(), SynapseKitError>;
```

### `VectorStore.addVectors(_:modelID:modelVersion:filedAt:)` / `add_vectors` (batched binary write)

Upsert a batch of binary Engram vectors, all of one model and version, at
`vectorIndex` 0 in one call (SPEC B-3e). It writes the same `vectors` rows, at
the same keys, as one `addVector` per element, and leaves the same resident
array and search results; the resident array and both indexes are updated once
for the whole batch, so the per-write fixed costs (index coherence check,
live-key lookup, resident-array append) are paid once. Within a batch a
repeated `itemID` keeps the LAST engram. Shadow-generation rows land in the
table only, exactly as `addPayload`. An empty batch is a no-op. The sidecar is
write-behind as for `addPayload`. A batch with a serving row drops the model's
float lane (float index and HNSW graph) with a membership bump, so no float a
binary row replaced keeps serving its key (SPEC B-13h change of kind, 4.4.0).

**Swift:**

```swift
public func addVectors(
    _ items: [(itemID: String, engram: Engram)],
    modelID: String,
    modelVersion: String,
    filedAt: Date
) async throws
```

**Rust:**

```rust
pub fn add_vectors(
    &self,
    items: &[(String, Engram)],
    model_id: &str,
    model_version: &str,
    filed_at_ms: i64,
) -> Result<(), SynapseKitError>;
```

### Resident-array cell (`ResidentArrayCell` / `ResidentCell`)

The lock-guarded owner of the live resident array when a `ResidentArrayStore`
and a `BruteForceIndex` serve the same records (SPEC B-3e). The store is the
only writer and appends under the lock, in place. An index that follows the
cell reads it under the lock (Swift: a value copy for the duration of one
search; Rust: a read guard for the duration of one search), so it scans one
consistent array while appends proceed and holds no second copy of the array's
buffers between searches.

| Swift | Rust |
|---|---|
| `public final class ResidentArrayCell` (`read() -> ResidentVectorArray`, `generation: UInt64`) | `pub struct ResidentCell` (`read()` / `write()` lock guards, `generation() -> u64`, `same_cell`) |
| `ResidentArrayStore.residentCell` (nonisolated `let`) | `ResidentArrayStore::resident_cell(&self) -> &ResidentCell` |
| `BruteForceIndex.follow(_ cell: ResidentArrayCell)` | `BruteForceIndex::follow(&mut self, cell: &ResidentCell)` |
| `BruteForceIndex.currentSnapshot() -> ResidentVectorArray` | `BruteForceIndex::array(&self) -> ArrayView<'_>` (derefs to `ResidentVectorArray`; was `&ResidentVectorArray`) |

`build(from:)` / `build` / `replace_array`, `add` and `remove` end the
following: the index then works on its own array again.

### `VectorStore.addPayload` / `add_payload` (general write path)

Upsert a binary, float32, or int8 typed payload at `(itemID, vectorIndex,
modelID)` (SPEC § 5, B-3/B-3a/I-3/I-4). This is the general write path;
`addVector` is a convenience wrapper for the binary/Engram case and
`writeSpanVectors` (below) is the atomic per-item path for encoder span rows.

Int8 payloads follow the ratified symmetric per-vector policy (SPEC §I-4a,
SubstrateKernel `Int8Vec`) and are table-only: they never enter the resident
Hamming array, a float index or an HNSW graph.

Float32 payloads are written to the table and never enter the resident Hamming
array. When the model's float index is built, the write is mirrored into it.
When an HNSW graph is resident for the model, the write is inserted into that
graph whether or not the float index is built (a replaced vector supersedes its
old node) and the partition is marked dirty for the next `flush()` (SPEC
B-13h). With neither resident, the table row is picked up when the next
`findNearestFloat` / `find_nearest_float` builds the index or loads the graph.

The mirror applies the serving row the table holds at the key once the write
has committed, not the payload the call carried, so the resident lanes follow
the table's commit order: when two writes to one key commit A then B, the key
is served B whichever mirror runs last (SPEC B-13h mirror order, 4.4.0). A
write that leaves a row of another kind at the key leaves nothing of the old
kind serving it: a non-float row drops the model's float index and HNSW graph
with a membership bump, and a non-binary row retires the key's resident binary
slots (SPEC B-13h change of kind, 4.4.0).

Write-behind policy (SPEC B-3a): the in-memory resident array
is updated immediately; the `.vec` sidecar is marked dirty but NOT
rewritten. Call `flush()` at a quiesce point to persist. Crash safety is
preserved by the table-rebuild path (the `vectors` table is the durable
authoritative store; a stale sidecar is rebuilt from it on the next open).
For importing many vectors at once, prefer `addPayloads(_:)` /
`add_payloads` which bounds sidecar writes and index builds to O(batches).

**Swift:**

```swift
public func addPayload(
    itemID: String,
    vectorIndex: UInt32,
    payload: VectorPayload,
    modelID: String,
    modelVersion: String,
    filedAt: Date
) async throws
```

**Rust:**

```rust
pub fn add_payload(
    &self,
    item_id: &str,
    vector_index: u32,
    payload: &VectorPayload,
    model_id: &str,
    model_version: &str,
    filed_at_ms: i64,
) -> Result<(), SynapseKitError>;
```

### `VectorStore.addPayloads(_:)` / `add_payloads` (batch write)

Bulk-upsert N binary or float32 typed payloads in one call: the import and
migration path (SPEC § 5, B-3b).

Int8 payloads in the batch are accepted (SPEC §I-4a) and written table-only,
like float32.

For a batch of N items it performs:
- O(N) row upserts to the `vectors` table (durable authoritative store:
  unavoidable and not the disease).
- Binary lane: ONE tombstone pass, ONE array append pass, ONE sidecar
  write (`ResidentArrayStore.appendBatch` / `append_batch`), and ONE
  rebuild of both `BruteForceIndex` and `MIHIndex` from the final array.
  Cost is O(batches) sidecar writes and O(batches) index builds regardless
  of batch size.
- Float32 lane (SPEC B-13h): each serving-generation float32 row the batch
  leaves at a key is applied to the model's resident exact float index and
  HNSW graph exactly as `addPayload` applies it: a replaced vector supersedes
  its old entry and node, the row at a key is the batch's last input for it,
  the graph's partition is marked dirty for `flush`, and the model's HNSW
  membership epoch is bumped. Nothing is dropped and reloaded. A model with
  neither structure resident builds or loads it on its next `findNearestFloat`.
  The model's float lane (float index and HNSW graph) is dropped, with a
  membership bump, only where the batch leaves a non-float row at a key
  (change of kind, 4.4.0), so no float a row of another kind replaced keeps
  serving it. Lane D keeps one index per modelID (uniform stride per model);
  other models' indices are untouched.
- Change of kind (SPEC B-13h, 4.4.0): the kind the batch leaves at a key is
  its last input's. A binary input is mirrored only where that kind is
  binary, and every other key the batch wrote has its resident binary slots
  retired, so no engram a row of another kind replaced keeps serving it.
- Shadow rows (SPEC B-16a, 4.3.0): a row routed into a model's building
  shadow generation lands in the table only. It touches no resident
  structure of the serving generation: neither lane above drops, appends or
  rebuilds anything for it, and the serving model's live float count and
  HNSW membership epoch stay as they were.
  PATCH (5.3.4): In Rust, a commit observed for a model whose registry the store has not yet read moves that model's HNSW membership epoch whatever the write's generation (for example, a session-staged shadow write after reopen). The bump changes no resident structure; it only advances the SPEC B-13h install guard, so an HNSW rebuild or load of that model whose table read it overtook abandons its install exactly as SPEC B-13h states for a serving write, and what then serves is as SPEC B-13h states. Swift is unchanged.
- Empty batch is a no-op.
Below `hnswThreshold`, search output is identical to N sequential `addPayload`
calls for the same inputs: the total order (distance ASC, vecHash ASC,
itemID ASC) is applied at query time, not insert time (C-10, SPEC § 7).
At or above it, when a persisted HNSW topology is available, every batch row
is a member of the graph the next qualifying query serves, and results are
approximate either way (SPEC B-13h).

When a caller-supplied row store is given, the batch's rows are not mirrored
into the resident state at staging. Their resident effect is installed from
PersistenceKit's change notifications, delivered after the outermost commit, so
a rolled-back transaction installs nothing. Each committed serving float32 row
is installed into the model's resident float lanes as above; the lane is dropped
only on a change of kind. The bare call (no row store) keeps
the resident effects listed above. Behavioral contract: SPEC B-3f and B-3a.

When the supplied rows are this store's shadow mutation session rows, the session
route instead reads the generation from those rows and logs commit-only resident
and accounting effects (SPEC B-16e). It mints a fresh UUIDv4 per write;
disjointness from pending entries relies on that assumption. The session gate
runs before validation or an empty-batch shortcut. A gate refusal is
`invalidPayload` / `InvalidPayload`; normal payload validation and storage errors
also apply.

**Swift:**

```swift
/// `rowStore`: a transaction block's `txn.rowStore` when the batch is part of
/// a caller's block (PERSISTENCEKIT_SPEC B-2a); nil = this store's own.
public func addPayloads(_ batch: [VectorPayloadInput], into rowStore: (any RowStore)? = nil) async throws
```

**Rust:**

```rust
pub fn add_payloads(&self, batch: &[VectorPayloadInput]) -> Result<(), SynapseKitError>;
/// `add_payloads` with the table rows written through a transaction block's
/// row store (PERSISTENCEKIT_SPEC B-2a).
pub fn add_payloads_into(&self, batch: &[VectorPayloadInput], rows: &Arc<dyn RowStore>) -> Result<(), SynapseKitError>;
```

### `VectorStore.replaceModelVectors(modelID:_:)` / `replace_model_vectors` (bulk re-embed path)

Replace the ENTIRE vector set for a model in one atomic operation: the bulk
re-embed path (distinct from `addPayloads` / `add_payloads`). Performs:
- A bulk-delete of all rows for `modelID` followed by plain-INSERT of the
  replacement batch in ONE transaction (one fsync; INSERT skips the per-row
  existence SELECT because after the bulk delete nothing conflicts).
- ONE resident binary index rebuild from the table after the transaction commits
  (O(N): avoids the O(N²) cost of N individual `addPayload` removes and adds).

Int8 payloads are accepted (SPEC § I-4a) and written table-only.
Any in-flight deferred-index window is flushed before the table write.
Behavioral contract: SPEC B-3d.

**Swift:**

```swift
public func replaceModelVectors(modelID: String, _ batch: [VectorPayloadInput]) async throws
```

**Rust:**

```rust
pub fn replace_model_vectors(
    &self,
    model_id: &str,
    batch: &[VectorPayloadInput],
) -> Result<(), SynapseKitError>;
```

### `VectorStore.flush()` / `flush` (sidecar quiesce)

Flush any pending write-behind sidecar mutation to disk (SPEC § 5,
B-3c). The single `addPayload` binary path is write-behind:
it mutates the in-memory resident array and marks the sidecar dirty
without writing. Callers persist the sidecar by calling `flush()` at a
quiesce point (e.g. end of an import loop, before process exit, on a
periodic checkpoint). Writes no sidecar when:
- there is no sidecar (memory-only store), OR
- `isDirty` is false (the in-memory array already matches the file), OR
- the last write was via `addPayloads` (which writes the sidecar eagerly).
Crash safety does not depend on `flush()`: the `vectors` table is the
durable source; the sidecar is rebuilt on the next open if it is stale.

In Swift, `flush()` waits for the store's publication turn, so a call
made while a publish, delete, warm load or recovery is in flight returns
only after it ends, and writes the sidecar of the store the handle then
serves (SPEC B-3c). Rust holds the store lock for the write, with the
same result.

**Swift:**

```swift
public func flush() async throws
```

**Rust:**

```rust
pub fn flush(&self) -> Result<(), SynapseKitError>;
```

### `VectorStore.beginDeferredIndex()` / `begin_deferred_index` (deferred-index window open)

Opens a deferred-index window. While active, `addPayload` / `add_payload` and
`addPayloads` / `add_payloads` calls append to the durable table and the
resident array store as normal, but defer the MIH + brute-force index rebuild.
A bulk import wrapped in `beginDeferredIndex` + `publishResidentIndex` pays ONE
index rebuild regardless of batch count: O(N) instead of O(N²). Idempotent:
re-entering an already-active window is a no-op (existing live-key seed preserved).

Works with or without a sidecar: with a sidecar, deferred writes stage into the
resident array store in place (`ResidentArrayStore.appendBatchDeferred(records:)`
/ `append_batch_deferred(records)`, no sidecar write) and `publishResidentIndex`
flushes the sidecar once, hands the store's snapshot to the brute-force index
(Rust `BruteForceIndex::replace_array(array)`) and adds the window's records to
the MIH index; without one (memory-only path), records accumulate in a
deferred-pending buffer and are merged in one pass at `publishResidentIndex`.
The live-key map the window seeds is kept across windows and dropped by any
write outside a window. `ResidentVectorArray.buildPartitions(keys:)` / the Rust
`ResidentVectorArray::build_partitions` is the reference the incremental
run-table updates (`extendPartitions` / `extend_partitions`, SPEC B-6a) must
equal; `snapshotForTesting()` / `resident_snapshot_for_testing()`
expose the resident array to tests that pin that.

**Swift:**

```swift
public func beginDeferredIndex() async throws
```

**Rust:**

```rust
pub fn begin_deferred_index(&self) -> Result<(), SynapseKitError>;
```

### `VectorStore.publishResidentIndex()` / `publish_resident_index` (deferred-index window close)

Ends the deferred-index window opened by `beginDeferredIndex` /
`begin_deferred_index`. A healthy window publishes the resident MIH + brute-force
index once from the final accumulated snapshot. When nothing was deferred since
the window opened, no publication is owed and no queued notification needs
installing, the rebuild is a no-op and the window mode is cleared. Recovery
rebuilds from storage and retries if the locally observed revision moves (SPEC
B-3a). Called by the corpus ingest drain when a burst completes.

Outcome (SPEC B-3a, 5.1.0): the call returns success only after the rebuilt
resident state is installed, and only then clears the publication-owed mark. A
publication that fails after it took the window leaves the handle owed. While it
is owed, the call never returns early on an empty window: the next call rebuilds
the resident state from the committed `vectors` rows before it returns. A failure
of that rebuild, or of its install, leaves the mark set and throws the
`SynapseKitError` it raised. Success acknowledges that one snapshot only. Commits
made after the snapshot are not acknowledged by the call; they reach the resident
state through their own commit notifications.

Calling `publishResidentIndex` / `publish_resident_index` inside a storage
transaction the caller holds open is a documented caller error (SPEC B-3a,
R-315). SynapseKit does not detect the call and does not defer it. Only a publish
that rebuilds from storage opens a transaction of its own, so the outcomes below
apply to that rebuild. Each outcome is the backend's, as the source stands:

- **Swift, SQLite backend:** the rebuild's transaction is refused with the
  backend's `transactionConflict` error. The publish throws
  `SynapseKitError.storeUnavailable`, whose message is `resident publication
  failed: ` followed by that backend error's description. The rebuild installs
  nothing and the publication owed mark is kept.
- **Swift, InMemory backend:** the owning task's nested transaction is admitted,
  so the rebuild reads the live state, uncommitted rows included. The call returns
  success, and the installed state can hold rows the caller later rolls back. The
  rollback delivers no notification, so those rows stay resident until a later
  rebuild reads the committed rows.
- **Rust, SQLite backend:** the rebuild runs as a nested savepoint on the caller's
  connection and reads its uncommitted rows. The call returns success, with the
  same consequence as the Swift InMemory backend.
- **Rust, InMemory backend:** the owning thread re-enters its own transaction, so
  the rebuild reads the uncommitted live state. The call returns success, with the
  same consequence.
- **PostgreSQL backend, Swift and Rust:** the rebuild takes its own pooled
  connection and reads a committed snapshot, so it does not see the caller's
  uncommitted rows. Its completion depends on checking out that connection. No
  completion or blocking outcome is promised for it.

On the backends that nest the rebuild (Swift InMemory, Rust SQLite, Rust
InMemory), the committed-rows guarantee above does not hold for this call. A
caller publishes after its transaction has ended.

**Swift:**

```swift
public func publishResidentIndex() async throws
```

**Rust:**

```rust
pub fn publish_resident_index(&self) -> Result<(), SynapseKitError>;
```

### `VectorStore.getVector` / `get_vector` (binary convenience)

Point read of the Engram stored under `(itemID, vectorIndex=0, modelID)`
at the model's serving generation, or `nil` / `None` when no row exists
there. Does not fall back to another model (SPEC § 5, B-4).

**Swift:**

```swift
public func getVector(itemID: String, modelID: String) async throws -> Engram?
```

**Rust:**

```rust
pub fn get_vector(&self, item_id: &str, model_id: &str)
    -> Result<Option<Engram>, SynapseKitError>;
```

### `VectorStore.getPayload` / `get_payload` (general read path)

Point read of the `VectorPayload` stored under `(itemID, vectorIndex,
modelID)` at the model's serving generation, or `nil` / `None` when no row
exists there (SPEC § 5, B-4).

**Swift:**

```swift
public func getPayload(
    itemID: String,
    vectorIndex: UInt32,
    modelID: String
) async throws -> VectorPayload?
```

**Rust:**

```rust
pub fn get_payload(
    &self,
    item_id: &str,
    vector_index: u32,
    model_id: &str,
) -> Result<Option<VectorPayload>, SynapseKitError>;
```

### `VectorStore.vectors(forItemIDs:modelID:vectorIndex:)` / `vectors_for_item_ids` (batched read)

The payload `getPayload` returns, for every id in `itemIDs`, at the
serving generation, keyed by id; one statement per 900 ids. Ids with no
row and undecodable rows are absent; the result is independent of the
order and multiplicity of the ids (SPEC § 5, B-4a). Swift rejects a
negative `vectorIndex` with `SynapseKitError.invalidPayload`.

**Swift:**

```swift
public func vectors(
    forItemIDs itemIDs: [String],
    modelID: String,
    vectorIndex: Int
) async throws -> [String: VectorPayload]
```

**Rust:**

```rust
pub fn vectors_for_item_ids(
    &self,
    item_ids: &[String],
    model_id: &str,
    vector_index: usize,
) -> Result<HashMap<String, VectorPayload>, SynapseKitError>;
```

### `VectorStore.vectors(forItemID:)` / `vectors_for_item`

The item's rows at each model's serving generation (one per distinct
`(vectorIndex, modelID)` pair there), ordered by `filed_at` ascending. A
row of a superseded generation or a building shadow is never returned
(SPEC § 5, B-5).

**Swift:**

```swift
public func vectors(forItemID itemID: String) async throws -> [StoredVector]
```

**Rust:**

```rust
pub fn vectors_for_item(&self, item_id: &str)
    -> Result<Vec<StoredVector>, SynapseKitError>;
```

### `VectorStore.vectorPositions(itemIDs:in:)` / `vector_positions` and `VectorStore.vectorKeys(modelID:vectorIndex:modelVersion:in:)` / `vector_keys` (any-generation exact-key reads)

Any-generation exact-key reads (SPEC § 5, B-5b): the `VectorExactKey` of
every matching `vectors` row at every generation, read only through the
caller's `rows`. They take no shadow admission permit and are not refused
while a shadow mutation transaction is open. Errors: `decodingFailure` /
`DecodingFailure` for a matched row that cannot be decoded (`vectorPositions`:
a `model_id` missing or not text, or a `vector_index` missing, not an
integer, or outside 0 to 4294967295; `vectorKeys`: a `vector_index` that is
not an integer or (Swift only) outside 0 to 4294967295); a row the read's
predicate does not match is not returned and is not an error. A `vectorKeys`
/ `vector_keys` matched row whose `item_id` is missing or not text is skipped,
not an error; `vectorPositions` still fails on every matched row it cannot
decode. Swift `vectorKeys` throws `invalidPayload` for a negative
`vectorIndex`. Swift rethrows storage errors unchanged and Rust returns
`StoreUnavailable`, as each port's other reads do.

**Swift:**

```swift
public func vectorPositions(itemIDs: [String], in rows: any RowStore) async throws -> Set<VectorExactKey>

public func vectorKeys(
    modelID: String,
    vectorIndex: Int,
    modelVersion: String,
    in rows: any RowStore
) async throws -> Set<VectorExactKey>
```

**Rust:**

```rust
pub fn vector_positions(
    &self,
    item_ids: &[String],
    rows: &dyn persistence_kit::RowStore,
) -> Result<BTreeSet<VectorExactKey>, SynapseKitError>;

pub fn vector_keys(
    &self,
    model_id: &str,
    vector_index: u32,
    model_version: &str,
    rows: &dyn persistence_kit::RowStore,
) -> Result<BTreeSet<VectorExactKey>, SynapseKitError>;
```

### `VectorStore.deleteUndecodableVectors(itemIDs:in:)` / `delete_undecodable_vectors` (undecodable rows of given items)

Deletes every `vectors` row of the given item ids, at every generation, that
has no decodable exact key: a `model_id` missing or not text, or a
`vector_index` missing, not an integer, or outside 0 to 4294967295 (SPEC
B-5c). It writes only through the caller's `rows`, inside the caller's
transaction, and returns the number of rows deleted. An empty id list returns
0 without reading. A row with a decodable key is never touched; no serving
read returns an undecodable row, so the delete changes no read result. A
caller that removes or erases an item calls it before `vectorPositions`,
which keeps its refusal. Swift rethrows storage errors unchanged and Rust
returns `StoreUnavailable`. Status: not yet built.

```swift
public func deleteUndecodableVectors(itemIDs: [String], in rows: any RowStore) async throws -> Int
```

```rust
pub fn delete_undecodable_vectors(
    &self,
    item_ids: &[String],
    rows: &dyn persistence_kit::RowStore,
) -> Result<usize, SynapseKitError>;
```

### `VectorStore.hasServingVectors(modelID:)` / `has_serving_vectors` (serving-generation presence)

Answers whether at least one `vectors` row of the model exists at the model's
serving generation (SPEC B-5d). Rows of a building shadow or of a superseded
generation do not count. It reads under the rules of B-4a and B-5, and B-16a
applies. Status: not yet built.

```swift
public func hasServingVectors(modelID: String) async throws -> Bool
```

```rust
pub fn has_serving_vectors(&self, model_id: &str) -> Result<bool, SynapseKitError>;
```

### `VectorStore.findNearest` / `find_nearest`

k-nearest by Hamming distance over binary rows tagged with the given
model, via the resident DenseIndex (BruteForceIndex below
`mihThreshold`, MIHIndex at/above it: both exact). Sorted by the
universal tie-break: distance ascending, then vecHash (FNV-1a 64 over
the stored payload bytes) ascending, then item id ascending
(SPEC 1.9.0 § 5, B-6/B-10; I-2).

Each match carries the generation of the rows the serving index was built from,
including during an open publish flip (SPEC B-3a).

**Swift:**

```swift
public func findNearest(
    probe: Engram, modelID: String, limit: Int,
    metric: DenseMetric = .binary(.hamming)
) async throws -> [VectorMatch]
```

**Rust:**

```rust
pub fn find_nearest(&self, probe: &Engram, model_id: &str, k: usize)
    -> Result<Vec<VectorMatch>, SynapseKitError>;            // Hamming
pub fn find_nearest_with_metric(&self, probe: &Engram, model_id: &str, k: usize,
                                metric: DenseMetric)
    -> Result<Vec<VectorMatch>, SynapseKitError>;
```

The Swift `metric` parameter defaults to Hamming; Rust spells the metric
form as a second method. Same contract, name/shape difference only. A
Jaccard request always serves from the brute-force index in both ports (the
MIH band structure is Hamming-specific).

### `VectorStore.findNearestFloat` / `find_nearest_float`

k-nearest over the float32 (Lane D) vectors by the selected metric (cosine by
default in Swift), using the in-house `FloatBruteForceIndex` (no external engine; SPEC § 4). The float
index is built lazily on first call from the
float32 rows in the `vectors` table and updated incrementally on float
writes. The scan is restricted to `modelID`'s partition (I-4). Cosine is
scale-invariant, so it ranks an answer above a near-duplicate of the
question: the case the SimHash-Hamming lane cannot serve. Results are
sorted (distance ASC, vecHash ASC, item id ASC). `VectorMatch.distance` is the
selected distance ×10_000 (the same integer scale both ports use, so the
cross-language rank-identity fixtures compare like-for-like). The float
lane is reproducible-within-config, NOT four-way bit-identical (arch spec
§6). Empty when `limit ≤ 0`, the probe is empty, or no float rows exist.

**Swift:**

```swift
public func findNearestFloat(probe: [Float], modelID: String, limit: Int, metric: FloatMetric = .cosine) async throws -> [VectorMatch]
```

**Rust:**

```rust
pub fn find_nearest_float(&self, probe: &[f32], model_id: &str, k: usize, metric: FloatMetric)
    -> Result<Vec<VectorMatch>, SynapseKitError>;
```

`metric` selects the float distance (`cosine`, `l2`, `dot`). The exact index and
the table scan score the requested metric. When no resident float index answers
(`.diskBacked` residency, an admission refusal, no resident rows, a publish flip
in flight) the query runs the paged table scan (SPEC B-13i): it reads the
model's serving-generation rows in `item_id` keyset pages, scores each row from
its payload bytes with no per-row vector decode, and returns the list the
resident index returns on the same rows, ties included. It throws
`storeUnavailable` / `StoreUnavailable` when the model's serving generation
keeps changing for three attempts of the scan. The HNSW graph is cosine-built and
answers cosine requests only: an L2 or dot request at or above `hnswThreshold`
takes the exact index (SPEC B-13d), so the metric means the same thing at every
row count. After a persisted-topology load, the graph the query serves holds
every serving-generation float row of the model read by that load (SPEC B-13h).

Each match carries the generation of the rows that answered. At use, the
resident lane's stamp is checked against the store's selection (SPEC B-13h).

### Admitted exact nearest-float overload (SPEC B-13c)

```swift
public func findNearestFloat(
    probe: [Float], modelID: String, limit: Int, metric: FloatMetric = .cosine,
    acceptingItemID: @escaping @Sendable (String) -> Bool
) async throws -> [VectorMatch]
```

```rust
pub fn find_nearest_float_accepting(
    &self, probe: &[f32], model_id: &str, k: usize, metric: FloatMetric,
    accepting_item_id: &dyn Fn(&str) -> bool,
) -> Result<Vec<VectorMatch>, SynapseKitError>;
```

This additive public pair performs an exact serving-generation FP32 scan (the
paged table scan of SPEC B-13i) with item admission before scoring/top-k. It does not filter an unscoped top-k or
change existing nearest/farthest APIs. The predicate takes the stored item key;
callers own canonical source mapping and eligibility. Returned `VectorMatch`
values carry the selected model, serving generation and the existing scaled
metric distance. Equal distances use ascending `vecHash`, then item ID, including
at the bounded top-k cutoff. Swift closure Sendability/actor isolation and Rust's synchronous
predicate are sanctioned port-native differences.


### `VectorStore.findFarthestFloat` / `find_farthest_float`

k-FARTHEST over the float32 (Lane D) vectors under the selected metric,
cosine by default in Swift: largest distance first (anti-similarity retrieval).
It uses the same lazy per-model index build, `modelID` partition scope (I-4),
and `VectorMatch` ×10_000 quantisation as `findNearestFloat`. The exact index
uses `FloatBruteForceIndex.searchFarthest` / `FloatBruteForceIndex::search_farthest`;
the table scan also scores the selected metric. It is not a negated nearest-list:
the farthest rows need not be in the nearest top-K. Equal distances sort by
vecHash ascending, then item ID ascending, as for nearest. The
ranking direction is named by the `SearchDirection` enum
(`.nearest`/`.farthest` / `Nearest`/`Farthest`). Reproducible-within-config,
NOT four-way bit-identical (arch spec §6). Empty when `limit ≤ 0`, the probe is
empty, or no float rows exist.

Each match carries the generation of the rows that answered. At use, the
resident lane's stamp is checked against the store's selection (SPEC B-13h).

**Swift:**

```swift
public enum SearchDirection: String, Sendable, Equatable { case nearest, farthest }

public func findFarthestFloat(probe: [Float], modelID: String, limit: Int, metric: FloatMetric = .cosine) async throws -> [VectorMatch]

// On the engine seam (FloatBruteForceIndex):
public func searchFarthest(probe: VectorPayload, metric: DenseMetric, k: Int, filter: MetadataFilter?) async throws -> [DenseHit]
```

**Rust:**

```rust
pub enum SearchDirection { Nearest, Farthest }

pub fn find_farthest_float(&self, probe: &[f32], model_id: &str, k: usize, metric: FloatMetric)
    -> Result<Vec<VectorMatch>, SynapseKitError>;

// On the engine seam (FloatBruteForceIndex):
pub fn search_farthest(&self, probe: &VectorPayload, metric: DenseMetric, k: usize, filter: Option<&MetadataFilter>)
    -> Result<Vec<DenseHit>, SynapseKitError>;
```

### `VectorStore.findByKeyword` / `find_by_keyword`

Coarse substring pre-filter over `item_id`; returns distinct item ids up
to `limit`, ascending (SPEC § 5, B-7). The query matches literally: `%`,
`_` and `\` in it are ordinary characters, not LIKE wildcards or escapes. `limit` counts DISTINCT item ids:
the table holds many rows per item (binary + float per model slot), so
the query pages internally until `limit` ids are collected or the table
is exhausted; a row-scoped limit silently shrank sweep windows ~10× on
production ensembles.

**Swift:**

```swift
public func findByKeyword(_ query: String, limit: Int) async throws -> [String]
```

**Rust:**

```rust
pub fn find_by_keyword(&self, query: &str, limit: usize)
    -> Result<Vec<String>, SynapseKitError>;
```

### `VectorStore.recentItemIDs` / `recent_item_ids`

The most recently filed DISTINCT item ids, newest first (filed_at
descending, item_id ascending tiebreak; same distinct-id paging as
`findByKeyword`). The probe-enumeration surface for bounded sweep
consumers (the contradiction hunter's probe sample and
VectorSimilaritySignal's per-fire sample) so a bounded window always
contains the latest captures instead of a static UUID-ordered slice.

**Swift:**

```swift
public func recentItemIDs(limit: Int) async throws -> [String]
```

**Rust:**

```rust
pub fn recent_item_ids(&self, limit: usize)
    -> Result<Vec<String>, SynapseKitError>;
```

### `VectorStore.deleteVector` / `delete_vector`

Idempotent delete of the binary row at `(itemID, vectorIndex=0, modelID)`
(SPEC § 5, B-8).

**Swift:**

```swift
public func deleteVector(itemID: String, modelID: String) async throws
```

**Rust:**

```rust
pub fn delete_vector(&self, item_id: &str, model_id: &str)
    -> Result<(), SynapseKitError>;
```

### `VectorStore.deleteAllVectors` / `delete_all_vectors`

Delete all rows for `(itemID, modelID)` regardless of `vector_index`.
Used for multi-vector items where every token vector must be removed
(SPEC § 5, B-8).

**Swift:**

```swift
public func deleteAllVectors(itemID: String, modelID: String) async throws
```

**Rust:**

```rust
pub fn delete_all_vectors(&self, item_id: &str, model_id: &str)
    -> Result<(), SynapseKitError>;
```

### `VectorExactKey` and `VectorStore.deleteVectors(keys:)` / `delete_vectors` (exact-key batch delete)

`VectorExactKey` names one logical row position in `vectors`: the
`(item_id, vector_index, model_id)` triple, without `model_version`, so a
delete clears every version stored at that position. Swift orders keys by
`(modelID, itemID, vectorIndex)` for stable iteration.

```swift
public struct VectorExactKey: Sendable, Hashable, Comparable {
    public let itemID: String
    public let vectorIndex: Int
    public let modelID: String
    public init(itemID: String, vectorIndex: Int, modelID: String)
}
```

```rust
pub struct VectorExactKey { pub item_id: String, pub vector_index: u32, pub model_id: String }
impl VectorExactKey {
    pub fn new(item_id: impl Into<String>, vector_index: u32, model_id: impl Into<String>) -> Self;
}
```

`deleteVectors(keys:)` deletes exactly the rows the keys name, every
`model_version` and generation at each position, and never touches a row it
does not name.
An empty list is a no-op. Any in-flight deferred-index window is published
first; the durable deletes run in one transaction, the resident binary index
is updated in one pass, and float-lane indices are invalidated only for the
model IDs the keys touch.

```swift
public func deleteVectors(keys: [VectorExactKey]) async throws
```

```rust
pub fn delete_vectors(&self, keys: &[VectorExactKey]) -> Result<(), SynapseKitError>;
```

### `VectorStore.reconcileModelVectors(modelID:expected:)` / `reconcile_model_vectors` (scoped partition rebuild)

Reconciles one model's partition at one generation against an explicit
expected set: every input is upserted at that generation, every row of
`modelID` at that generation whose `(itemID, vectorIndex)` is not named is
deleted, and rows of other models are never read or touched. Rows of `modelID`
at any other generation are never deleted, in either port. Returns the deleted
and upserted counts. An input whose model ID differs from `modelID` throws
`invalidPayload` / `InvalidPayload`.

The generation differs between the ports, an open port-parity defect:

- Swift (`VectorStore/VectorStore+ReconcileModelVectors.swift:31`, `reconcileModelVectors`) uses the write
  generation: the model's `building` shadow generation when one is open,
  otherwise the serving generation. During an open shadow build it reconciles
  the shadow and leaves the serving rows alone.
- Rust (`vector_store/reconcile_model_vectors.rs:19`, `reconcile_model_vectors`) always uses the serving
  generation, for the enumeration, the stale-row delete and the upsert. During
  an open shadow build it reconciles the serving rows and leaves the shadow
  alone.

Outside an open shadow build both ports address the serving generation and
agree. Which generation is the contract is unruled; this entry states both
until the ports are brought together.

```swift
@discardableResult
public func reconcileModelVectors(
    modelID: String, expected: [VectorPayloadInput]
) async throws -> (removed: Int, upserted: Int)
```

```rust
pub fn reconcile_model_vectors(&self, model_id: &str, expected: &[VectorPayloadInput])
    -> Result<(usize, usize), SynapseKitError>;   // (removed, upserted)
```

### `VectorStore.destroyAllVectors` / `destroy_all_vectors`

Deletes all rows from the `vectors` table. This is a standalone administrative
operation available only when the caller owns every row in the store. GLK must
not call it for cleanup, expunge, rebuild, or migration because unrelated lanes
may share the table; GLK uses item/lane/model-scoped deletion. The one exception
is GeniusLocusKit's `destroy()`: it is the one composed caller allowed to call
this method, because retiring the estate proves exclusive ownership of its
vector store (R-239). After this call the backing schema remains intact but
contains no vector data.

**Swift:**

```swift
public func destroyAllVectors() async throws
```

**Rust:**

```rust
pub fn destroy_all_vectors(&self) -> Result<(), SynapseKitError>;
```

### Shadow mutation transaction and participants

The boundary runs a serializable transaction and supplies session rows to its
body (SPEC B-16e). The caller must not call it inside its own transaction on the
same Storage. If it does, Swift SQLite refuses with `storeUnavailable` and does
not invoke the body. Swift InMemory and Rust SQLite and InMemory nest; resident
effects run at savepoint release and can outlive an outer rollback. PostgreSQL
uses another pooled connection and commits independently if acquired; pool
timeout or failure gives `storeUnavailable` / `StoreUnavailable`.

```swift
/// Run shadow mutations and caller writes in one transaction.
public func withShadowMutationTransaction<T: Sendable>(
    _ body: @Sendable (any RowStore) async throws -> T
) async throws -> T
```

```rust
/// Run shadow mutations and caller writes in one transaction.
pub fn with_shadow_mutation_transaction<T, E>(
    &self,
    body: impl FnOnce(&Arc<dyn RowStore>) -> Result<T, E>,
    owner_error: impl FnOnce(SynapseKitError) -> E,
) -> Result<T, E>;
```

Body errors propagate unchanged. Rust maps boundary errors through `owner_error`;
Swift reports storage boundary failures as `storeUnavailable`. Admission is
non-waiting per Storage identity. Ordinary operations refuse while the boundary
is open (the B-5b any-generation reads are exempt: they read only the caller's
RowStore and take no permit) with `storeUnavailable("vector store is inside a shadow mutation transaction")`
/ `StoreUnavailable`, which callers recognise with `isShadowMutationBusy` /
`is_shadow_mutation_busy` (§ 4); a boundary is refused while an ordinary operation is in
flight. Swift refuses value-type Storage with `storeUnavailable("shadow mutation
transaction needs a reference-type Storage")`.

Session rows are valid only during the body. Swift accepts an inherited child
task, including `async let`, a task group or `Task {}`, but refuses a detached
task. Rust refuses another thread. Closed rows return
`StorageError.transactionEnded` / `TransactionEnded`; wrong context or overlap
returns `transactionConflict` / `TransactionConflict`. Participant gate refusals
surface as `invalidPayload` / `InvalidPayload` with the same detail. Non-session
or foreign session rows are refused by the new participants.

Direct writes to `vectors`, `vector_generations`, `hnsw_graph` and
`vector_rep_claims`, matching names without ASCII case, return
`transactionConflict` with detail `write to SynapseKit table <t> outside a participant`.
Other table reads and writes pass the gate. PostgreSQL quotes identifiers, so a
caller table named `VECTORS` can be distinct but is refused nonetheless; write
such a table outside the session. A past `asOf` coordinate returns
`featureGated(asOfQuery)` / `FeatureGated { feature: "asOfQuery" }` without I/O
or gate entry. Nil or present delegates to the gated query; Rust inherits
PersistenceKit's defaults.

Only gate refusals poison the session. A poisoned boundary rolls back with
`invalidPayload("shadow mutation transaction rolled back: a session operation was refused")`
/ `InvalidPayload`. A participant validation error does not poison it. If an
operation is still running when the body returns, the boundary drains it and
rolls back with `invalidPayload("shadow mutation transaction rolled back: a session operation was still running when the body returned")`.
A body error takes precedence. PersistenceKit sets no PostgreSQL
`statement_timeout`: a caller-created cross-transaction lock cycle can wait
indefinitely unless the caller configures an external timeout or cancellation.

After a successful registry publish, call `publishResidentIndex()` /
`publish_resident_index()`, then `rebuildHNSWIndex(for:)` / `rebuild_hnsw_index`
for each published model, both outside any transaction. Until a rebuild applies,
the exact float index answers.

```swift
/// Allocate building shadows through the session rows.
@discardableResult
public func beginShadowGeneration(modelIDs: [String], into rows: any RowStore) async throws -> [String: Int64]
/// Flip building registry rows and delete retired graph rows in the transaction.
public func publishShadowRegistry(modelIDs: [String], into rows: any RowStore) async throws
/// Delete only the expected building generation, never serving rows.
@discardableResult
public func clearOwnedShadowGeneration(
    modelID: String, expectedGeneration: Int64, into rows: any RowStore
) async throws -> Int
/// Abandon building shadows through the session rows, retaining their numbers.
@discardableResult
public func abandonShadowGeneration(modelIDs: [String], into rows: any RowStore) async throws -> [String: Int]
```

```rust
/// Allocate building shadows through this store's open session rows.
pub fn begin_shadow_generation_into(
    &self, model_ids: &[&str], rows: &Arc<dyn RowStore>,
) -> Result<HashMap<String, i64>, SynapseKitError>;
/// Flip building registry rows and delete retired graphs in the session.
pub fn publish_shadow_registry_into(
    &self, model_ids: &[&str], rows: &Arc<dyn RowStore>,
) -> Result<(), SynapseKitError>;
/// Delete only the expected, non-serving building generation.
pub fn clear_owned_shadow_generation_into(
    &self, model_id: &str, expected_generation: i64, rows: &Arc<dyn RowStore>,
) -> Result<usize, SynapseKitError>;
/// Abandon building shadows, retaining their numbers against reissue.
pub fn abandon_shadow_generation_into(
    &self, model_ids: &[&str], rows: &Arc<dyn RowStore>,
) -> Result<HashMap<String, usize>, SynapseKitError>;
```

Begin allocates above the serving and retained shadow numbers, deleting stale
non-serving building rows. Publish skips models without a building shadow.
Abandon skips a non-building or serving shadow. Owned clear leaves the registry
and cumulative bytes unchanged and returns the count of deleted vector rows.
It refuses stale ownership with `invalidPayload("expected generation is not the owned building shadow")`
/ `InvalidPayload`; this validation failure does not poison the session. Owned
clear inherits S-288's limitation (S-293), including an estate open under an old
build and a new build at the same time. Swift participants propagate an
underlying row-store error unchanged. Rust maps a `StorageError` to
`SynapseKitError::StoreUnavailable` with the error's string.

### `VectorStore.beginShadowGeneration(modelIDs:)` / `begin_shadow_generation` (both ports)

Opens a shadow generation for the given model IDs. Each model's shadow generation
is strictly greater than its current serving generation and any prior shadow, so
no generation number is reissued. Returns a map from modelID to the allocated
shadow generation number. Calling again on a model that already has a `building`
shadow abandons that shadow first (its `vectors` and `hnsw_graph` rows are
deleted), then allocates a new shadow beyond it.

Writes to a model after calling this method (via `addPayload`, `addPayloads`, or
`replaceModelVectors`) are tagged with the shadow generation and do NOT update any
resident structure. Serving queries continue from the old generation.

**Swift:**

```swift
@discardableResult
public func beginShadowGeneration(modelIDs: [String]) async throws -> [String: Int64]
```

**Rust:**

```rust
pub fn begin_shadow_generation(&self, model_ids: &[&str])
    -> Result<HashMap<String, i64>, SynapseKitError>;
```

---

### `VectorStore.publishShadowGeneration(modelIDs:)` / `publish_shadow_generation` (both ports)

Atomically publishes the shadow generation for the named model IDs. ONE storage
transaction flips `serving_generation = shadow_generation` for all named models and
sets `shadow_state = "pending-reclaim"`. A reader sees either the old set or the new
set, never a partial flip.

After the flip commits: drops stale HNSW graph rows for retired generations, rebuilds
resident float/HNSW structures from the new serving rows, and stamps the new HNSW graph
with the new serving generation.

Swap retry (SPEC B-13h, 4.5.0, both ports, K-351, R-254): when the install guard
abandons a model's HNSW rebuild, because a serving write, delete or invalidation of the
model or another publish's flip landed between the rebuild's table read and its install,
the publish retries it, three attempts in all. Each attempt takes a fresh flip epoch and
membership stamp before its table read; the first attempt that is not abandoned ends the
model's retry, so a swap no write overtakes makes one attempt. When all three abandon,
the call returns normally having installed and persisted no graph for the model; the
exact index answers its queries, and a later standalone `rebuildHNSWIndex(for:)` /
`rebuild_hnsw_index` or the model's next swap may still build one. An attempt's error
ends the call with that error and is not retried. The retry runs inside this call; no
query rebuilds a graph. No signature change.

A crash between the flip commit and the resident rebuild leaves a generation-mismatched
graph that is treated as absent (exact scan serves correctly until the graph is rebuilt).

**Swift:**

```swift
public func publishShadowGeneration(modelIDs: [String]) async throws
```

**Rust:**

```rust
pub fn publish_shadow_generation(&self, model_ids: &[&str]) -> Result<(), SynapseKitError>;
```

---

### `VectorStore.abandonShadowGeneration(modelIDs:)` / `abandon_shadow_generation` (both ports)

Aborts each named model's `building` shadow. Deletes the model's `vectors` and
`hnsw_graph` rows at the shadow generation (serving-generation rows are never
deleted), leaves `serving_generation` unchanged, records the abandoned number in
`shadow_generation` with `shadow_state = 'abandoned'`, and drops the model's
in-memory shadow bookkeeping. The registry retains the number for subsequent
allocation, including across reopen (SPEC B-16d, S-288). A model with no `building` shadow is skipped, so a second call
deletes nothing. Returns a map from model ID to the `vectors` rows deleted; in
both ports a model with zero deleted rows, including a skipped model, is left
out of the map rather than mapped to 0.

**Swift:**

```swift
@discardableResult
public func abandonShadowGeneration(modelIDs: [String]) async throws -> [String: Int]
```

**Rust:**

```rust
pub fn abandon_shadow_generation(&self, model_ids: &[&str])
    -> Result<HashMap<String, usize>, SynapseKitError>;
```

---

### `VectorStore.reclaimSupersededGenerations(batchLimit:)` (Swift) / `reclaim_superseded_generations(batch_limit)` (Rust)

Idempotent, resumable reclaim of superseded generation rows. Deletes `vectors` rows
whose generation is neither the model's current `serving_generation` nor its
`building` shadow generation. A shadow the registry records as `building` is
active whichever process began it, so a build begun before a reopen keeps its rows
and its registry row; only publish or an explicit abandon ends it (SPEC B-16d).

**`batchLimit: nil` (Swift) / `batch_limit: None` (Rust): unbounded pass (production BETA path):**
Deletes all superseded rows for each model, then deletes `hnsw_graph` rows at any
generation other than serving and the building shadow, and clears
`shadow_state = "pending-reclaim"` from the registry. Calling twice in a row
after a full pass is a no-op on the second call (zero deletions) and does not corrupt
query results.

**`batchLimit: Int` (Swift) / `batch_limit: Some(n)` (Rust): bounded pass (Gate 4 / incremental path):**
Deletes at most `n` superseded rows per model using a SELECT-then-DELETE WHERE IN
pattern (SQLite's `DELETE…LIMIT` requires `SQLITE_ENABLE_UPDATE_DELETE_LIMIT`, absent in
PersistenceKit-bundled SQLite). When bounded, the registry state is NOT cleared: the
operation is explicitly partial so a subsequent unbounded pass can finish the job.

**Swift:**

```swift
@discardableResult
public func reclaimSupersededGenerations(batchLimit: Int? = nil) async throws -> [String: Int]
```

**Rust:**

```rust
pub fn reclaim_superseded_generations(
    &self,
    batch_limit: Option<usize>,
) -> Result<HashMap<String, usize>, SynapseKitError>
```

The return value is a map from modelID to the number of `vectors` rows deleted in this pass.

---

### `VectorStore.buildingShadowGenerations()` / `building_shadow_generations` (both ports)

Returns every model whose `vector_generations` registry row records a `building`
shadow, mapped to that shadow generation; empty when none is building. Reads the
registry table, not the in-memory caches, so a build begun by a process that has
since stopped is listed after a reopen. The re-embed job that owns a build
(CorpusKit's `CorpusContentEngine` reindex and the LSA and topic providers in
`CorpusKitProviders` / `rust/providers`) is responsible for calling it on start
and for resuming each unfinished build (writes keep routing into the shadow;
`publishShadowGeneration` promotes it) or ending it with
`abandonShadowGeneration`. No owner calls it today; until one does, a building
shadow left by a stopped process stays active and that model's writes route
into it, and the owner's next `beginShadowGeneration` ends it (deleting those
rows; the re-embed restores the content). Reclaim never ends a building shadow
(SPEC B-16d).

**Swift:**

```swift
public func buildingShadowGenerations() async throws -> [String: Int64]
```

**Rust:**

```rust
pub fn building_shadow_generations(&self) -> Result<HashMap<String, i64>, SynapseKitError>;
```

---

### `VectorStore.peakShadowStorageBytes(for:)` / `peak_shadow_storage_bytes` (both ports)

Returns the cumulative payload byte count written to the shadow generation for
`modelID`. `beginShadowGeneration` / `begin_shadow_generation` resets the count to 0
for each model it names, and `abandonShadowGeneration` / `abandon_shadow_generation`
clears it for a model that has a building shadow (a model with none is skipped and
keeps its count). `publishShadowGeneration` / `publish_shadow_generation` does not
change it, so after a publish it still reports the build that was published, until
the next begin or an abandon. Returns 0 if no shadow has been started on this handle.
The count is in memory only and is not persisted: a new `VectorStore` handle starts at 0.

```swift
public func peakShadowStorageBytes(for modelID: String) -> Int64
```

```rust
pub fn peak_shadow_storage_bytes(&self, model_id: &str) -> i64;
```

---

### `VectorStore.lastServedGraphGeneration(for:)` / `last_served_graph_generation` (both ports)

Returns the generation of the HNSW graph instance that last answered a float
nearest-neighbour query for `modelID`. Returns `nil` if no float query has been
served by the HNSW path since this `VectorStore` was opened. After a successful
`publishShadowGeneration`, this value equals the new serving generation once any
float query is answered via the new graph.

```swift
public func lastServedGraphGeneration(for modelID: String) -> Int64?
```

```rust
pub fn last_served_graph_generation(&self, model_id: &str) -> Option<i64>;
```

---

### `VectorStore.servingGeneration(for:)` / `serving_generation` (both ports)

Returns the model's current serving generation from the `vector_generations`
registry (cached after the first read). A model with no registry row has never
been swapped and returns 0: every row it holds is generation 0.

```swift
public func servingGeneration(for modelID: String) async throws -> Int64
```

```rust
pub fn serving_generation(&self, model_id: &str) -> Result<i64, SynapseKitError>;
```

---

### Float-lane residency and HNSW maintenance (both ports)

`evictFloatIndices()` / `evict_float_indices()` drops every per-model float
index, HNSW graph and live float count from memory and releases the indexes'
charges on the store's `ResidentMemoryLedger` (SPEC § 12); the next float query
rebuilds lazily from the table. Swift calls it on Apple platforms under
critical memory pressure.

`rebuildHNSWIndex(for:)` / `rebuild_hnsw_index(model_id)` bulk-builds the
model's graph from its serving-generation float rows, installs it and persists
it; with no float rows it drops the resident graph and the persisted rows.

Install guard (SPEC B-13h, 4.2.0, both ports): a rebuild, and the query-path
load of a persisted topology inside `findNearestFloat` / `find_nearest_float`,
install only a graph that holds every serving float row written before the
install and no row deleted before it. When a serving float write (single or batch) or an HNSW
lane drop (delete, replace, reconcile, a batch write that leaves a non-float row at a key, a write that leaves a
non-float row at a key, swap, `destroyAllVectors` / `destroy_all_vectors`,
`reclaimWholeRecordFloatRows` / `reclaim_whole_record_float_rows`) lands between
a rebuild's or load's table read and its install, that rebuild or load
abandons: it returns normally, installs nothing and persists nothing, and the
next qualifying query loads. `rebuildHNSWIndex(for:)` / `rebuild_hnsw_index`
makes one attempt and does not retry; a swap's own rebuild is retried, three
attempts in all (4.5.0, see `publishShadowGeneration` /
`publish_shadow_generation`). A load installs only when no graph is resident
for the model, so it never replaces a graph installed while it read. A
query-path load that a publish flip overlaps (the flip is still open when the
load would install, or the registry flip epoch moved while the load read)
installs no graph: the exact index answers that query, and the next query
loads the persisted graph. Its gates are
`load_refuses_install_after_publish_flip_moved_epoch` and
`load_refuses_install_while_publish_flip_open` in Rust, with the Swift twins
`loadRefusesInstallAfterPublishFlipMovedEpoch` and
`loadRefusesInstallWhilePublishFlipOpen` (R-14). The
query-path build of the exact float index inside `findNearestFloat` /
`find_nearest_float` and `findFarthestFloat` / `find_farthest_float` is under
the same guard (4.3.1,
K-349): a build whose table read a serving float write or a float-lane drop
overtook installs nothing, holds no resident-memory charge, and the query
answers from the table scan. No signature changes.

`compactHNSWTombstones(for:)` / `compact_hnsw_tombstones(model_id)` compacts
the model's resident graph and persists the compacted topology; a model with
no resident graph is a no-op. `compactAllHNSWTombstones()` /
`compact_all_hnsw_tombstones()` does the same for every resident graph.

```swift
public func evictFloatIndices()
public func rebuildHNSWIndex(for modelID: String) async throws
public func compactHNSWTombstones(for modelID: String) async throws
public func compactAllHNSWTombstones() async throws
```

```rust
pub fn evict_float_indices(&self);
pub fn rebuild_hnsw_index(&self, model_id: &str) -> Result<(), SynapseKitError>;
pub fn compact_hnsw_tombstones(&self, model_id: &str) -> Result<(), SynapseKitError>;
pub fn compact_all_hnsw_tombstones(&self) -> Result<(), SynapseKitError>;
```

---

## § 4: Errors

Cases match one-for-one across ports so cross-language conformance tests
share fixtures. Behavioral meaning: SPEC § 6.

**Swift:**

```swift
public enum SynapseKitError: Error, Sendable, Equatable {
    case embeddingFailed(String)   // inference closure threw
    case modelUnavailable(String)  // model not loaded / unavailable
    case storeUnavailable(String)  // store open / row-decode failure; shadow mutation busy
    case schemaStoreFailed(StorageError) // PersistenceKit's schema or ledger error, unchanged (SPEC § 4)
    case invalidPayload(String)    // malformed payload (wrong kind/dim/bytes); a malformed span set
    case nonFiniteVector(String)   // a write carried a NaN or infinite float (SPEC B-13g)
    case storeConfigurationMismatch(String) // shared(for:sidecarURL:) asked for a different sidecar (SPEC § 11)
    case decodingFailure(String)   // row decode failure
    case embedFloatVocabMiss(String) // trained provider: every query token out of vocabulary
}
```

**Rust:**

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum SynapseKitError {
    EmbeddingFailed(String),
    ModelUnavailable(String),
    StoreUnavailable(String),
    SchemaStoreFailed(persistence_kit::StorageError),
    InvalidPayload(String),
    NonFiniteVector(String),
    StoreConfigurationMismatch(String),
    DecodingFailure(String),
    EmbedFloatVocabMiss(String),
}
```

**Shadow mutation busy.** The predicate is true exactly for the refusal an
ordinary operation, a claim or a second boundary gets while a shadow mutation
transaction is open, and a boundary gets while an ordinary operation is in
flight (§ 3),
`storeUnavailable("vector store is inside a shadow mutation transaction")` /
`StoreUnavailable(...)` with the same text, and false for every other error,
including `storeUnavailable` with any other detail. Callers recognise the
refusal with it instead of matching the text; the case and its text are
unchanged.

```swift
extension SynapseKitError {
    public var isShadowMutationBusy: Bool { get }
}
```

```rust
impl SynapseKitError {
    pub fn is_shadow_mutation_busy(&self) -> bool;
}
```

There is no "not found" case: reads model absence as `nil` / `None` / empty.

**Finite floats only (SPEC B-13g).** These writes throw `nonFiniteVector` /
`NonFiniteVector` for a NaN or infinite float, before any row is written; a
batch is checked whole, so one bad vector writes nothing:

| Swift | Rust | What is checked |
|---|---|---|
| `addPayload` | `add_payload` | float32 and container elements; the payload `scale` when present |
| `addPayloads(_:into:)` | `add_payloads`, `add_payloads_into` | as `addPayload`, every input |
| `replaceModelVectors(modelID:_:)` | `replace_model_vectors` | as `addPayload`, every input; the model's rows are untouched |
| `reconcileModelVectors(modelID:expected:)` | `reconcile_model_vectors` | as `addPayload`, every input |
| `writeSpanVectors` (both forms) | `write_span_vectors`, `write_span_vectors_batch` | each span `scale` |
| `upsertContainerVector`, `writeContainerVectors` | `upsert_container_vector`, `write_container_vectors` | every coefficient (an empty one stays `ContainerVectorError.invalidVector` / `InvalidPayload`) |
| `addRIRepresentation` | `add_ri_representation` | every vector element |

Int8 elements and binary payloads cannot hold NaN; for int8 only the `scale`
is checked, and binary payloads are not checked. `addVector` / `addVectors`
write binary only and are unaffected.

### Encoder span rows (SPEC § I-4b)

One `vectors` row per span of a drawer under the encoder's model id
(`kind = 2`, `vector_index` = span index, `scale` = the per-vector int8
scale, `ext` = `{"cv":…,"e":…,"s":…}`). The write replaces the item's span
set in one transaction; the read returns serving-generation rows in span
order, keyed by item id, absent for items with no rows.

**Swift:**

```swift
public struct SpanVectorInput: Sendable, Equatable {
    public let index: UInt32          // span index, unique within the write
    public let int8: [Int8]           // Int8Vec.quantize output, exactly dim entries
    public let scale: Float           // per-vector dequantisation scale
    public let startWord: Int         // half-open word bounds [startWord, endWord)
    public let endWord: Int
    public let contentVersion: String // the drawer's content_hash at encode time
}
public struct SpanVectorRow: Sendable, Equatable { /* same fields */ }

extension VectorStore {
    public func writeSpanVectors(itemID: String, modelID: String, modelVersion: String,
                                 spans: [SpanVectorInput], filedAt: Date) async throws
    /// Several items' span sets in one transaction, all or nothing (2.16.0).
    public func writeSpanVectors(_ writes: [SpanVectorWrite], filedAt: Date) async throws
    public func spanVectors(itemIDs: [String], modelID: String) async throws -> [String: [SpanVectorRow]]
    public func deleteSpanVectors(itemID: String, modelID: String) async throws
    @discardableResult
    public func reclaimRetiredVectorRows(retiredModelIDs: [String]) async throws
        -> (retiredModelRows: Int, nonServingRows: Int)
    /// Delete every kind-1 (float32) row and every hnsw_graph row, rebuild the
    /// binary index and the .vec sidecar from the surviving rows (SPEC 2.2.0).
    @discardableResult
    public func reclaimWholeRecordFloatRows() async throws -> (floatRows: Int, graphRows: Int)
    /// Times the sidecar was found stale and rebuilt in this process (0 on the normal path).
    public private(set) var sidecarRebuildCount: Int
}
```

**Rust:**

```rust
pub struct SpanVectorInput { pub index: u32, pub int8: Vec<i8>, pub scale: f32,
                             pub start_word: usize, pub end_word: usize, pub content_version: String }
pub struct SpanVectorRow   { /* same fields */ }

impl VectorStore {
    pub fn write_span_vectors(&self, item_id: &str, model_id: &str, model_version: &str,
                              spans: &[SpanVectorInput], filed_at: i64) -> Result<(), SynapseKitError>;
    pub fn span_vectors(&self, item_ids: &[&str], model_id: &str)
        -> Result<BTreeMap<String, Vec<SpanVectorRow>>, SynapseKitError>;
    pub fn delete_span_vectors(&self, item_id: &str, model_id: &str) -> Result<(), SynapseKitError>;
    pub fn reclaim_retired_vector_rows(&self, retired_model_ids: &[&str]) -> Result<(usize, usize), SynapseKitError>;
    /// Delete every kind-1 (float32) row and every hnsw_graph row, rebuild the
    /// binary index and the .vec sidecar from the surviving rows (SPEC 2.2.0).
    pub fn reclaim_whole_record_float_rows(&self) -> Result<(usize, usize), SynapseKitError>;
}
```

`filedAt` / `filed_at` is passed in (determinism discipline: the store never
reads the clock); the contract sheet's signature omits it and is amended by
this interface. A malformed span set (mixed dimensions, an empty vector, a
repeated index, an inverted word range) throws `invalidPayload` /
`InvalidPayload`, and a NaN or infinite span `scale` throws `nonFiniteVector` /
`NonFiniteVector`, before the transaction opens.

## § 5: Conformance test entry points

**Swift:**

```
swift test --package-path packages/kits/SynapseKit
```

(Targets: `EmbeddingProviderTests`, `FloatSimHashEmbeddingProviderTests`,
`VectorStoreTests`, `BulkIngestTests`, `CapturePathBenchmarkTests`,
`SynapseKitTelemetryDisabledTests`, `SynapseKitTelemetryEnabledTests`,
`SynapseKitTelemetryShapeTests`, `SynapseKitTelemetryConformanceTests`,
`SynapseKitTelemetryIsolationTests`.)

**Rust:**

```
cargo test -p synapsekit
```

(Suites: `simhash_provider_tests/`, `vector_store_tests/`,
`bulk_ingest_tests/`, `float_lane_tests/` (each a `mod.rs` and its pieces),
`synapsekit_telemetry_tests.rs`.)

## § 6: Examples

```swift
import EngramLib
import PersistenceKit
import SynapseKit

// 1. Open a store against an application-selected backend.
try await storage.open(schema: VectorStore.schemaDeclaration)
// The shared lookup is the only public path to a store; `storage` must be
// a class instance (the registry keys on instance identity, § 2).
let store = try VectorStore.shared(for: storage)

// 2. Build a deterministic provider (host supplies inference).
let provider = FloatSimHashEmbeddingProvider(
    modelID: "minilm-v6",
    modelVersion: "1.0.0",
    projectionSeed: 0x4D49_4E4C_4D5F_7631,
    inference: { text in try await embedMiniLM(text) }   // → [Float]
)

// 3. File a model-tagged vector for an item (drawer UUID).
let engram = try await provider.embed("the legal pad on my desk")
try await store.addVector(
    itemID: "drawer-42",          // itemID (was drawerID, Lane F rename)
    engram: engram,
    modelID: provider.modelID,
    modelVersion: provider.modelVersion,
    filedAt: now
)

// 4. Query nearest neighbours within the same model.
let probe = try await provider.embed("yellow notepad")
let hits = try await store.findNearest(probe: probe, modelID: "minilm-v6", limit: 10)
// hits: [VectorMatch] sorted near → far, each tagged "minilm-v6"
// hit.itemID is the matched drawer UUID (was hit.drawerID)
```

## § 7: Swift/Rust Concordance

Every top-level public concept in SynapseKit, mapped Swift↔Rust with the
shape rule that governs how the two ports may differ. The public types in the
tables below are 1:1 by name. Every `VectorStore` method in § 3 exists in both
ports. The remaining differences are name or shape only, listed in the parity
table.

**Parity table (`VectorStore`):**

| Swift | Rust | Difference |
|---|---|---|
| `findNearest(probe:modelID:limit:metric:)`, `metric` defaulted to Hamming | `find_nearest` (Hamming) + `find_nearest_with_metric` | name/shape: Swift default argument, Rust second method |
| `addPayloads(_:into:)`, `into` defaulted to `nil` (the store's own row store) | `add_payloads` + `add_payloads_into` | name/shape: Swift default argument, Rust second method |
| `withShadowMutationTransaction` | `with_shadow_mutation_transaction` | Swift async body / Rust synchronous body and `owner_error`; context ownership differs as stated above |
| `beginShadowGeneration(modelIDs:into:)` | `begin_shadow_generation_into` | name and async/sync shape |
| `publishShadowRegistry(modelIDs:into:)` | `publish_shadow_registry_into` | name and async/sync shape |
| `clearOwnedShadowGeneration(modelID:expectedGeneration:into:)` | `clear_owned_shadow_generation_into` | name and async/sync shape |
| `abandonShadowGeneration(modelIDs:into:)` | `abandon_shadow_generation_into` | name and async/sync shape |
| `VectorRepresentationClaims.registerClaim(consumer:key:now:into:)` | `register_claim_into` | Swift Date / Rust epoch milliseconds; async/sync shape |
| `VectorRepresentationClaims.releaseClaim(consumer:key:into:)` | `release_claim_into` | name and async/sync shape |
| `vectorPositions(itemIDs:in:)`, `vectorKeys(modelID:vectorIndex:modelVersion:in:)` | `vector_positions`, `vector_keys` | name and async/sync shape; `Set` / `BTreeSet`; Swift `vectorIndex: Int` (negative throws `invalidPayload`) / Rust `u32`; a storage error: Swift rethrows it unchanged / Rust returns `StoreUnavailable` (SPEC B-5b) |
| `deleteUndecodableVectors(itemIDs:in:)` | `delete_undecodable_vectors` | name and async/sync shape; count `Int` / `usize`; a storage error: Swift rethrows it unchanged / Rust returns `StoreUnavailable` (SPEC B-5c) |
| `hasServingVectors(modelID:)` | `has_serving_vectors` | name and async/sync shape (SPEC B-5d) |
| `writeSpanVectors(_:filedAt:)` (batch overload of `writeSpanVectors(itemID:…)`) | `write_span_vectors_batch` | name only: Swift overload, Rust distinct name |
| `findNearestFloat(probe:modelID:limit:metric:acceptingItemID:)` (overload of `findNearestFloat`) | `find_nearest_float_accepting(probe, model_id, k, metric, accepting_item_id)` | name only: Swift overload, Rust distinct name; Swift `metric` defaulted to `.cosine`, Rust explicit |
| `init(storage:sidecarURL:mihThreshold:mihBandCount:deferredPendingLimit:hnswThreshold:residentMemoryLedger:)`, all but `storage` defaulted; `internal` | `new`, `new_with_threshold`, `new_with_deferred_limit`, `new_no_sidecar`, `open`, `open_with_hnsw_threshold`, then `with_resident_memory_ledger`; `cfg(any(test, feature = "test-support"))` | test-only constructor forms (SPEC § 11): Swift one internal initializer with defaults reached through `@testable import`, Rust one constructor per parameter set behind the `test-support` feature; `open` / `open_with_hnsw_threshold` also open the schema; Rust sets a private ledger with a consuming setter taking `&'static ResidentMemoryLedger` |
| `shared(for:sidecarURL:)` returning `VectorStore` (an actor reference) | `shared_for` returning `Arc<VectorStore>`, and `open_shared` | name/shape: the one-store-per-storage lookup (SPEC § 11); Swift takes `any Storage & AnyObject`; `open_shared` also opens the schema, which no Swift constructor does |

**Rust-only instrumentation, not contract.** `VectorStore` in the Rust port also
exposes `admission_refusal_count`, `float_index_resident`,
`hnsw_build_count_for`, `hnsw_graph_row_count`, `hnsw_index_resident`,
`sidecar_write_count` and `resident_snapshot_for_testing` (and
`ResidentArrayStore::sidecar_write_count`). They are test and observability
accessors: where Swift has a counterpart it is internal (reached through
`@testable import`), and callers must not depend on them.

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule |
|---|---|---|---|---|
| Embedding abstraction | `EmbeddingProvider` | `EmbeddingProvider` | public protocol / pub trait | identical surface (`modelID`/`model_id`, `modelVersion`/`model_version`, `embed`, `embedBatch`/`embed_batch`); Swift `async throws` / Rust sync `Result`: sanctioned (no async runtime in the Rust port). `embedBatch` default impl: Swift public extension / Rust trait body |
| Built-in deterministic provider | `FloatSimHashEmbeddingProvider` | `FloatSimHashEmbeddingProvider` | public struct / pub struct | identical; host inference closure (Swift `@Sendable (String) async throws -> [Float]` / Rust `Fn(&str) -> Result<Vec<f32>, String> + Send + Sync`) projected via canonical SubstrateML FloatSimHash (Swift `FloatSimHash.project(vector:seed:)` / Rust `substrate_ml::float_simhash::project`) with per-provider `projectionSeed`/`projection_seed` |
| Storage record | `StoredVector` | `StoredVector` | public struct / pub struct | Lane F rename: `drawerID`→`itemID` / `drawer_id`→`item_id`; `vectorIndex`/`vector_index` UInt32/u32 added for multi-vector (ColBERT); timestamp seam: Swift `Date` (TEXT ISO8601) / Rust `i64` (Unix epoch milliseconds): sanctioned; `engram` field is binary-only convenience; typed payloads accessed via `getPayload` / `get_payload` |
| Nearest-neighbour result | `VectorMatch` | `VectorMatch` | public struct / pub struct | Lane F rename: `drawerID`→`itemID` / `drawer_id`→`item_id`; ordering by distance asc then item id asc (Swift `Comparable` `<` / Rust `Ord`+`PartialOrd`); `distance` Swift `Int` / Rust `i32` (Hamming 0…256 for binary lane; float distance × 10_000, rounded, for float lane: cosine, L2, dot) |
| Batch input record | `VectorPayloadInput` | `VectorPayloadInput` | public struct / pub struct | identical fields: `itemID`/`item_id`, `vectorIndex`/`vector_index`, `payload`, `modelID`/`model_id`, `modelVersion`/`model_version`, `filedAt`/`filed_at_ms`; timestamp seam: Swift `Date` / Rust `i64` epoch ms, same as `StoredVector` (sanctioned). Value type, fully `Sendable`. No methods; data carrier only. |
| PersistenceKit-backed store | `VectorStore` | `VectorStore` | public actor / pub struct | Swift `actor` (async CRUD mirrors PersistenceKit `RowStore`) / Rust `struct` over `Arc<Mutex<HotState>>` + `Arc<dyn Storage>`, sync CRUD: sanctioned (no async runtime). Construction: production through `shared(for:sidecarURL:)` / `shared_for` / `open_shared` only; test-only Swift internal `init(storage:sidecarURL:mihThreshold:mihBandCount:deferredPendingLimit:hnswThreshold:residentMemoryLedger:)` / Rust `new`, `new_with_threshold`, `new_with_deferred_limit`, `new_no_sidecar`, `open`, `open_with_hnsw_threshold` behind `test-support` (parity table above); `defaultSidecarURL(for:)` / `default_sidecar_path` static helper returns the conventional `.vectors.vec` path. Schema v7 (multi-vector, `item_id`, `kind`, `payload`, `filed_at` index, `generation` column, `hnsw_graph` and `vector_generations` tables): `schemaDeclaration` / `schema_declaration()`. Hot-path: BruteForceIndex → MIHIndex at `mihThreshold` (default 50_000); float lane via `FloatBruteForceIndex`. Write paths: `addPayload` (write-behind) + `addPayloads` (O(1) sidecar/index per batch) + `replaceModelVectors` (bulk re-embed: delete all + plain-INSERT + one index rebuild) + `flush` (quiesce). Deferred-index control: `beginDeferredIndex` / `begin_deferred_index` + `publishResidentIndex` / `publish_resident_index`, wraps bulk imports in one index rebuild. |
| Error enum | `SynapseKitError` | `SynapseKitError` | public enum / pub enum | identical case-for-case, nine cases: `embeddingFailed`/`EmbeddingFailed`, `modelUnavailable`/`ModelUnavailable`, `storeUnavailable`/`StoreUnavailable`, `schemaStoreFailed`/`SchemaStoreFailed` (carries PersistenceKit's `StorageError`), `invalidPayload`/`InvalidPayload`, `nonFiniteVector`/`NonFiniteVector`, `storeConfigurationMismatch`/`StoreConfigurationMismatch`, `decodingFailure`/`DecodingFailure`, `embedFloatVocabMiss`/`EmbedFloatVocabMiss` (Swift lowerCamel / Rust UpperCamel: idiom) |
| Shadow mutation busy predicate | `SynapseKitError.isShadowMutationBusy` | `SynapseKitError::is_shadow_mutation_busy` | public computed property / pub fn | identical: true exactly for the shadow mutation busy `storeUnavailable` / `StoreUnavailable` refusal (§ 4), false for every other error (Swift property / Rust method: idiom) |
| Exact row address | `VectorExactKey` | `VectorExactKey` | public struct / pub struct | 3-field struct (itemID/item_id, vectorIndex/vector_index, modelID/model_id), no model version; `vectorIndex` Swift `Int` / Rust `u32`. Address unit of `deleteVectors(keys:)` / `delete_vectors`. |

The admitted nearest-float pair is `VectorStore.findNearestFloat(...acceptingItemID:)`
/ `VectorStore::find_nearest_float_accepting`, public in both ports, with the
B-13c admission/serving-generation contract.

## Swift/Rust Concordance: engine types

Public engine types in `Sources/SynapseKit/Engine/` and `rust/src/engine/` not
covered in the per-surface tables above.

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule |
|---|---|---|---|---|
| Binary distance metric | `BinaryMetric` | `BinaryMetric` | public enum / pub enum | identical 2-case enum (hamming/Hamming, jaccard/Jaccard) |
| Float distance metric | `FloatMetric` | `FloatMetric` | public enum / pub enum | identical 3-case enum (cosine/Cosine, l2/L2, dot/Dot); 2.10.0 `FloatMetric.distance(probe:candidate:)` / `engine::float_brute_force::float_distance(probe, candidate, metric)` expose the brute-force index's own distance kernel for a caller scoring one stored vector (the recall dense back-fill) |
| Dense metric wrapper | `DenseMetric` | `DenseMetric` | public enum / pub enum | identical 2-case enum (binary(BinaryMetric)/Binary(BinaryMetric), float(FloatMetric)/Float(FloatMetric)) |
| Brute-force index | `BruteForceIndex` | `BruteForceIndex` | public actor / pub struct | Swift `actor` / Rust `struct` (sanctioned async seam); conforms to / implements DenseIndex protocol/trait |
| Float brute-force index | `FloatBruteForceIndex` | `FloatBruteForceIndex` | public actor / pub struct | Swift `actor` / Rust `struct` (sanctioned async seam). Implements `DenseIndex`; backs the Lane D float nearest / farthest search. One instance per modelID inside `VectorStore`. Methods: `search` / `find_nearest` (nearest), `searchFarthest` / `search_farthest` (farthest), guided by `SearchDirection`. |
| Dense NN result | `DenseHit` | `DenseHit` | public struct / pub struct | 3-field struct: key/key VectorRecordKey, rawDistance/raw_distance Int32/i32, metric/metric DenseMetric. Float lanes and Jaccard store the f32 distance in lossless order-preserving form (encodeFloatDistance/encode_float_distance, SPEC B-13f); consumers use the typed accessors (hammingDistance/hamming_distance, jaccardDistance/jaccard_distance, floatDistance/float_distance). Ordering: rawDistance asc, key asc tiebreak. Swift adds init(key:floatDistance:metric:); Rust builds float hits as a struct literal. |
| Dense index protocol | `DenseIndex` | `DenseIndex` | public protocol / pub trait | Swift `protocol : Sendable` / Rust `trait : Send + Sync`; both require `kind`, `build`, `search`, `add`, `remove`. Swift `build(from: ResidentVectorArray)` / Rust `build(vectors, keys)`; `search(probe:metric:k:filter:)` / `search(probe, metric, k, filter)`; `add(key:vector:)` / `add(key, vector)`; `remove(key:)` / `remove(&key)`. Swift `kind` is a synchronous `{ get }` property, `build` is `async`, and `search`, `add`, `remove` are `async throws`; Rust members return `Result` except `kind`. |
| HNSW float index | `HNSWIndex` | `HNSWIndex` | public actor / pub struct | Swift `actor` / Rust `struct` held under the store's lock. Lane D approximate nearest-float index at or above `hnswThreshold`, cosine only (SPEC B-13d). Bulk build (SPEC B-13e): Swift `buildBulk(_ items: [(itemID: String, modelID: String, vector: [Float])], threads: Int)` / Rust `build_bulk(&mut self, items: Vec<(String, String, Vec<f32>)>, threads: usize)` clears the graph and builds it from `items` in the given order in fixed batches of `hnswBuildBatch` / `HNSW_BUILD_BATCH` (256) on `threads` workers (1 = inline); the graph does not depend on `threads`. `hnswDefaultBuildThreads()` / `default_build_threads()` returns the active core count, the value `rebuildHNSWIndex` / `rebuild_hnsw_index` and `compact` pass. A repeated item id keeps its last occurrence; a wrong-dimension vector is skipped. |
| Index backend selector | `IndexKind` | `IndexKind` | public enum / pub enum | identical 2-case enum (bruteForce/BruteForce, mih/Mih) |
| Lane classification tag | `LaneTag` | `LaneTag` | public enum / pub enum | identical 4-case enum (binaryDense/BinaryDense, floatDense/FloatDense, sparse/Sparse, lateInteraction/LateInteraction); used in fusion and late-interaction paths |
| MIH band count | `MIHBandCount` | `MIHBandCount` | public enum UInt32 / pub enum (explicit discriminants) | identical 4-case enum (m4=4/M4, m8=8/M8, m16=16/M16, m32=32/M32); sub-bits = 256 / band count. Store default `.m16` / `M16` |
| Multi-index hash index | `MIHIndex` | `MIHIndex` | public actor / pub struct | Swift `actor` / Rust `struct` (sanctioned async seam); conforms to / implements DenseIndex; Swift `init(bandCount:maskBudget:)` / Rust `new(band_count)` + `new_with_budget(band_count, mask_budget)` |
| MaxSim result | `MaxSimHit` | `MaxSimHit` | public struct / pub struct | 2-field struct (itemID/item_id String, score). Parity delta: Swift score is Int (integer MaxSim score, larger = more relevant); Rust score is u32. No matchCount field. |
| MaxSim scorer | `MaxSimScorer` | `MaxSimScorer` | public struct / pub struct | ColBERT-style MaxSim over Engram token sets: Swift `score(queryTokens: [Engram], documents: [String: [Engram]], k: Int) -> [MaxSimHit]` / Rust `score(&self, query_tokens: &[Engram], documents: &BTreeMap<String, Vec<Engram>>, k: usize) -> Vec<MaxSimHit>`. Each document scores the sum over query tokens of 256 − (minimum Hamming distance to the document's tokens); documents are enumerated in ascending item ID order; results sorted score descending, item ID ascending. Does not read a `ResidentVectorArray`. |
| Metadata predicate | `MetadataFilter` | `MetadataFilter` | public struct / pub struct | identical 2-field struct (modelID/model_id: String?/Option<String>, modelVersion/model_version: String?/Option<String>); nil = wildcard; accepts(_:)/accepts(&key) returns true when all non-nil constraints match the key's modelID/model_version. Convenience factory: `.exact(modelID:modelVersion:)` / construct by field. |
| Model run (partition index entry) | `ModelPartitionEntry` | `ModelPartitionEntry` | public struct / pub struct | One run of the array's run table (SPEC B-6a): a model and a half-open range of consecutive slots that all hold it. Parity delta: Swift has (modelID: String, modelVersion: String, range: Range<Int>); Rust has (model_id: String, start: usize, end: usize) with a range() accessor: no model_version field. Both expose the same half-open index range; the Swift version carries modelVersion for convenience (the builders leave it empty, so it does not describe the slots' versions), the Rust version does not. The runs of an array tile `[0, count)` in slot order, neighbouring runs never share a model, and a model's slots are the union of its runs. |
| Resident vector array | `ResidentVectorArray` | `ResidentVectorArray` | public struct / pub struct | kind-tagged packed array that backs every resident index: `kind`, `stride` (bytes per slot: binary 32, float32 dim×4, int8 dim), `count` (slots including tombstoned), `storage` (count × stride bytes; Swift `Data`, mmap-capable / Rust `Vec<u8>`), `keys`, `modelPartitions`/`model_partitions` (the run table), `tombstones` (UInt64/u64 bitset). `stride`/`count` Swift `UInt32` / Rust `usize`. Run-table surface (SPEC B-6a, 4.6.0), both ports: `modelRuns(for:)` / `model_runs(model_id)` (the model's slot ranges; Rust returns an iterator), `modelScanSlotCount(for:)` / `model_scan_slot_count(model_id)` (the slots a model-scoped scan visits, tombstoned included), `isFragmented` / `is_fragmented()` (more runs than `kModelRunFloor` / `MODEL_RUN_FLOOR` = 64 and more than one run per `kModelRunSlotsPerRun` / `MODEL_RUN_SLOTS_PER_RUN` = 32 slots), `buildPartitions(keys:)` / `build_partitions(keys)` (the reference run table of a key list), `extendPartitions(_:keys:from:)` / `extend_partitions(runs, keys, start)` (the incremental form, equal to the reference), `compacted()` (the live slots ordered by (model id in UTF-8 byte order, key), one run per model). Rust also exposes `engine::resident::model_major_order(items, model_id)` (stable indices that group items by model id); the Swift `modelMajorOrder` is `internal`. `partitionRange(for:)` / `partition_range` are removed: a model has runs, not one range. |
| Float table scan pieces | `FloatScan.swift` (the constants only) and, one per file under `Sources/SynapseKit/Engine/`, `floatScanPageRows.swift`, `planFloatScanPage.swift`, `FloatScanPagePlan.swift`, `FloatScanPageEnd.swift`, `floatScanDistance.swift`, `FloatScanTopK.swift`, `offerFloatScanRow.swift`, `scanUnderStableServingGeneration.swift` (all `internal`) | `engine::float_scan` | internal / pub module | The storage-free parts of the paged float table scan (SPEC B-13i): the page-size rule (`float_scan_page_rows(dim, budget_bytes)`), the keyset page planner (`plan_page`, `PagePlan`, `PageEnd`), the byte-level distances (`distance_from_bytes`), the bounded top-k (`FloatScanTopK`) and the serving-generation retry (`scan_under_stable_serving_generation`), with the constants `FLOAT_SCAN_PAGE_BUDGET_BYTES` (256 KiB), `FLOAT_SCAN_ROW_OVERHEAD_BYTES` (512), `FLOAT_SCAN_MIN_PAGE_ROWS` (32), `FLOAT_SCAN_MAX_PAGE_ROWS` (4096), `FLOAT_SCAN_COLUMNS` and `FLOAT_SCAN_GENERATION_ATTEMPTS` (3). Parity delta: Rust exposes the module `pub` so the integration test crate reaches the scan seams; Swift keeps them `internal` and its tests reach them through `@testable import`. Not part of the consumer surface; `VectorStore.findNearestFloat` / `find_nearest_float` is. |
| Resident store | `ResidentArrayStore` | `ResidentArrayStore` | public actor / pub struct | Swift async actor / Rust struct with Arc<Mutex<...>> (no async runtime: sanctioned) |
| Vector kind discriminant | `VectorKind` | `VectorKind` | public enum UInt8 / pub enum u8 | identical 3-case enum (binary=0/Binary, float32=1/Float32, int8=2/Int8). The `float32` case is named `float32` (not `float`) in both ports. `int8` rows follow the ratified per-vector quantisation policy (SPEC §I-4a). |
| Vector storage key | `VectorRecordKey` | `VectorRecordKey` | public struct / pub struct | identical 4-field struct (itemID/item_id String, vectorIndex/vector_index UInt32/u32, modelID/model_id String, modelVersion/model_version String). No kind field: kind is carried by VectorPayload. Comparable/Ord: lexicographic on (item_id, vector_index, model_id, model_version). |
| Typed vector envelope | `VectorPayload` | `VectorPayload` | public struct / pub struct | 4-field struct: kind/kind VectorKind, dim/dim UInt32/u32, bytes/bytes [UInt8]/Vec<u8>, scale/scale Float?/Option<f32>. Carries raw bytes + decode metadata. `scale` is the per-vector int8 dequantisation scale, non-nil on every persisted int8 row (SPEC § I-4a). |

## § 8: Telemetry

`VectorStore` emits `synapsekit.*` metrics via IntellectusLib when the
global monitoring gate is enabled. Off by default; results are
byte-identical with monitoring on or off. The Rust emit sites mirror the
Swift ones exactly (`add_vector` / `add_payload`, `add_payloads`,
`add_vectors`, `find_nearest`, `find_by_keyword`).

`batch_size` is the number of inputs the batch call was given. For
`addPayloads(_ batch:)` / `add_payloads` that is every input, the rows routed
into a model's building shadow generation as well as the serving rows, in both
ports (SPEC § 8, K-358).

| Swift call site | Metric emitted | Tags |
|---|---|---|
| `addVector(itemID:engram:modelID:modelVersion:filedAt:)` / `addPayload(itemID:vectorIndex:payload:modelID:modelVersion:filedAt:)` | `synapsekit.index.insert_latency_ms` | `kit="SynapseKit"`, `model_id=<modelID>` |
| `addPayloads(_ batch:)` | `synapsekit.index.batch_insert_latency_ms` | `kit="SynapseKit"`, `batch_size=<N>` |
| `addVectors(_:modelID:modelVersion:filedAt:)` | `synapsekit.index.batch_insert_latency_ms` | `kit="SynapseKit"`, `batch_size=<N>` |
| `findNearest(probe:modelID:limit:metric:)` | `synapsekit.search.latency_ms` | `kit="SynapseKit"`, `model_id=<modelID>` |
| `findNearest(probe:modelID:limit:metric:)` | `synapsekit.search.result_count` | `kit="SynapseKit"`, `model_id=<modelID>` |
| `findByKeyword(_:limit:)` | `synapsekit.search.keyword_result_count` | `kit="SynapseKit"` |

---

*End of SynapseKit Interface.*
