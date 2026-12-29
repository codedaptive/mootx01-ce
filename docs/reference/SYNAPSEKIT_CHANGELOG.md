# SYNAPSEKIT changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries from the kit changelog


## 2026-11-01: synapse-fixture-provenance-paths: A SynapseKit test fixture no longer names private workspace paths or branch names. The Swift PostgreSQL migration tests now fail when a server is required and missing, and record a skip otherwise, instead of passing silently.

## 2026-10-28: synapse-spec-deps: SynapseKit stops declaring a dependency its Swift code never used, keeps it in Rust for tests only, and its specification, interface and guides list each port's dependencies as the manifests declare them. SynapseKit SPEC and INTERFACE 5.0.4.

## 2026-10-28: synapse-cargo-comment: SynapseKit's manifest comments and guides name SubstrateML as the source of its float-to-fingerprint projection. No behaviour changes.

## 2026-10-28: synapse-pg-projection-comment: SynapseKit's vector store comments describe how each storage backend serves its narrow column reads, and no longer claim a covering index scan. No behaviour changes.

## 2026-10-25: synapse-readme-timestamp: SynapseKit's Rust README now says filed_at_ms is in epoch milliseconds, stored by PersistenceKit as ISO8601 text, matching the code; documentation only.

## 2026-10-25: synapse-twin-names (K-681, K-700): SynapseKit's bulk-ingest regression tests carry the same names and scenarios in Swift and Rust, and the tests that guard behaviour older than the fix are labelled controls, each proven against a deliberately broken build; tests only.

## 2026-10-25: synapse-agents-timestamp: SynapseKit's contributor guide now says correctly that Rust passes filing times in milliseconds (not seconds) and that both ports store them as ISO 8601 text; documentation only.

## 2026-10-25: synapse-logical-position-writes (S-110, S-105): When one batch of vector writes contains several versions of the same vector, only the last one is now kept searchable in both Swift and Rust, and the Rust disk-backed index now replaces older model versions of a vector as Swift does; existing estates need no upgrade, because damaged indexes are already rebuilt from the database on open. SYNAPSEKIT SPEC and INTERFACE 5.0.2.

## 2026-10-25: synapse-merge-logical-position (S-105, S-110): When a vector is re-filed under a new model version, the Rust in-memory search index now replaces the old copy instead of keeping both searchable, matching Swift; two remaining related cases are listed as known gaps for 5.0.2. SYNAPSEKIT SPEC and INTERFACE 5.0.1.

## 2026-10-25: filed-at-ms (S-101): SynapseKit's Rust filing timestamp is now named for the unit it always held: `VectorPayloadInput.filed_at_unix_secs` and the matching parameters become `filed_at_ms`, epoch milliseconds, with tests in both ports confirming millisecond precision survives storage (SYNAPSEKIT SPEC and INTERFACE 5.0.0, breaking rename); CorpusKit's Rust vector writes record the exact millisecond the caller supplied instead of rounding to whole seconds, using the renamed field (CORPUSKIT SPEC and INTERFACE 4.0.5).

## 2026-10-25: synapse-comment-cleanup: SynapseKit comments in both ports now describe the vector store as it behaves today (exact index fallback, stored-value decoding, graph rebuild and shadow-swap tests); no behaviour changes.

## 2026-10-24: synapse-clear-hnsw-parity: Clearing every HNSW graph in SynapseKit now keeps each model's live vector count in the Rust port as it already did in Swift, so the decision of when to build a graph again sees every stored vector. SYNAPSEKIT SPEC/INTERFACE 4.6.1.

## 2026-10-24: synapse-scan-perf: SynapseKit scans float vectors a page at a time instead of decoding every row, and keeps each model's vectors together in the resident array so a model-scoped search touches only its own slots; the on-disk vector cache moves to format 4 and rebuilds itself from the vector table on first open, with no upgrade step. SynapseKit SPEC and INTERFACE 4.6.0.

## 2026-10-24: synapse-flip-guard-test: SynapseKit gains tests in both ports proving that a vector-index load overtaken by a model publish installs nothing, and that searches keep answering exactly from the serving data meanwhile. Tests only; no behaviour change.

## 2026-10-24: synapse-batch-size-tag (K-358): the Swift port's batch-insert latency metric now reports the full number of vectors the caller passed, including those written to a model's building shadow generation, as the Rust port already did. SYNAPSEKIT SPEC and INTERFACE 4.5.1.

## 2026-10-24: synapse-swap-rebuild-retry (K-351, K-513; R-254): when a write lands during a swap's HNSW rebuild and the install guard abandons it, the swap now retries the rebuild, three attempts in all, each reading the latest rows; if all three are overtaken, the model is served from the exact index until a later rebuild. SYNAPSEKIT SPEC and INTERFACE 4.5.0.

## 2026-10-24: synapse-install-guard-gates (K-383, K-384): The specification's memory-accounting section now also names the case where a search-index build is abandoned because a write overtook it. The Rust test for the exact-index build now drives a real concurrent write, so it would catch a build that loses that write. No behaviour changed; SYNAPSEKIT SPEC and INTERFACE 4.4.1.

## 2026-10-24: synapse-write-mirror (K-350, K-352, K-493, R-253): A vector write now updates the in-memory search indexes from the row it actually committed, so concurrent writes to the same key can no longer leave a stale vector being served. Replacing a float vector with a binary one now stops the old float from being returned by any search path and invalidates cached graph membership, in both ports, for single and batch writes; SYNAPSEKIT SPEC and INTERFACE 4.4.0.

## 2026-10-24: synapse-mih-test-name (K-490): the SynapseKit MIH bulk-build equality test is renamed in both ports to say the 25 probes it runs instead of 500; tests only.

## 2026-10-24: test-migration-SynapseKit: SynapseKit's Rust integration tests now build and run as one test program, with telemetry tests each run alone in a child process; Swift tests that only need a stable telemetry setting now share the test lock; the same 383 Rust and 401 Swift tests run; no SPEC or INTERFACE change.

## 2026-10-22: synapse-exact-build-race (K-349, K-348): the exact float-index build never installs an index a write or delete overtook

Swift: `_buildFloatIndexIfAdmitted(modelID:)`, the query-path build of the exact `FloatBruteForceIndex` behind `findNearestFloat` and `findFarthestFloat`, read the model's serving float rows, built the index across an await, then installed it. A delete that landed in that window left the deleted row in the installed index, served wherever the exact index answers (below the HNSW threshold, an L2 or dot request at any size, every farthest request); a write in that window was missing from the index until the next lane drop. The build now takes the K-330 membership stamp (per-model plus store-wide epoch) before its table read and checks it before its install; on a mismatch it installs nothing, its ledger charge is released, and the query answers from the table scan. Rust: `ensure_float_index_built_locked` holds the store lock from the read to the install, so the locked half of a write or delete runs after the install and drops or extends the lane; it was not exposed and has no code change beyond the test-only seam call (the exact build runs the hook with the lock held). Epoch audit, both ports: every float-index drop after a table mutation bumps the membership epoch; the only drops without a bump are `evictFloatIndices` / `evict_float_indices`, which change no row. The test-only install interleave seam gains the `.exactBuild` / `ExactBuild` site. Gates (R-14 twins, same names in both ports): `exactBuildDropsInterleavedDelete`, `exactBuildDropsInterleavedDeleteUnderL2` and `exactBuildKeepsInterleavedWrite` in `HNSWInstallGuardTests.swift`, `exact_build_drops_interleaved_delete`, `exact_build_drops_interleaved_delete_under_l2` and `exact_build_keeps_interleaved_write` in `rust/src/vector_store/hnsw_install_guard_tests.rs`. K-348: the five Rust K-330 gates drop their `gateN_` prefix (`rebuild_keeps_interleaved_write`, `load_keeps_interleaved_write`, `rebuild_drops_interleaved_delete`, `load_drops_interleaved_delete`, `load_does_not_replace_newer_graph`), so every install-guard gate name matches its Swift twin.

SPEC/INTERFACE 4.3.1 (PATCH, code moves to SPEC B-13h; no surface change).

## 2026-10-22: synapse-shadow-write-lanes (K-345, R-251): a shadow-generation float batch no longer drops the serving model's lanes in Rust

Rust: `add_payloads` routed each input to the serving or the shadow generation and fed only the serving binary rows to the resident binary lane, but it chose the float models to invalidate from the whole batch. A float batch into a model's building shadow therefore dropped the serving model's float index, HNSW graph and live float count, cleared its dirty flag (discarding unflushed graph growth) and bumped its HNSW membership epoch, so a rebuild or load in flight abandoned its install. During a reindex every shadow batch made the next serving query rebuild the float index and reload the graph. `add_payloads` now collects the serving inputs once while routing, and both resident lanes read only those; a shadow row lands in the table only. Swift `addPayloads` already split the batch this way and needs no code change. SPEC B-16a gains "A shadow-generation write touches no resident structure of the serving generation." Gates: `shadowBatchKeepsServingGraphResident` in `HNSWInstallGuardTests.swift` and `shadow_batch_keeps_serving_graph_resident` in `rust/src/vector_store/hnsw_install_guard_tests.rs`. Both check that the graph, float index and live count stay resident across a shadow batch, and that a rebuild whose table read a shadow batch overtook still installs (the epoch did not move).

SPEC/INTERFACE 4.3.0 (MINOR, new SPEC B-16a requirement; no surface change).

## 2026-10-22: synapse-hnsw-build-race (K-330): a rebuild or load never installs a graph a write or delete overtook

Both ports: `rebuildHNSWIndex(for:)` / `rebuild_hnsw_index` and the query-path load inside `findNearestFloat` / `find_nearest_float` read the `vectors` table, then install the graph they built. A serving write or delete that landed between the read and the install was lost: the installed graph missed the written row (batch or single-row), or kept the deleted row as a node the HNSW path served. Each model now carries an HNSW membership epoch, and the store a store-wide one. Every serving float32 write bumps the model's epoch before its HNSW mirror, and every HNSW lane drop after a durable mutation (delete, replace, reconcile, batch write, span-vector retire, swap) bumps it before the drop; the all-model clears bump the store-wide epoch. A rebuild or load stamps both before its table read and abandons its install when the stamp changed: it installs and persists nothing, and the next qualifying query loads. A load also installs only when no graph is resident (Rust already did; Swift installed unconditionally), so it never replaces a graph a rebuild installed while it read. Rust `find_nearest_float` falls through to the table scan when a delete dropped the float index while the lock was released for the load, instead of panicking on the absent index. The K-325 mirror comment now names the install guard. Gates: `HNSWInstallGuardTests.swift` and `rust/src/vector_store/hnsw_install_guard_tests.rs` (test-only interleave seam).

SPEC/INTERFACE 4.2.0 (MINOR, SPEC B-13h install guard; no signature change).

## 2026-10-22: synapse-batch-hnsw-drop (K-328): the batch write drops the HNSW lane under every residency hint

Swift: `addPayloads` drops the float index and the HNSW lane of every float32 model the batch touched whatever the residency hint, as Rust `add_payloads` already did and as Swift's delete paths do. Before this, Swift did so only under `.ramResident`. A graph can be resident under `.diskBacked` too (`publishShadowGeneration`, `rebuildHNSWIndex` and the single-row mirror install or grow one whatever the hint), so a `.diskBacked` batch that replaced rows kept a graph holding the old bytes, which `flush()` or compaction could persist. Rust: comment wording only. Gates: `batchWriteAfterSwapDropsResidentGraphUnderDiskBacked` (Swift, `ShadowSwapTests`) and `batch_write_after_swap_drops_resident_graph_under_disk_backed` (Rust, `shadow_swap_tests.rs`).

SPEC/INTERFACE 4.1.1 (PATCH, code moves to SPEC B-13h; no surface change).

## 2026-10-22: synapse-hnsw-mirror-resident (K-325): single-row float writes reach a resident HNSW graph

Both ports: `addPayload` / `add_payload` mirrors a float32 write into the model's resident HNSW graph whether or not the model's float index is built. Before this, the graph mirror sat inside the float-index guard. `publishShadowGeneration` installs a graph without a float index, so a single write made after a swap and before the next float query reached the table but not the graph. The next query then served a graph without the new row, or with a replaced row's old bytes. The float-index mirror and its live count stay inside the guard; the batch path (`addPayloads` / `add_payloads`) is unchanged. Gates: `singleWriteAfterSwapReachesResidentGraph` (Swift, `ShadowSwapTests`) and `single_write_after_swap_reaches_resident_graph` (Rust, `shadow_swap_tests.rs`).

SPEC/INTERFACE 4.1.0 (MINOR, behaviour change, no surface change; SPEC B-13h: graph membership follows every write).

## 2026-10-22: synapse-delete-payload: Rust delete_payload removed (K-320, R-240)

Rust: `VectorStore::delete_payload` is removed. Nothing called it and no test pinned it. `delete_vectors(&[VectorExactKey])` with one key deletes the same `(item_id, vector_index, model_id)` rows, as `deleteVectors(keys:)` does in Swift. AGENTS.md drops it from the known method deltas.

SPEC/INTERFACE 4.0.0 (MAJOR).

## 2026-10-22: synapse-r239-destroy-note: destroy() is the one composed caller of destroyAllVectors

Documentation only, no code. SPEC § 10 and the INTERFACE `destroyAllVectors` / `destroy_all_vectors` entry name GeniusLocusKit's `destroy()` as the one composed caller allowed, because retiring the estate proves exclusive ownership of its vector store (R-239). The prohibition for every other composed path stands.

SPEC/INTERFACE 3.2.0.

## 2026-10-20: hnsw-load-membership: persisted HNSW loads reconcile serving membership

Both ports:
- A query-path load of a persisted HNSW graph inserts every missing serving-generation float row of the model, one row at a time in `(fnv1a64(bytes) ASC, key ASC)` order (B-13b). If any row is inserted, the installed partition is marked dirty so the next `flush()` persists the grown topology (B-13h, R-161).
- The load does not run an inline bulk build or build a first graph without persisted topology; the exact index answers until a swap builds one. Reconciliation is deterministic within a port; cross-port graph identity is a non-goal. BETA compaction converges topology and order, not membership.
- `addPayloads` drops the model's HNSW lane with its float index. The next qualifying query reloads the persisted topology with every batch row; below `hnswThreshold`, output stays identical to sequential writes, while HNSW results are approximate for either write path.

SPEC/INTERFACE 3.1.0.

## 2026-10-18: pg-vector-generation: the v5→v6 vector migration runs on PostgreSQL

Both ports: the v5→v6 hop adds `generation` and widens the `vectors` UNIQUE constraint in place on PostgreSQL, so a v5 PostgreSQL estate opens at v7 instead of failing `MigrationFailed(6)`. SPEC 3.0.1.

## 2026-10-17: one-store-per-storage, step 3: direct construction is test-only

Both ports:
- Swift `VectorStore.init(storage:...)` is `internal`; tests reach it with `@testable import SynapseKit`. `VectorStore.shared(for:sidecarURL:)` is the only public way to a store.
- Rust `new`, `new_with_threshold`, `new_with_deferred_limit`, `new_no_sidecar`, `open`, `open_with_hnsw_threshold` and `with_resident_memory_ledger` compile only under `cfg(test)` or the `test-support` feature. `shared_for` / `open_shared` stay public and build their store through the crate-private `new_with_default_tuning`. The crate enables its own `test-support` for its integration tests through a self dev-dependency.
- A `Storage` conformer used with the lookup must be a reference type, one instance per estate, because the registry keys on instance identity.
- Breaking: consumers that constructed a store directly move to the lookup (production) or to `@testable import` / the `test-support` dev-dependency (tests).

SPEC/INTERFACE 3.0.0.

## 2026-10-17: keyword-literal-like: findByKeyword matches the query literally

Both ports:
- `findByKeyword` / `find_by_keyword` escapes the query with PersistenceKit's `escapeLikeLiteral` / `escape_like_literal` and matches with escape `\`, so `%`, `_` and `\` in the query are ordinary characters. `"a_c"` no longer matches `abc`; `"50%"` no longer matches `50xoff`.
- Behaviour change; signatures unchanged.

SPEC/INTERFACE 2.25.0.

## 2026-10-16: one-store-per-storage, step 1: the store lookup

Both ports:
- `VectorStore.shared(for:sidecarURL:)` / `VectorStore::shared_for` returns the same store for every caller with the same storage instance, keyed on identity and held weakly.
- A second opener asking for a different sidecar is refused with the new `storeConfigurationMismatch` / `StoreConfigurationMismatch`.
- Direct construction stays public for now; consumers move to the lookup next, and construction becomes non-public after that.

SPEC/INTERFACE 2.23.0.

## 2026-10-16: synapsekit-review-items: store defects from the weekly review fixed

Both ports:
- Batch writes rebuild only the touched models' float indexes.
- Replaced rows no longer inflate the live float count or leave stale slots.
- The float table scan breaks ties by distance, vecHash, then key.
- A refused container batch rolls back every row.
- Nothing built while a publish is open outlives it, if the publish rolls back.
- Reclaim no longer races a concurrent begin.
- Float-lane distances saturate to the Int32 range, with NaN → 0.
- Non-finite floats are refused at write with `nonFiniteVector`.
- `notFound` is removed.
- `embedPair` runs inference once.

Test hygiene: the process-wide test lock is held only by the telemetry suites, and a guard test enforces that.

SPEC/INTERFACE 2.22.0.

## 2026-10-16: raw-distance-lossless: float raw distances keep their order in both ports

A float lane's `DenseHit` raw distance is now the f32 distance in lossless
order-preserving integer form in both ports (R-60, SPEC B-13f): Rust no
longer merges distances closer than 1e-4 (it stored the distance × 10 000
truncated), and Swift's raw values for negative dot distances no longer sort
backwards. One encode/decode pair per port; Rust's resident-index
`VectorMatch.distance` rounds like the table scan and Swift. Shared fixture
`Tests/Conformance/float_raw_distance_order.json`, read by both suites.

## 2026-10-16: shadow-reclaim-guard: a building shadow survives reclaim across a reopen

Ruling R-62, both ports. Reclaim keeps every shadow the registry records as
`building`, whichever process began it: writes after a reopen keep routing
into it and are served after publish. Only publish or an explicit abandon
ends it. The per-process open-shadow set and reclaim's cache eviction are
gone. New `buildingShadowGenerations()` / `building_shadow_generations()`
is the method the owning re-embed job is responsible for calling on start to
find an unfinished build; no owner calls it yet, so until one does a building
shadow left by a stopped process keeps taking that model's writes and the
owner's next begin ends it. SPEC 2.20.0 (B-16d), INTERFACE 2.20.0.

## 2026-10-16: storeblockhandle-flake: test lock no longer starves time-limited suites

The Swift StoreBlock suites no longer time out under load: telemetry tests
capture only samples from their own task, and the process-wide test lock
is held only by the telemetry tests that need it.

## 2026-10-16: float-generation-reopen: Rust reads generations from the registry after reopen

After a shadow publish and a cold reopen, the Rust store no longer treats
its empty generation caches as generation 0: float nearest/farthest serve
the current generation, writes land in the serving or building-shadow
generation, and table-scan fallbacks report the real generation. Swift
already behaved this way; both ports carry twin tests.

## 2026-10-16: comment-review-1016: comments describe current behaviour

Weekly comment review sweep in both ports, comment-only: the v7 UNIQUE key
including generation, vecHash-first tie-break order, review and gate labels
removed (test functions lose their label prefixes), misplaced doc blocks
moved, AGENTS.md 0.2.

## 2026-10-16: test-tempdir-cleanup: tests clean up their temp files

Every SynapseKit test removes the temp files it creates, pass or fail, in
both ports: Swift tests run under a `.scratchDirectory` trait (per-case
directory removed in `defer`), Rust tests hold `tempfile::TempDir` guards.
A full Rust run in a fresh TMPDIR leaves 0 entries (it left 53, 31 MB).

## 2026-09-04: SYN-CODE-2: VectorKit is SynapseKit

**Branch:** `rename/synapsekit`

The kit is renamed. The old name collided with Apple's MapKit VectorKit
framework. Both ports, the build graph, and every identifier carrying the
kit name changed: the Swift package, product, and module are `SynapseKit`;
the Rust crate is `synapsekit`; `VectorKitError` is `SynapseKitError`; the
OSLog category, the telemetry metric namespace (`synapsekit.*`) and its
`kit` tag, and the two stored schema-version ledger ids (`SynapseKit`,
`SynapseKitClaims`) follow. The store types (`VectorStore`,
`VectorRepresentationClaims`, `VectorPayload`, ...) keep their names: they
name what they hold, not the kit.

Populated estates carry the two ledger ids as stored rows. GeniusLocusKit's
1.4 → 1.5 migration capsule (`StorageLedgerKitIDMigration`, estate format
V1_5) moves them through PersistenceKit's new `renameSchemaKit(from:to:)`
before this kit's ladder runs, so a renamed store never reads version 0 and
never replays its ladder against a v6 layout (the v5 → v6 rebuild folds every
row's generation to 0 and leaves a duplicate ledger row). `mootx01 upgrade`
is the vehicle.

Entries below this line predate the rename and name the kit as it was.

## 2026-06-28: SECFIX-PUNT-VECTOR: Planned security hardening

**Branch:** `secfix/punt-vector`

Two planned security hardening items implemented across Swift and Rust ports.
Framed as planned data-integrity hardening; both findings were internal to
SynapseKit and required no callers to change.

### F1: MIH itemID-collision: distinct co-item vectors now retained independently

**Surfaces:**
- Swift: `MIHIndex` (`MIHIndex.swift`), `BruteForceIndex` (`BruteForceIndex.swift`)
- Rust: `MIHIndex` (`engine/mih.rs`), `BruteForceIndex` (`engine/brute_force.rs`)

The `vectors` table UNIQUE constraint is `(item_id, vector_index, model_id)`.
Two rows sharing `item_id` but differing in `vector_index` or `model_id` are
distinct records (e.g. multi-vector ColBERT encodings or dual-model indexing).
Prior to this change, MIHIndex keyed its internal structures, the band-hash
posting lists (`SubstringTable`), the code dictionary (`codes`), the
candidate heap (`BoundedMaxHeap`), and the deduplication set, on `itemID`
(a `String`) alone. The second `add()` for a co-item sibling silently
overwrote the first, dropping one vector.

**Fix:** all MIH internals now key on the full `VectorRecordKey`
(`itemID + vectorIndex + modelID + modelVersion`), which is already `Hashable`
and `Comparable` in both Swift and Rust. The `keysByItemID` reverse-lookup
map (used only as a bridge for the old `String`-keyed API) is removed.
`BruteForceIndex` sort tie-break is extended from `itemID ASC` to full
`VectorRecordKey ASC` for conformance parity.

**Tests added:**
- Swift (`MIHIndexTests.swift`): `MIHIndex-same-itemID collision fix` suite,
  four tests covering `add` path, `build` path, co-model-id case, and upsert
  contract (same full key replaces; co-item sibling is not evicted).
- Rust (`engine/mih.rs`): three inline tests,
  `same_item_id_distinct_vector_index_both_survive`,
  `same_item_id_via_build_both_survive`, `upsert_same_full_key_replaces_not_sibling`.
- Both ports: deferred-window integration test (see F2 test section) also
  verifies F1 through the merged-snapshot code path.

### F2: Deferred buffer back-pressure: memory-only pending buffer now bounded

**Surfaces:**
- Swift: `VectorStore` (`VectorStore.swift`)
- Rust: `VectorStore` (`vector_store.rs`)

In memory-only deferred-index mode (no sidecar), `addPayloads` accumulates
records in `deferredPendingRecords` / `deferred_pending_records` and defers
all index rebuilds to `publishResidentIndex`. A caller that never calls
`publishResidentIndex` (or does so only at process exit after a very large
burst) could grow the buffer without bound.

**Fix:** a cap `deferredPendingLimit` (default `50_000`, configurable at
`init` for testing) is checked after each `addPayloads` call in deferred
memory-only mode. When the buffer exceeds the cap, `_flushDeferredPending()`
(`flush_deferred_pending` in Rust) performs an intermediate merge and index
rebuild, clears the buffer, and reseeds `deferredLiveKeys` from the new
snapshot. The deferred window stays open: callers observe no mode change.
The sidecar path is excluded (sidecar writes are already bounded per append).

**Tests added:**
- Swift (`BulkIngestTests.swift`): `deferredBufferBackPressureFlushesAndStaysCorrect`,
  uses `deferredPendingLimit: 100` to trigger three flush events during 300
  records in 50-record batches; verifies all items retrievable at distance 0
  after publish.
- Swift (`BulkIngestTests.swift`): `deferredWindowSameItemIDBothSurvive`,
  verifies F1 fix also holds through the deferred merged-snapshot code path.
- Rust (`tests/bulk_ingest_tests.rs`): `deferred_buffer_back_pressure_bounds_memory`,
  same design, `deferred_pending_limit: 100`, 300 records.
- Rust (`tests/bulk_ingest_tests.rs`): `deferred_window_same_item_id_both_survive`.

### Out of scope: vector sidecar at-rest encryption

Finding noted in the security audit: at-rest encryption of the `.vec` sidecar
belongs to the planned encryption feature track (coordinated with CorpusKit
and GeniusLocusKit key management). Not attempted in this fix. The audit note
is preserved in `the maintainer security audit (SynapseKit)`.


## Earlier entries, moved from SYNAPSEKIT_INTERFACE.md on 2026-11-11

### 5.3.4 -- 2026-11-09

PATCH (conformance fix; no surface change). Rust commit observation moves
the membership epoch of a model whose registry the store has not read, so a
cold store's session-staged shadow write can make an in-flight HNSW rebuild
or load abandon its install under the B-13h install guard (SPEC 5.3.4,
B-16a / B-13h, S-447). No signature change; Swift is unchanged.

### 5.3.3 -- 2026-11-09

PATCH (behaviour fix; no signature change). `upsertContainerVector` /
`upsert_container_vector` runs as a one-element `writeContainerVectors` /
`write_container_vectors` transaction: a span generation change during the
call refuses it and writes no row (SPEC 5.3.3, S-445).

### 5.3.2 -- 2026-11-08

PATCH: Correct float nearest and farthest metric signatures and tie ordering,
and clarify that admitted nearest reads use the serving-generation table scan.

### 5.3.1 -- 2026-11-07

PATCH (conformance fix; no surface change). Nearest and farthest float matches
carry the generation of the rows that answered; resident indexes and graphs
built under another generation are not served (SPEC B-13h).

### 5.3.0 -- 2026-11-05

MINOR (additive). Shadow mutation transactions, their participants and the
session payload route are listed in both ports with their errors, caller
preconditions and post-commit publication sequence (SPEC B-16e, S-293).

### 5.2.1 -- 2026-11-04

PATCH (conformance fix; no surface change). `findNearest` / `find_nearest`
states that every match carries the generation of the rows the serving index
was built from, including during an open publish flip (SPEC B-3a). Both ports
correct in-flip tagging from the cached generation. Swift restores binary
read-through without the nested-transaction refusal introduced by shared-handle
recovery and resolves delete-notification addresses as Rust does, so a delete
resolved to a non-serving-generation row drops no serving float or HNSW lane;
unresolved deletes take the conservative path. No signature, error case, data,
schema or format change. Version kept equal to
SYNAPSEKIT_SPEC 5.2.1.

### 5.2.0 -- 2026-11-04

MINOR (both ports; no signature change; S-288). Abandon retains the issued
shadow number in the registry as `abandoned` for forward-only non-reissue,
including across reopen; SPEC B-16d states the pre-5.2.0 limitation. No column,
table or format change and no conversion (R-287).

### 5.1.0 -- 2026-11-03

MINOR (additive, both ports; no signature, error case, data, schema or
sidecar-format change; ruling R-313). `publishResidentIndex` /
`publish_resident_index` states its outcome: it returns success only once the
rebuilt resident state is installed, and a publication that fails after it took
the window leaves the handle owed, so the next call rebuilds from the committed
rows and never returns early on an empty window while owed. A failure keeps the
owed mark and throws the `SynapseKitError` it raised. `addPayloads(_:into:)` /
`add_payloads_into` states that rows written through a caller-supplied row store
install their resident state from commit notifications after the outermost
commit, not at staging. Behavioral contract: SPEC B-3a and B-3f. A publish made
inside the caller's own open transaction is a documented caller error (R-315):
SynapseKit does not detect or defer it, and `publishResidentIndex` states each
backend's outcome (Swift SQLite throws a storeUnavailable wrapping the backend's
transactionConflict; Swift InMemory, Rust SQLite and Rust InMemory nest and may
install uncommitted rows; PostgreSQL reads a committed snapshot on its own
connection). Live recovery of a shared handle (SPEC B-3a) preserves the existing
cumulative count of `peakShadowStorageBytes` / `peak_shadow_storage_bytes` and its
committed shadow staging accounting; recovery does not reset it. The
`peakShadowStorageBytes` entry is corrected to the shipped behaviour: publish does
not reset the count (it is cleared by the next begin or an abandon). Version kept
equal to SYNAPSEKIT_SPEC 5.1.0.

### 5.0.4 -- 2026-10-28

PATCH (statement of fact): the dependency lists are corrected to the manifests.
The Rust list is the six `[dependencies]` of `rust/Cargo.toml`, with
substrate-types a dev-dependency used only by a `#[cfg(test)]` pin; the Swift
list (absent before) is the six packages `Package.swift` declares, with
SubstrateTypes a Rust dev-dependency only, not a Swift one, and the system modules including
Darwin or Glibc (conditional). The FloatSimHash projection is named as
SubstrateML's (`SUBSTRATEML_SPEC.md`), not SubstrateLib's, in the provider
section and the surface table. No signature, error case, data, schema, behaviour
or Swift or Rust surface change. Version kept equal to SYNAPSEKIT_SPEC 5.0.4.

### 5.0.3 -- 2026-10-25

PATCH (wording only): team attribution is removed from the front matter
description and from the historical changelog entries of this document. Each
version heading, dated fact, ruling and finding ID, and entry is unchanged. No
signature, error case, data, schema, behaviour or Swift or Rust surface change.
Version kept equal to SYNAPSEKIT_SPEC 5.0.3.

### 5.0.2 -- 2026-10-25

PATCH (B-3b/B-3e conformance fixes, both ports): no new public API, signature
or error case, and no schema, storage-key, generation or sidecar-format change.
- One `addPayloads` / `add_payloads` batch keeps only its last binary revision
  at each logical position (itemID, vectorIndex, modelID), including when the
  revisions share a model version. Both immediate resident paths and the deferred
  sidecar append receive this final-only batch, after original-input finite
  validation and final-kind filtering. Original-input telemetry, distinct indices
  and models, shadow routing and amortised maintenance are unchanged.
- Rust's immediate sidecar path retires every resident full key at a replaced
  logical position and counts only new logical positions, matching Swift even
  when the model version changes between calls.
- These corrections close both conformance gaps recorded in 5.0.1 below; they
  do not change the B-3b/B-3e contract. Immutable old-code 5.0.1 fixtures in both
  ports prove the existing open validation rejects a two-live-slot sidecar
  against its one-row authoritative table and rebuilds once to the final revision.
  No stored-row rewrite or upgrade step is needed.
Paired with SYNAPSEKIT_SPEC 5.0.2.

### 5.0.1 -- 2026-10-25

PATCH (conformance fix, Rust only): no signature changed and no error case added.
- `addPayloads` / `add_payloads`, Rust: the batch merge replaces by logical position
  (itemID, vectorIndex, modelID) whatever model_version the resident slot carries,
  as Swift already does (SPEC B-3e). The immediate memory-only write, the full
  deferred publish and the memory-only back-pressure flush all take this path. The
  immediate memory-only write's live binary count counts new logical positions, so
  a revision of a resident position is not a new live slot.
- No data, schema, storage-key or stored-state change. Version kept equal to
  SYNAPSEKIT_SPEC 5.0.1.
- Known gaps, report-only, not fixed in 5.0.1 (SPEC B-3b and B-3e defects, not
  new contract): in both ports one immediate `addPayloads` / `add_payloads` batch
  that carries more than one revision of the same logical position does not keep
  only the last; and Rust's immediate sidecar path (the immediate branch of
  `add_payloads_into`) still replaces by full `VectorRecordKey`, where Swift
  collects stale slots by logical position. The stored authoritative row keys on
  logical position plus generation. The follow-up synapse-logical-position-writes
  (5.0.2) fixes both in both ports, red-first, with a reopen regression on a
  sidecar the old code wrote.

### 5.0.0 -- 2026-10-25

MAJOR (BREAKING, Rust only; ruling 2026-10-25, S-101 option 1): no
Swift signature changed.
- `VectorPayloadInput.filed_at_unix_secs` is renamed `filed_at_ms`, and so is the
  `filed_at_unix_secs` parameter of `add_ri_representation`, `add_vector`,
  `add_vectors`, `add_payload`, `write_container_vectors` and
  `upsert_container_vector`. No old name is kept and no guard, conversion
  or upgrade is added: a Rust caller renames the field or argument.
- The value was always epoch milliseconds; the name now says so. `filed_at_ms` is
  `i64` Unix epoch milliseconds, matching PersistenceKit's `TypedValue::Timestamp`,
  and is stored as ISO8601 TEXT at millisecond precision. `StoredVector.filed_at`
  and the `filed_at` storage key are unchanged.
- No data, schema or behaviour change. Version kept equal to SYNAPSEKIT_SPEC 5.0.0.

### 4.6.1 -- 2026-10-24

PATCH (behaviour note, synapse-clear-hnsw-parity): no signature changed.
- `clearAllHNSWIndices` / `clear_all_hnsw_indices`: both ports keep the
  per-model live float counts the HNSW threshold check reads (Rust cleared them;
  SPEC B-13d 4.6.1 carries the behaviour). The port-difference wording is gone
  from the entry in "Float-lane residency and HNSW maintenance" and from the
  2.19.0 changelog entry, and the entry says no product code calls the clear:
  the dreaming maintenance seam rebuilds and compacts and has no clear method,
  and an embedding-basis change goes through `publishShadowGeneration` /
  `publish_shadow_generation`. Version kept equal to SYNAPSEKIT_SPEC 4.6.1.

### 4.6.0 -- 2026-10-24

MINOR (public-surface and behaviour change, both ports, synapse-scan-perf items
7 and 8). The SPEC 4.6.0 note carries the behaviour; this entry lists the
surface.

- `ResidentVectorArray`, both ports: new `modelRuns(for:)` / `model_runs`,
  `modelScanSlotCount(for:)` / `model_scan_slot_count`, `isFragmented` /
  `is_fragmented()`, `buildPartitions(keys:)` / `build_partitions`,
  `extendPartitions(_:keys:from:)` / `extend_partitions` and `compacted()`,
  and the constants `kModelRunFloor` / `MODEL_RUN_FLOOR` (64) and
  `kModelRunSlotsPerRun` / `MODEL_RUN_SLOTS_PER_RUN` (32). Removed:
  `partitionRange(for:)` / `partition_range`. `buildPartitions` /
  `build_partitions` moves from `ResidentArrayStore` to `ResidentVectorArray`,
  and the `extendingPartitions` / `shrinkingPartitions` helpers are gone (a
  tombstone stays inside its run).
- `ModelPartitionEntry` is a run: a model and a range of consecutive slots,
  with runs that tile the array. The Swift and Rust shapes are unchanged.
- Rust `engine::resident::model_major_order` and the public module
  `engine::float_scan`; Swift's counterparts are `internal`.
- `kVecVersion` / `VEC_VERSION` is 0x0004. An earlier sidecar is rejected and
  rebuilt from the table at open.
- Test seam: `setFloatScanPageRowsForTesting` (Swift `internal`) /
  `set_float_scan_page_rows_for_testing` (Rust, `cfg(test)` or `test-support`).
- `findNearestFloat` / `find_nearest_float` and the admitted overload run the
  paged table scan of SPEC B-13i when no resident index answers; they throw
  `storeUnavailable` / `StoreUnavailable` when the serving generation does not
  settle in three attempts. No signature changed.
- The install-guard paragraph of "Float-lane residency and HNSW maintenance"
  says a query-path HNSW load that a publish flip overlaps installs no graph,
  the exact index answers and the next query loads the persisted graph (SPEC
  B-13h), and names its gates in both ports. Behaviour note only; no
  signature changed. Version kept equal to SYNAPSEKIT_SPEC 4.6.0.

### 4.5.1 -- 2026-10-24

PATCH (behaviour note, synapse-batch-size-tag, K-358): no signature changed and
no error case added. § 8 says `batch_size` on
`synapsekit.index.batch_insert_latency_ms` is the number of inputs the batch
call was given; for `addPayloads(_ batch:)` / `add_payloads` that is every
input, the rows routed into a model's building shadow generation as well as the
serving rows. Rust already tagged the whole batch; Swift tagged the serving rows
only and now tags the whole batch. The Rust emit-site list names `add_payload`
and `add_vectors`, which emit as the table lists. Version kept equal to
SYNAPSEKIT_SPEC 4.5.1.

### 4.5.0 -- 2026-10-24

MINOR (behaviour note, synapse-swap-rebuild-retry, K-351, R-254): no signature
changed and no error case added. `publishShadowGeneration(modelIDs:)` /
`publish_shadow_generation` gains the swap-retry paragraph: a model's HNSW
rebuild the SPEC B-13h install guard abandons is retried, three attempts in
all, each taking a fresh flip epoch and membership stamp before its table read;
the first attempt that is not abandoned ends the retry, an attempt's error ends
the call, and only when all three abandon does the call return with no graph
installed or persisted, the exact index answering the model's queries; a later
standalone `rebuildHNSWIndex(for:)` / `rebuild_hnsw_index` or the model's next
swap may still build one. The install-guard paragraph says `rebuildHNSWIndex(for:)` /
`rebuild_hnsw_index` makes one attempt and a swap's rebuild is retried. The
retry is internal to the publish in both ports; no public API is added. Version
kept equal to SYNAPSEKIT_SPEC 4.5.0.

### 4.4.1 -- 2026-10-24

PATCH (behaviour note, synapse-install-guard-gates, K-383, K-384): no surface
changed and no error case added. The "Resident memory admission" paragraph
says a float index's charge is also released when its build ends without
caching it, and names the cases SPEC § 12 lists, including the SPEC B-13h
install-guard abandon of a build whose table read a serving float write or a
float-lane drop overtook (K-383). The Rust install-guard gate 7
(`exact_build_keeps_interleaved_write`) drives a real `add_payload` into the
exact build through a test-only seam (K-384); no public API is involved. Both
ports. Version kept equal to SYNAPSEKIT_SPEC 4.4.1.

### 4.4.0 -- 2026-10-22

MINOR (behaviour note, synapse-write-mirror, K-352, K-350, R-253): no surface
changed and no error case added. The `addPayload` / `add_payload` entry says
the mirror applies the row the table holds at the key after the commit, so the
resident lanes follow the commit order (SPEC B-13h mirror order), and that a
write leaving a row of another kind at a key leaves nothing of the old kind
serving it (SPEC B-13h change of kind). The `addPayloads` / `add_payloads`
entry says the float lane drops for every model with a serving row of any kind
in the batch and that positions the batch leaves non-binary retire their binary
slots. The `addVectors` / `add_vectors` entry says a serving batch drops the
model's float lane. The `writeContainerVectors` / `write_container_vectors`
entry says its serving upserts retire binary slots and drop the float lane of
their models. Both ports. Version kept equal to SYNAPSEKIT_SPEC 4.4.0.

### 4.3.1 -- 2026-10-22

PATCH (behaviour note, synapse-exact-build-race, K-349, K-348): no surface
changed. The "Float-lane residency and HNSW maintenance" install-guard
paragraph names the query-path build of the exact float index inside
`findNearestFloat` / `find_nearest_float` and `findFarthestFloat` /
`find_farthest_float`: a build whose table read a serving float write or a
float-lane drop overtook installs nothing, holds no resident-memory charge, and
the query answers from the table scan (SPEC B-13h). Swift installed such a
build, so a row deleted during it stayed served below the HNSW threshold; it no
longer does. Rust holds the store lock from read to install and was not
exposed. The Rust install-guard gate names now match their Swift twins
(K-348). Version kept equal to SYNAPSEKIT_SPEC 4.3.1.

### 4.3.0 -- 2026-10-22

MINOR (behaviour note, synapse-shadow-write-lanes, R-251, K-345): no surface
changed. The `addPayloads` / `add_payloads` entry says the Float32 lane drops
the lane of every model with a serving float row in the batch, and gains a
shadow-rows bullet: a row routed into a model's building shadow generation
lands in the table only and touches no resident structure of the serving
generation (SPEC B-16a). Swift already behaved this way. In Rust, a float
batch into a model's shadow dropped the serving model's float index, HNSW
graph and live count and bumped its membership epoch; it no longer does.
Version kept equal to SYNAPSEKIT_SPEC 4.3.0.

### 4.2.0 -- 2026-10-22

MINOR (behaviour note, both ports, synapse-hnsw-build-race, K-330): no
signature change. "Float-lane residency and HNSW maintenance" gains the SPEC
B-13h install guard: a rebuild (`rebuildHNSWIndex(for:)` /
`rebuild_hnsw_index`) or the query-path load inside `findNearestFloat` /
`find_nearest_float` whose table read a serving float write or an HNSW lane
drop overtook abandons its install, installs and persists nothing, and leaves
the next qualifying query to load; a load installs only when no graph is
resident (Rust already did; Swift installed unconditionally). Before this, a
write between the read and the install was missing from the served graph and
a deleted row stayed a served node. The existing public
`rebuildHNSWIndex(for:)` / `rebuild_hnsw_index` signatures, previously absent
from this document, are listed with the HNSW maintenance methods. Version kept
equal to SYNAPSEKIT_SPEC 4.2.0.

### 4.1.1 -- 2026-10-22

PATCH (code moves to the documented contract, synapse-batch-hnsw-drop, K-328):
no surface change. The `addPayloads` / `add_payloads` entry already states
that the model's HNSW lane is dropped with its float index. Rust did so under
every residency hint; Swift did so only under `.ramResident`. Swift now drops
the lane under every residency hint, so under `.diskBacked` a resident graph
no longer survives a batch that replaced its rows. Version kept equal to
SYNAPSEKIT_SPEC 4.1.1.

### 4.1.0 -- 2026-10-22

MINOR (behaviour change, both ports, synapse-hnsw-mirror-resident, K-325): no surface
change. Behaviour note on `addPayload` / `add_payload`: while an HNSW graph is
resident for the model, a float32 write, a replaced vector included, is
inserted into that graph whether or not the model's float index is built
(SPEC B-13h, graph membership follows every write). A single write made after
`publishShadowGeneration` and before the next float query is now served by
that query. The entry also corrects its int8 sentence, which called float32
table-only. `addPayloads` / `add_payloads` is unchanged. Version kept equal to
SYNAPSEKIT_SPEC 4.1.0.

### 4.0.0 -- 2026-10-22

MAJOR (public Rust method removed, R-240, K-320): `VectorStore::delete_payload`
is removed from the Rust port, with its § 3 entry, its parity-table row and
the § 7 exception. Nothing called it. The path to use is
`deleteVectors(keys:)` / `delete_vectors` with one `VectorExactKey`, which
deletes the same `(item_id, vector_index, model_id)` rows in both ports, so
every `VectorStore` method in § 3 now exists in both ports. Earlier changelog
entries that name `delete_payload` are history and stay.

### 3.2.0 -- 2026-10-22

MINOR (documentation, no code, R-239): the `destroyAllVectors` /
`destroy_all_vectors` entry names GeniusLocusKit's `destroy()` as the one
composed caller allowed, because retiring the estate proves exclusive
ownership of its vector store. Signatures unchanged; the prohibition for every
other composed path stays as written.

### 3.1.0 -- 2026-10-20

MINOR (behaviour change, both ports, R-161): `addPayloads` / `add_payloads`
drops each affected model's HNSW lane with its float index. The next
qualifying `findNearestFloat` / `find_nearest_float` reloads persisted
topology with every batch row (SPEC B-13h). Below `hnswThreshold`, search
output remains identical to sequential `addPayload` calls; HNSW results
are approximate for either write path, with every batch row a graph member.
The `findNearestFloat` description states the serving-generation membership
of the graph served after a persisted-topology load. Signatures are unchanged.
Version kept equal to SYNAPSEKIT_SPEC 3.1.0.

### 3.0.1 -- 2026-10-19

Version kept equal to SYNAPSEKIT_SPEC 3.0.1 (R-2 pair). No surface change: the
VectorStore schema 5->6 hop gains its PostgreSQL step in both ports, so a v5
PostgreSQL estate opens at v7 instead of failing `MigrationFailed(6)`. The
behaviour is specified in SPEC (Schema v6).

### 3.0.0 -- 2026-10-17

MAJOR: the public VectorStore initializers are removed from the public surface.
SPEC § 11, direct construction is test-only. § 2: Swift `VectorStore.init(storage:...)`
is `internal` (reached from tests through `@testable import SynapseKit`); the
Rust `new`, `new_with_threshold`, `new_with_deferred_limit`, `new_no_sidecar`,
`open`, `open_with_hnsw_threshold` and `with_resident_memory_ledger` compile
only under `cfg(test)` or the `test-support` feature, enabled by consuming
crates in `[dev-dependencies]` only. `shared(for:sidecarURL:)` / `shared_for` /
`open_shared` are the only public way to a store. § 2 and § 3 state that a
`Storage` conformer used with the lookup must be a reference type, one
instance per estate, because the registry keys on instance identity.
`defaultSidecarURL` / `default_sidecar_path` now point at the lookup's sidecar
argument. § 7: the constructor rows mark the forms test-only.

### 2.25.0 -- 2026-10-17

`VectorStore.findByKeyword` / `find_by_keyword` matches the query
literally: `%`, `_` and `\` are ordinary characters (SPEC B-7 2.25.0).
Signatures unchanged; behaviour change.

### 2.24.1 -- 2026-10-17

Version kept equal to SYNAPSEKIT_SPEC 2.24.1, whose § 12 now states there is no
per-estate cap because `EstateConfiguration` carries none (PersistenceKit
removed `residentIndexBudget`). No interface change.

### 2.24.0 -- 2026-10-16

SPEC § 12, process-wide resident memory admission (multi-estate-mount). § 2:
Swift `VectorStore.init` gains `residentMemoryLedger: ResidentMemoryLedger = .shared`;
Rust gains `VectorStore::with_resident_memory_ledger(self, &'static ResidentMemoryLedger)`.
The float-index admission gate charges that ledger instead of the estate's
`residentIndexBudget`; `evictFloatIndices` / `evict_float_indices` releases the
evicted charges. § 7: the constructor concordance row names both.

### 2.23.0 -- 2026-10-16

SPEC § 11, one store per storage. § 2 and § 3: `VectorStore.shared(for:sidecarURL:)`
(Swift, `any Storage & AnyObject`, returns the actor) / `VectorStore::shared_for`
(Rust, returns `Arc<VectorStore>`), the lookup that returns the same store for
every caller with the same storage instance. § 4: `SynapseKitError` gains
`storeConfigurationMismatch(String)` / `StoreConfigurationMismatch(String)`,
thrown when a second opener asks for a different sidecar; sidecars are compared
as lexically normalised absolute paths in both ports. § 2 and § 3:
`VectorStore::open_shared` (Rust), the schema-opening shared counterpart of
`open`; Swift has no schema-opening constructor and no twin. § 7: the concordance
gains the lookup row and the error row lists eight cases. The constructors stay
public in this version and become non-public in a later one.

### 2.22.0 -- 2026-10-16

SPEC B-13g. § 4: `SynapseKitError` gains `nonFiniteVector(String)` /
`NonFiniteVector(String)`, thrown by every float write before any row is
written, with a table of the writes and what each checks; the never-raised
`notFound` / `NotFound` is removed. The § 4 enum listings now show all seven
cases (`embedFloatVocabMiss` / `EmbedFloatVocabMiss` was missing). Behaviour
changes: a non-finite container coefficient throws `nonFiniteVector` (was
`ContainerVectorError.invalidVector` in Swift, `InvalidPayload` in Rust), and a
non-finite `addRIRepresentation` vector throws `nonFiniteVector` (was
`invalidPayload`). § 7 concordance row updated.

`writeContainerVectors(_:now:)` / `write_container_vectors` check the span
generation inside the batch's transaction: a span generation that is not the
serving one, including one retired by another store on the same storage, rolls
the whole batch back and throws `generationChanged` (Rust: `InvalidPayload`).
This supersedes the 2.15.0 note that the generation is "checked again after
the commit".

`VectorMatch.distance` on the float lane saturates to the Int32 / `i32` range
and maps NaN to 0, in both ports and on every float path (exact index, table
scan, HNSW graph, RI representation); the `VectorMatch` field comments say so.

`rebuildHNSWIndex(for:)` / `rebuild_hnsw_index` called while a
`publishShadowGeneration` / `publish_shadow_generation` flip is open changes
nothing: neither the resident graph nor the persisted `hnsw_graph` rows. The
publish rebuilds every model it swaps once its flip commits; if another
publish's flip is still open at that moment, that rebuild is skipped too, and
the swapped models answer by exact scan until the next rebuild.

### 2.21.1 -- 2026-10-16

`FloatSimHashEmbeddingProvider` lists the `embedFloat` / `embed_float` and
`embedPair` / `embed_pair` it implements. Both ports implement `embedPair` /
`embed_pair` with one call of the inference closure; the protocol default
calls it once for each lane. Signatures are unchanged.

### 2.21.0 -- 2026-10-16

R-60, SPEC B-13f. Added a § 2 `DenseHit` section. New in both ports:
`DenseHit.encodeFloatDistance(_:)` / `DenseHit.decodeFloatDistance(_:)` and
`DenseHit::encode_float_distance` / `DenseHit::decode_float_distance`, the
order-preserving lossless encoding every float `rawDistance` uses; Swift adds
`DenseHit.init(key:floatDistance:metric:)`. `floatDistance` / `float_distance()`
and `jaccardDistance` / `jaccard_distance()` decode through them. The Rust float
raw distance was the distance × 10 000 truncated; it is now the encoded f32, and
Rust's resident-index `VectorMatch.distance` rounds the decoded distance like the
table scan and the Swift port. `VectorMatch.distance` keeps its × 10 000 scale.
`VectorMatch.distance` for the float lane is described as the metric's distance
(cosine, L2 or dot) × 10 000, rounded, not cosine only.

### 2.20.0 -- 2026-10-16

- § 3: added `buildingShadowGenerations()` / `building_shadow_generations()`,
  the registry-backed list of building shadows the owning re-embed job is
  responsible for reading on start to find an unfinished build after a reopen.
  No owner calls it yet; until one does, the owner's next begin ends the
  shadow (SPEC B-16d, R-62).
- § 3 `reclaimSupersededGenerations` / `reclaim_superseded_generations`: keeps
  every `building` shadow, including one begun before a reopen, in `vectors`
  and `hnsw_graph`. Before this version it deleted a building shadow the
  current process had not begun.
- § 3 `beginShadowGeneration`: states that a second begin abandons the existing
  building shadow (deleting its rows) before allocating the next generation.

### 2.19.0 -- 2026-10-14

Brought into line with the code in both ports. Corrections:

- Front matter and § 2 `VectorStore`: the schema is v7 (it said v2 and v4).
  The `vectors` table lists the `generation` column, the four-column UNIQUE
  key `(item_id, vector_index, model_id, generation)`, the v6 and v7 indices,
  and the `hnsw_graph` and `vector_generations` tables. The Swift initializer
  carries `deferredPendingLimit` and `hnswThreshold`; the Rust constructor list
  is complete (`new` takes a sidecar path).
- § 3: the shadow-generation methods, `peakShadowStorageBytes` and
  `lastServedGraphGeneration` are in both ports; the "Swift only" labels and
  the 1.8.0 entry's statement that the Rust port was a follow-up no longer
  hold. Rust signatures added.
- § 3 `findNearest`: the Swift `metric:` parameter (default Hamming) and Rust
  `find_nearest_with_metric` are stated.
- § 7: `SynapseKitError` has seven cases, not four. The intro's "six public
  types, one parity delta" is replaced by an accurate statement and a parity
  table: `delete_payload` is the only Rust-only store method; `findNearest` /
  `find_nearest_with_metric`, `addPayloads(_:into:)` / `add_payloads_into` and
  `writeSpanVectors(_:filedAt:)` / `write_span_vectors_batch` and the
  admitted `findNearestFloat(…acceptingItemID:)` /
  `find_nearest_float_accepting` differ in name or shape only; the
  constructor forms differ. `delete_payload` deletes the rows at one
  `(item_id, vector_index, model_id)` position across model versions and
  generations (the entry named one row), and the Swift path to it is
  `deleteVectors(keys:)`. The entry no longer says `delete_vector` works at
  the item level: it deletes only `vector_index` 0.
- Front matter: the conformance range is C-1…C-15 with C-12a and C-SIG, as the
  SPEC § 7 defines it (it said C-1…C-14).
- § 7 engine types: `MIHBandCount` has four cases `m4/m8/m16/m32`
  (`M4…M32`); `DenseIndex` requires `kind`, `build`, `search`, `add`,
  `remove`; Swift `BruteForceIndex` and `MIHIndex` are actors;
  `ResidentVectorArray` is the kind-tagged array behind every index;
  `MaxSimScorer.score` takes Engram token maps in both ports. The Swift
  `DenseIndex.kind` is a synchronous property; `build` is `async` and
  `search`, `add`, `remove` are `async throws`.

Additions (both ports, existing code now documented): `VectorExactKey`,
`deleteVectors(keys:)` / `delete_vectors`, `reconcileModelVectors` /
`reconcile_model_vectors`, `abandonShadowGeneration` /
`abandon_shadow_generation` (own entry), `servingGeneration(for:)` /
`serving_generation`, `evictFloatIndices`, `clearAllHNSWIndices`,
`rebuildAllHNSWIndices`, `compactHNSWTombstones(for:)`,
`compactAllHNSWTombstones` (Rust snake_case twins), `centroidContributions` /
`centroid_contributions`, `strictSpanVectorSnapshot` /
`strict_span_vector_snapshot` and `revalidatesStrictSpanVectorSnapshot` /
`revalidates_strict_span_vector_snapshot`, and the signatures of
`addRIRepresentation` / `findNearestRIRepresentation`. The Rust-only test and
observability accessors are listed as instrumentation, not contract.

New entry detail stated from the code:

- `reconcileModelVectors` / `reconcile_model_vectors` works at one generation:
  Swift the write generation (the open shadow, else serving), Rust always the
  serving generation. Rows at other generations are never deleted. The
  divergence is stated in the entry as an open port-parity defect.
- `centroidContributions` / `centroid_contributions`: the space ID format,
  the result order (item ID, space ID, vector index) and the errors (Swift
  `ContainerVectorError.invalidVector` / `.generationChanged`, Rust
  `InvalidPayload`). A row with no integer `kind` is skipped, not rejected;
  the field checks run before the serving-generation filter, the payload,
  scale and span checks after it; an unknown kind is checked before the filter
  in Swift and after it in Rust (port difference).
- `abandonShadowGeneration` / `abandon_shadow_generation`: a model with zero
  deleted rows is left out of the returned map in both ports.

### 2.17.2 -- 2026-10-13

Changelog wording: process references removed. No contract change.

### 2.17.1 -- 2026-10-12

Combines the entries of two development lines (one to 2.13.0, the other to 2.17.0). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, newest date first. Reconciled: addPayloads keeps the first line's single form with an optional row store, which also serves the second line's two call shapes.

### 2.17.0 -- 2026-10-09

Additive, both ports (SPEC B-13e): `HNSWIndex.buildBulk(_:threads:)` / `HNSWIndex::build_bulk(items, threads)`, the parallel deterministic bulk build that `rebuildHNSWIndex` / `rebuild_hnsw_index` and `HNSWIndex.compact` / `HNSWIndex::compact` now use; the constant `hnswBuildBatch` / `HNSW_BUILD_BATCH` (256); `hnswDefaultBuildThreads()` / `default_build_threads()`. `HNSWIndex` gains a row in the engine-types concordance. No existing signature changes.

### 2.16.0 -- 2026-10-08

`VectorStore.writeSpanVectors(_ writes: [SpanVectorWrite], filedAt:)` / `write_span_vectors_batch(&[SpanVectorWrite], filed_at)`, additive, both ports: several items' complete span sets (`SpanVectorWrite(itemID:modelID:modelVersion:spans:)` / `SpanVectorWrite { item_id, model_id, model_version, spans }`, exported from the crate root) replaced in one storage transaction, all or nothing, each exactly as the single-item `writeSpanVectors(itemID:modelID:modelVersion:spans:filedAt:)` / `write_span_vectors`, which is now the one-item case of the batch. Every span set is validated before any row is touched.

### 2.15.0 -- 2026-10-08

`VectorStore.writeContainerVectors(_:now:)` / `write_container_vectors(&[ContainerVectorWrite], filed_at_unix_secs)`, additive, both ports: a batch of container-vector writes (`ContainerVectorWrite.upsert(nodeID:spanModelID:spanGeneration:revision:modelVersion:coefficients:)` / `.delete(nodeID:spanModelID:spanGeneration:revision:)`; Rust `ContainerVectorWrite::{Upsert, Delete}`, exported from the crate root) applied in one storage transaction, all or nothing. Each write has exactly the effect of `upsertContainerVector` / `deleteContainerVector`. An empty or non-finite upsert throws `invalidVector`, a span generation that is not the serving one throws `generationChanged` (Rust: `InvalidPayload`), checked before any row is written and again after the commit.

### 2.14.0 -- 2026-10-08

`VectorStore.addPayloads(_:into:)` / `add_payloads_into(batch, row_store)`: `addPayloads` with the durable `vectors` upserts issued through the caller's row store, so a caller that commits a chunk of derived rows as one transaction passes `txn.rowStore` / `txn.row_store()` and the vector rows join that commit. `addPayloads(_:)` / `add_payloads` delegate to it with the store's own row store; behaviour is otherwise identical. Additive, both ports.

### 2.13.0 -- 2026-10-08

`VectorStore.addVectors(_:modelID:modelVersion:filedAt:)` / `add_vectors(items, model_id, model_version, filed_at_unix_secs)`: the batched binary Engram write (SPEC B-3e), additive, both ports; the Rust port gains it to match the Swift one. The resident-array cell (`ResidentArrayCell` / `ResidentCell`), `ResidentArrayStore.residentCell` / `resident_cell()` and `BruteForceIndex.follow` are added so the store appends without copying the array. Rust `BruteForceIndex::array()` now returns `ArrayView<'_>`, which derefs to `ResidentVectorArray` (it returned `&ResidentVectorArray`); the Swift `BruteForceIndex.currentSnapshot()` is unchanged.

### 2.13.0 -- 2026-10-05

`addPayloads(_:into:)` / `add_payloads_into`: the
batch's table rows go through a given row store (a caller's block handle,
PERSISTENCEKIT_SPEC B-2a). Every VectorStore block (replace, reconcile, delete,
span-vector write, shadow publish, HNSW persist) writes through its own handle
in both ports; the Rust ones are `Storage::transaction` blocks (the bracket API
is gone).


### 2.12.0 -- 2026-10-01

`VectorStore.vectors(forItemIDs:modelID:vectorIndex:)` / `vectors_for_item_ids(item_ids, model_id, vector_index)`: the batched payload read (SPEC B-4a), additive, both ports. The recall back-fill reads every candidate's engram and float payload through it.

### 2.11.0 -- 2026-09-29

`findNearestFloat(probe:modelID:limit:metric:)` / `find_nearest_float(probe, model_id, k, metric)`: the `metric` parameter is documented (Swift default `.cosine`; Rust explicit). The HNSW graph answers cosine requests only; an L2 or dot request at or above the HNSW threshold takes the exact `FloatBruteForceIndex` (SPEC B-13d). No signature change.

### 2.10.0 — 2026-09-29

`FloatMetric.distance(probe:candidate:)` (Swift) / `engine::float_brute_force::float_distance(probe, candidate, metric)` (Rust, now `pub`): the brute-force float index's distance kernel, public so CorpusKit's by-id similarity read scores a stored vector with the same arithmetic the nearest-neighbour search uses. Additive.

### 2.9.1 — 2026-09-28

Removed links to private lab records and lab/test commentary; the contract text is unchanged.

### 2.7.0 — 2026-09-22

Add the public admitted exact nearest-float pair and its conformance boundary.


### 2.6.0 -- 2026-09-20

`VectorStore.schemaDeclaration` / `schema_declaration()` is version 7 and
declares `idx_vectors_item_model_kind_generation` (`vectors`: item_id,
model_id, kind, generation) with a v6→v7 `addIndex` migration. Both ports.

### 2.5.0 -- 2026-09-20
No new public symbols. `ResidentArrayStore.appendDeferred` / `append_deferred`
route through the in-place batch path and `tombstoneDeferred` /
`tombstone_deferred` resolve keys through the store's live-slot index;
`BruteForceIndex.add` / `remove` append and tombstone in place;
`VectorStore.addPayload` / `add_vector` detect replacement through the
live-key map and hand the brute-force index the store's snapshot. Both ports.

### 2.4.0 -- 2026-09-20
`ResidentArrayStore.appendBatchDeferred(records:)` / `append_batch_deferred`;
Rust `BruteForceIndex::replace_array`; Rust `build_partitions` public;
`VectorStore.snapshotForTesting()` / `resident_snapshot_for_testing()`.
`publishResidentIndex` / `publish_resident_index` flush the sidecar once per
window and keep the live-key map across windows. Both ports.

### 2.3.0 -- 2026-09-07
Sidecar generation binding, both ports. New type `GenerationStamp`
(Swift `[String: Int64]`, Rust `BTreeMap<String, i64>`: model_id to
serving_generation). `ResidentArrayStore.rebuild(from:)` becomes
`rebuild(from:generations:)` / `rebuild_from(records, generations)`;
`currentGenerationStamp()` / `generation_stamp()` returns the stamp the
current array was built under. Codec: `writeSidecar(_:generations:to:)` /
`write_sidecar(arr, generations, path)`; `readSidecar(from:)` /
`read_sidecar(path)` and `parseSidecar(_:)` / `parse_sidecar(data)` return
the array and the stamp. `kVecVersion` / `VEC_VERSION` is 0x0003.
`VectorStore` is unchanged at its public surface: `_ensureIndexBuilt` /
`ensure_index_built_locked` compare the stamp as well as the live count.

### 2.2.0 -- 2026-09-07
Added on `VectorStore`, both ports: `reclaimWholeRecordFloatRows()` /
`reclaim_whole_record_float_rows()` (SPEC 2.2.0), returning the deleted
`(floatRows, graphRows)`; the Swift `sidecarRebuildCount` is public (read
only), matching the Rust `sidecar_rebuild_count()`. Additive (MINOR).

### 2.1.0 -- 2026-09-07
Added on `VectorStore` and `VectorRepresentationClaims`, both ports: `kitID` /
`KIT_ID` (the declared ledger id's single source), `formerKitIDs` /
`FORMER_KIT_IDS` (`["VectorKit"]`, `["VectorKitClaims"]`), and
`prepareSchemaLedger(storage:)` / `prepare_schema_ledger(storage)`, which
moves a former-id ledger row to the current id before `migrate(to:)` (SPEC
I-10); a conflicted ledger (rows under both ids) is left in place with one
warning and the call returns, so the estate still opens; only a failed
rename call throws `SynapseKitError.storeUnavailable` / `StoreUnavailable`.
Additive (MINOR).

### 2.0.0 -- 2026-09-05
Int8 payloads are persistable under the ratified quantisation policy (SPEC
§I-4a); `addPayload` / `addPayloads` / `replaceModelVectors` /
`reconcileModelVectors` no longer reject them. The error case
`int8QuantizationPolicyUndefined` / `Int8QuantizationPolicyUndefined` is
removed (BREAKING; MAJOR). Added the encoder span-row surface:
`SpanVectorInput`, `SpanVectorRow`, `writeSpanVectors` / `write_span_vectors`,
`spanVectors` / `span_vectors`, `deleteSpanVectors` / `delete_span_vectors`,
`reclaimRetiredVectorRows` / `reclaim_retired_vector_rows` (both ports). The
Swift test target gains a test-only dependency on SubstrateKernel and the
Rust crate a dev-dependency on substrate-kernel for the shared int8 fixture.

### 1.12.0 -- 2026-09-04
Renamed from VectorKit to SynapseKit. The name VectorKit collides with an Apple private framework in MapKit. All public API surfaces, conformance requirements, and language bindings are unchanged. File renamed from VECTORKIT_INTERFACE.md to SYNAPSEKIT_INTERFACE.md. Additive rename (MINOR).

### 1.11.1 -- 2026-08-26

Hedging-vocabulary sweep (ruling 2026-08-25): normative prose now states facts as facts. No contract change.

### 1.11.0 -- 2026-08-26
Binary-lane search ordering follows SPEC 1.9.0: engines emit
(distance ASC, vecHash ASC, itemID ASC); vecHash is FNV-1a 64 over the
stored vector payload bytes. `VectorMatch.Comparable` is unchanged and
documented as within-estate only: consumers must not re-sort engine
results. No signature changes.

### 1.9.0 -- 2026-08-15

Gate hardening (VEC-SHADOWSWAP-01, Unit A2):
- Updated `reclaimSupersededGenerations()` → `reclaimSupersededGenerations(batchLimit: Int? = nil)`
  (Swift) and `reclaim_superseded_generations(batch_limit: Option<usize>)` (Rust).
  `nil`/`None` = unbounded production path (unchanged behavior). `Some(n)` = bounded
  incremental path: deletes at most `n` superseded rows per model, leaves registry
  'pending-reclaim' intact so a second unbounded pass completes the job.
- Removed `clearFloatIndex(now:)` from Swift `HNSWGraphMaintenance` protocol and
  `EstateHNSWGraphMaintenance` adapter (D-7). The ALPHA cadence manages the float
  index through `publishShadowGeneration` (which rebuilds HNSW coherently inside
  the swap operation): no separate clear duty exists on this seam. Rust
  `HNSWGraphMaintenance.clear_float_index` is retained; it is called at
  `dreaming_cycle.rs:1847` and is not an orphan.
- Removed unexplained defaults from `HNSWIndex.loadFromGraphRows(expectedGeneration:)`,
  `VectorMatch.init(generation:)`, `StoredVector.init(generation:)` (F-5).
  All callers now pass `generation:` explicitly.

### 1.8.0 -- 2026-08-15

Added shadow-generation swap API (VEC-SHADOWSWAP-01, Unit A: Swift only):
- Added `beginShadowGeneration(modelIDs:)`: opens a shadow generation for the given
  model IDs; returns a map of modelID → shadow generation number.
- Added `publishShadowGeneration(modelIDs:)`: atomic flip: serving_generation = shadow_generation
  in one transaction; rebuilds resident structures from new serving rows.
- Added `reclaimSupersededGenerations()`: idempotent delete of superseded vectors and
  hnsw_graph rows; returns map of modelID → rows deleted.
- Added `peakShadowStorageBytes(for:)`: cumulative payload bytes written to the active
  shadow build for a model; 0 before first shadow or after publish.
- Added `lastServedGraphGeneration(for:)`: generation of the HNSW graph that last answered
  a float query; nil until first HNSW-path float query.
- Updated `StoredVector` and `VectorMatch` to carry `generation: Int64` (defaults to 0 for
  pre-v6 rows and never-swapped estates).
- Schema updated to v6: `vectors` UNIQUE constraint now includes `generation`;
  `generation` column added to `vectors` and `hnsw_graph`; `vector_generations` registry
  table and `idx_vectors_model_generation` index added. See SYNAPSEKIT_SPEC.md §1.6.0.
- Rust port (Unit B) is a sequenced follow-up mission.

### 1.7.0 -- 2026-07-20

- Defined `itemID` as canonical Drawer identity for GLK Corpus rows while
  retaining opaque document/passage identities for standalone uses.
- Restricted whole-table `destroyAllVectors` to exclusively owned standalone
  stores; GLK deletion is ownership-scoped.

### 1.6.0 -- 2026-07-16
Seven public-surface gaps closed (verifier pass 2):
- Added `defaultSidecarURL(for:)` / `default_sidecar_path` static factory helper
  to § 3 (returns the `.vectors.vec` sidecar path for a SQLite-backed storage).
- Added `replaceModelVectors(modelID:_:)` / `replace_model_vectors` to § 3 (bulk
  re-embed path: delete-all + plain-INSERT + one index rebuild in one transaction).
- Added `beginDeferredIndex()` / `begin_deferred_index` to § 3 (opens a
  deferred-index window; subsequent writes accumulate without rebuilding indexes).
- Added `publishResidentIndex()` / `publish_resident_index` to § 3 (closes the
  deferred-index window with a single index rebuild from the accumulated snapshot).
- Added `delete_payload` (Rust-only parity delta) to § 3: deletes one
  `(item_id, vector_index, model_id)` row; no Swift equivalent.
- Added `FloatBruteForceIndex` row to the Swift/Rust Concordance: engine types
  table (it was the only public `DenseIndex` conformer absent from the table).
- Updated § 7 intro (was "clean 1:1") to accurately state the six top-level types
  are 1:1 with one method-level parity delta (`delete_payload`). Updated the
  VectorStore concordance row to enumerate the full write-path surface.

### 1.5.0 -- 2026-07-16
Engine-types concordance audit (corrected eight wrong rows in the
Swift/Rust Concordance) engine types table:
- `FloatMetric`: was "2-case (cosine, dotProduct)" → 3-case (cosine, l2, dot).
- `DenseHit`: was "(itemID, distance, laneTag)" → (key: VectorRecordKey, rawDistance: Int32/i32, metric: DenseMetric).
- `LaneTag`: was "3-case (binary, float, unknown)" → 4-case (binaryDense/BinaryDense, floatDense/FloatDense, sparse/Sparse, lateInteraction/LateInteraction).
- `MetadataFilter`: was "itemID set membership" → 2-field struct (modelID, modelVersion) with nil-wildcard accepts() filter.
- `ModelPartitionEntry`: was "(modelID, modelVersion, startOffset UInt32)" → documented actual parity delta: Swift (modelID, modelVersion, range: Range<Int>) vs Rust (model_id, start, end usize; no model_version).
- `MaxSimHit`: was "3-field (itemID, score Float, matchCount)" → 2-field (itemID, score Int/u32; no matchCount).
- `VectorKind`: was "2-case (binary, float)" → 3-case (binary=0, float32=1, int8=2); case name is `float32` not `float`.
- `VectorRecordKey`: was "3-field (itemID, vectorIndex, kind: VectorKind)" → 4-field (itemID, vectorIndex, modelID, modelVersion); no kind field.
Schema table updated from v3 to v4 and the v4 index `idx_vectors_filed_at_item` added.
VectorStore concordance: Swift init updated to include `deferredPendingLimit` parameter; Rust `new` updated to show `sidecar_path` parameter; schema reference updated to v4.

### 1.4.0 -- 2026-07-13
findByKeyword / find_by_keyword: `limit` now counts DISTINCT item ids
(internal row paging): a row-scoped limit shrank sweep windows ~10× on
production ensembles and left the contradiction hunter blind on large
estates. NEW `recentItemIDs(limit:)` / `recent_item_ids`: newest-first
distinct item ids (filed_at DESC, item_id ASC tiebreak), the
probe-enumeration surface for bounded sweeps (contradiction hunter,
VectorSimilaritySignal). Both ports at parity; regression tests pin the
distinct-id semantics on both.

### 1.3.0 -- 2026-06-17
Documented that both ports are backend-agnostic and persist vector state
across a process restart over the on-disk SQLite backend (`SQLiteStorage` /
`persistence_kit::SqliteStorage`): the resident binary array and the Lane D
float lane reconstruct from the durable `vectors` table (or load from a
current `.vec` sidecar) on reopen. This is a conformance requirement
(SYNAPSEKIT_SPEC 1.3.0) gated in both ports. No public API surface change: the
SQLite backend ships in PersistenceKit and `VectorStore` already holds it
behind `any Storage` / `Arc<dyn Storage>`; this records the contract and
closes the Rust conformance-coverage gap. PostgreSQL remains v1.1 (federation).
Additive (MINOR).

### 1.1.0 -- 2026-06-17
Added the float-lane FARTHEST (anti-similarity) retrieval surface:
the `SearchDirection` enum
(`.nearest`/`.farthest`), `VectorStore.findFarthestFloat` /
`find_farthest_float`, and the `FloatBruteForceIndex.searchFarthest` /
`search_farthest` engine method. Farthest ranks the bottom-K by cosine
similarity (largest cosine distance first) (the "find things UNLIKE this"
objective) reusing the SAME cosine and the same item-id-ascending tie-break,
only the sort order inverted. The nearest path (`findNearestFloat`,
`search`) is byte-identical and unchanged. Additive surface (MINOR).

### 1.0.2 -- 2026-06-17
Clarified the Lane D float lane behavior under `addPayloads` and across the
kit: Lane D keeps ONE `FloatBruteForceIndex` per modelID (uniform stride per
model), built lazily per model from that model's float rows. A batch invalidates
only the affected models' indices. This documents the behavior fix that lets an
N-provider corpus query several models' float
rows of differing dimension without shared-stride corruption. Public surface
unchanged (`findNearestFloat`/`find_nearest_float` signatures preserved).

### 1.2.0 -- 2026-06-17
Schema v2 → v3 (the forward-compatible ext-slot contract): added the nullable `.json` `ext` forward-compat slot to the `vectors` table. Both ports; inert in 1.0 (NULL / omitted on insert, never read). Updated the `vectors`-table schema section.

### 1.0.1 -- 2026-06-15
Added `VectorPayload` row to the Swift/Rust Concordance: engine types table. Type exists in both ports; the audit regex missed it because the Swift declaration does not use a keyword the regex tracks (VectorPayload is a plain `public struct`; the gap was solely a missing concordance row).

### 1.0.0 -- 2026-06-14
Established under VERSIONING.md: version number removed from the filename; front matter normalized; baselined at 1.0.0.- **1.10.0 (2026-08-20)**: `findNearest(probe:modelID:limit:metric:)` (metric default .binary(.hamming); Rust `find_nearest_with_metric`); `VectorMatch.score: Double?` (additive); `DenseHit.init(key:jaccardDistance:)` + corrected `jaccardDistance` accessor; `EngramLib.jaccardSimilarities(probe:candidates:)` (Rust twin).



### 2.8.0 — 2026-09-22

RI profile surface and stored-space identity contracts.

### 2.9.0 — 2026-09-22

Existing model-replacement and admitted-read surface used by scoped LSA. Retain defaults. Additive contract.

## Earlier entries, moved from SYNAPSEKIT_SPEC.md on 2026-11-11

### 5.3.4 -- 2026-11-09

PATCH (conformance fix; no surface change). B-16a / B-13h: Rust commit
observation moves the membership epoch of a model whose registry the store
has not read, whatever the write's generation, so a cold store's
session-staged shadow write can make an in-flight HNSW rebuild or load
abandon its install under the B-13h install guard (S-447). No resident
structure changes; Swift is unchanged.

### 5.3.3 -- 2026-11-09

PATCH (conformance fix; no surface change). The single container upsert
(`upsertContainerVector` / `upsert_container_vector`) is the one-element
case of the container batch, so it is all or nothing as the batch is: a
write refused for a span generation change writes no row (S-445, both
ports).

### 5.3.2 -- 2026-11-08

PATCH: Correct float nearest and farthest metric descriptions and signatures;
clarify that admitted nearest reads use the serving-generation table scan.

### 5.3.1 -- 2026-11-07

PATCH (conformance fix; no surface change). B-13h binds resident float lanes
to the generation of their rows and scopes recovery invalidation, retaining
unaffected models' lanes and membership epochs. The Rust exact-build delete
gate lands the real delete through a test-only seam after its mutation begins;
this is a test-harness change with no behaviour change.

### 5.3.0 -- 2026-11-05

MINOR (additive). B-16e defines shadow mutation transactions, their admission,
participants, commit-only effects and refusals. S-293 carries the S-288 limit
for owned clear. The INTERFACE lists both ports' signatures and caller errors.

### 5.2.1 -- 2026-11-04

PATCH (conformance fix; no surface change). B-3a clarifies binary read-through
while this store's own publish flip is open: the index is not kept and the first
binary-index access after the flip ends rebuilds from committed rows unless a
committed install has already replaced it. Swift restores that read-through
without the nested-transaction refusal introduced by shared-handle recovery.
Both ports tag binary matches with the generation of the rows the serving index
was built from, including inside a flip; in-flip hits were tagged from the cached
generation in both ports. Swift resolves a delete notification's address as Rust
does, so a delete resolved to a non-serving-generation row drops no serving float
or HNSW lane; unresolved deletes take the conservative path. No signature,
error case, data, schema or format change.

### 5.2.0 -- 2026-11-04

MINOR (both ports; no signature change; S-288). B-16d records abandoned
shadow numbers for forward-only non-reissue, including across reopen, and
states the pre-5.2.0 limitation. No column, table or format change and no
conversion (R-287).

### 5.1.0 -- 2026-11-03

MINOR (additive, both ports; no signature, error case, data, schema or sidecar
format change; ruling R-313). B-3a gains live recovery of a shared handle beside
reopen reconstruction. A publication that fails after it took its deferred
window leaves the handle publication owed, in memory. The next publish rebuilds
the serving and shadow resident state from the committed `vectors` rows only,
and the shared handle, the durable and shadow rows and the generation registry
are unchanged. A publish succeeds only once that snapshot is installed, clears
the owed mark then, and on failure keeps the mark and throws. A rebuild whose
store revision has moved runs again rather than installing. A notification that
arrives during a rebuild is queued and applied after the install, and applying one
for a row the snapshot holds changes nothing. A success does not acknowledge
commits made after its snapshot. A publish made inside the caller's own open
transaction is a documented caller error (R-315): SynapseKit neither detects nor
defers it, and the INTERFACE states each backend's outcome. B-3f states the
resident effect of rows written
through a caller-supplied row store: they install from commit notifications after
the outermost commit and are not mirrored at staging, so a rolled-back transaction
installs nothing. Healthy ordinary writes and deferred windows retain the batch
amortisation of B-3b and B-3e; post-commit installation and recovery can rebuild
the full resident binary index. Live recovery preserves the existing cumulative
shadow-write count reported by `peakShadowStorageBytes` (INTERFACE): recovery does
not reset it, and it keeps the committed shadow staging accounting.
Paired with SYNAPSEKIT_INTERFACE 5.1.0.

### 5.0.4 -- 2026-10-28

PATCH (statement of fact): the dependency statements are corrected to the
manifests. FloatSimHash is SubstrateML's (`SUBSTRATEML_SPEC.md`), not
SubstrateLib's; kernel dispatch and the kernel scalar reference are
SubstrateKernel's (`SUBSTRATEKERNEL_SPEC.md`); Fingerprint256 is SubstrateTypes'
(`SUBSTRATETYPES_SPEC.md`). The Depends-on list is stated per port: the Swift
manifest declares six packages (EngramLib, SubstrateML, SubstrateKernel,
PersistenceKit, IntellectusLib, MootProductIdentity) and the Rust
`[dependencies]` six, with substrate-types a Rust dev-dependency only, not a
Swift one. The Swift system modules include
Darwin or Glibc (conditional, in `ResidentArrayStore.swift`). The § 3 diagram
now shows SubstrateKernel and draws the four direct dependencies as peers of
one another (it had drawn EngramLib over SubstrateML). No signature, error case, data,
schema or behaviour change. Paired with SYNAPSEKIT_INTERFACE 5.0.4.

### 5.0.3 -- 2026-10-25

PATCH (wording only): team attribution is removed from the front matter
description and from the historical changelog entries of this document. Each
version heading, dated fact, ruling and finding ID, and contract statement is
unchanged. No signature, error case, data, schema or behaviour change.
Paired with SYNAPSEKIT_INTERFACE 5.0.3.

### 5.0.2 -- 2026-10-25

PATCH (B-3b/B-3e conformance fixes, both ports): no new public API, signature
or error case, and no schema, storage-key, generation or sidecar-format change.
- One `addPayloads` / `add_payloads` batch keeps only its last binary revision
  at each logical position (itemID, vectorIndex, modelID), including when the
  revisions share a model version. Both immediate resident paths and the deferred
  sidecar append receive this final-only batch, after original-input finite
  validation and final-kind filtering. Original-input telemetry, distinct indices
  and models, shadow routing and amortised maintenance are unchanged.
- Rust's immediate sidecar path retires every resident full key at a replaced
  logical position and counts only new logical positions, matching Swift even
  when the model version changes between calls.
- These corrections close both conformance gaps recorded in 5.0.1 below; they
  do not change the B-3b/B-3e contract. Immutable old-code 5.0.1 fixtures in both
  ports prove the existing open validation rejects a two-live-slot sidecar
  against its one-row authoritative table and rebuilds once to the final revision.
  No stored-row rewrite or upgrade step is needed.
Paired with SYNAPSEKIT_INTERFACE 5.0.2.

### 5.0.1 -- 2026-10-25

PATCH (conformance fix, Rust only): no surface, data, schema or stored-state
change, and the Swift port is unchanged. B-3e decides a batch replacement by
logical position (itemID, vectorIndex, modelID), whatever the model_version of
the replaced slot. Rust `merge_batch_into_snapshot` now retires the resident
slots that match a batch record by logical position, as Swift's
`mergeBatchIntoSnapshot` already does, on the immediate memory-only write, the
full deferred publish and the memory-only back-pressure flush. The vectors table
already keys on logical position, so with no sidecar only derived resident index
state changes; the immediate memory-only path's live binary count counts new
logical positions, so a revision of a resident position is not a new live slot.
Known gaps, report-only, not fixed in 5.0.1 (defects against B-3b and B-3e, not
new contract): in both ports one immediate `addPayloads` / `add_payloads` batch
that carries more than one revision of the same logical position does not keep
only the last, as B-3e requires; and Rust's immediate sidecar path (the
immediate branch of `add_payloads_into`) still replaces by full
`VectorRecordKey`, where Swift collects stale slots by logical position. The
stored authoritative row keys on logical position plus generation, so only
derived index state is affected. The follow-up synapse-logical-position-writes
(5.0.2) fixes both in both ports, red-first, with a reopen regression on a
sidecar the old code wrote. Paired with SYNAPSEKIT_INTERFACE 5.0.1.

### 5.0.0 -- 2026-10-25

MAJOR (BREAKING, Rust only; ruling 2026-10-25, S-101 option 1). The
Rust parameter `filed_at_unix_secs` is renamed `filed_at_ms` wherever it appears:
the `add_vector`, `add_vectors`, `add_payload`, `add_ri_representation`,
`write_container_vectors` and `upsert_container_vector` parameters and the
`VectorPayloadInput` field. No old name is kept, and no guard,
conversion or upgrade is added. B-9 is corrected to epoch milliseconds matching
PersistenceKit's `TypedValue::Timestamp`: the value was always milliseconds. No
data, schema, storage-key (`filed_at`) or behaviour change; the Swift API is
unchanged. Paired with SYNAPSEKIT_INTERFACE 5.0.0.

### 4.6.1 -- 2026-10-24

PATCH (behaviour fix, Rust only, synapse-clear-hnsw-parity, ruling
2026-10-24): no surface changed and no error case added. B-13d says the
all-model HNSW clear keeps each model's float index and its live float count in
both ports. Rust `clear_all_hnsw_indices` also emptied the live float counts
while it kept the float indexes they count; no float-index build reseeds a count
whose index stays resident, so the threshold check read zero plus the writes
made since, short of the live row count, until a float index or graph rebuild
reseeded it. Rust now keeps the counts, as Swift does. The twin gate
`clearAllHNSWIndicesKeepsLiveFloatCounts` /
`clear_all_hnsw_indices_keeps_live_float_counts` checks the counts, the float
queries, the deleted `hnsw_graph` rows and the absent graph after the clear.
Paired with SYNAPSEKIT_INTERFACE 4.6.1.

### 4.6.0 -- 2026-10-24

MINOR (behaviour change, both ports, synapse-scan-perf items 7 and 8). Two
cost defects of the scan paths are fixed; neither changes a result.

- B-13i (item 7): the float table scan reads the model's serving-generation
  rows in `item_id` keyset pages (256 KiB byte budget, 32 to 4096 rows, never
  splitting an item) and scores each row straight from its payload bytes into
  a bounded best-first top-k. It decodes no vector and builds no key per
  candidate; its peak heap is one page plus `k` candidates, not the table. The
  B-13 order (distance, vecHash, itemID, vectorIndex) and the resident index's
  bit-exact distances are kept, so the scan and the same port's resident index
  return the same list for cosine, l2 and dot, ties included. The Rust scan's
  cosine guard is the Rust resident kernel's `denom == 0.0`, so a NaN `denom`
  gives NaN in both; Swift's scan and resident index share `denom > 0` and the
  `max(-1, min(1, q))` clamp. B-13i names the overflowing-norm inputs on which
  the two ports differ, and the item ids on which their tie order can differ
  (Swift compares `String`s by canonical equivalence, Rust compares bytes).
  Rows with the wrong dimension or an out-of-range `vector_index` are skipped.
  A publish flip that lands between two pages makes the scan run again under
  the new generation, three attempts in all, then `storeUnavailable`; any
  other write between two pages is not detected, and B-13i says so.
- B-6a (item 8): the resident binary array carries a run table of
  `(modelID, [start, end))` runs that tile its slots; a model-scoped scan
  visits only the model's runs. Writers group records by model (UTF-8 byte
  order of the model id), compaction orders live slots by (model id, key), and
  an array whose run table passes 64 runs and one run per 32 slots is
  compacted. The memory-only batch merge lays its result out one run per model
  in the same order, so interleaved batches leave one run per model: Swift's
  merge groups the records itself, and Rust's index build regroups the merged
  live records. Both ports write the
  same sidecar bytes for ids that are byte-identical to their canonically
  equivalent forms (ASCII, or NFC throughout); B-6a says what differs for
  other ids. B-3a: the `.vec` sidecar format is 0x0004. A sidecar at 0x0001 to
  0x0003, or at 0x0004 with a run table that is not the run table of its key
  list, fails to parse and is rebuilt once from the table at open; there is no
  upgrade step and no migration.
- The deferred-append paragraph of § 9 names `extendPartitions` and says
  tombstones stay inside their runs; the `BruteForceIndex.add` description adds
  the compaction of a fragmented array.
- B-13h (install guard, no code change): a query-path HNSW load that a publish
  flip overlaps (the flip still open at install, or the registry flip epoch
  moved during the load) installs no graph; the exact index answers and the
  next query loads the persisted graph. Both ports already behaved so; the
  SPEC did not say it.

The public surface changes in SYNAPSEKIT_INTERFACE 4.6.0: run-table members on
`ResidentVectorArray`, `ModelPartitionEntry` as a run, `buildPartitions` moved
from `ResidentArrayStore` to `ResidentVectorArray`, `partitionRange` /
`partition_range` removed, and the Rust `engine::float_scan` module.

### 4.5.1 -- 2026-10-24

PATCH (code moves to the SPEC, synapse-batch-size-tag, K-358): no surface
changed and no error case added. § 8 defines the `batch_size` tag on
`synapsekit.index.batch_insert_latency_ms`: the number of inputs the batch call
was given. For `addPayloads` / `add_payloads` that is every input, the rows
routed into a model's building shadow generation (B-16a) as well as the serving
rows. Rust already tagged the whole batch; Swift tagged the serving rows only
and now tags the whole batch. The twin gate
`addPayloadsBatchSizeCountsShadowRows` /
`add_payloads_batch_size_counts_shadow_rows` sends two shadow rows and one
serving row and asserts `batch_size=3` in both ports. The metric table names
`addVectors` / `add_vectors` as an emitter of the batch metric, and the parity
paragraph counts five metric names, as the table lists.

### 4.5.0 -- 2026-10-24

MINOR (behaviour change, both ports, synapse-swap-rebuild-retry, K-351,
R-254). B-13h swap retry: when the install guard abandons a swap's own rebuild
of a model, because a serving write, delete or invalidation of the model or an
overlapping publish flip overtook its table read, `publishShadowGeneration` /
`publish_shadow_generation` retries the rebuild, three attempts in all, each
taking a fresh registry flip epoch and membership stamp before its table read.
The first attempt that is not abandoned ends the model's retry, so a swap no
write overtakes makes one attempt; an attempt's error ends the publish and is
not retried. The swap leaves the model on the exact index only when all three
attempts abandon (in 4.4.1 the first abandon did); it then installs and
persists no graph, and a later standalone `rebuildHNSWIndex` /
`rebuild_hnsw_index` or the model's next swap may still build one. The retry
runs at swap time only: the query path never rebuilds, and a standalone
`rebuildHNSWIndex` / `rebuild_hnsw_index` makes one attempt. Install-guard
gates 8 to 11 pin it in both ports under the same names (a write overtaking the
first attempt is held by the second attempt's graph; writes overtaking all
three end the swap on the exact index after exactly three attempts; a swap no
write overtakes runs one attempt; a publish flip of another model overtaking
the first attempt abandons it through the flip epoch alone, and the second
attempt, reading the epoch afresh, installs). No surface change.

### 4.4.1 -- 2026-10-24

PATCH (no behaviour change, both ports, synapse-install-guard-gates, K-383,
K-384). § 12's list of builds that end without caching an index and release
their charge names the B-13h install-guard abandon: a build whose table read a
serving float write or a drop of the model's float lane overtook. B-13h
already said such a build holds no charge; the § 12 list now says the same
(K-383). The Rust install-guard gate `exact_build_keeps_interleaved_write`
(gate 7, the twin of Swift `exactBuildKeepsInterleavedWrite`) runs a real
`add_payload` on a thread, held by a test-only seam after its generation
routing and before its table commit, so the commit lands inside the exact
build; the gate fails when the build lets the store lock go between its read
and its install, or when the write's float-index mirror is dropped. It no
longer copies the vectors table's columns by hand (K-384). No surface change.

### 4.4.0 -- 2026-10-22

MINOR (new requirements with a behaviour change, both ports,
synapse-write-mirror, K-352, K-350, R-253): B-13h gains mirror order and change
of kind.

Mirror order (K-352). A single-row write commits its row, then mirrors it into
the resident lanes. Two writes to one key could commit A then B and mirror B
then A, leaving the lanes on A while the table held B. Swift mirrored after
awaits, so actor reentrancy let the later write's mirror run first; the same
race could leave two live float slots at one key when two mirrors interleaved
their remove and add. Rust committed outside the store lock and mirrored under
it, so the lock could be taken in either order. The mirror now reads the
serving row the table holds at the key after the commit and applies that row:
in Rust inside one store-lock section, in Swift under a first-in-first-out
write-mirror turn that one mirror holds from its row read to its last lane
mutation. The state read after the last mirror equals the table.

Change of kind (K-350, R-253 option (a)). A write that put a row of another
kind at a key left the old kind's resident entry serving the key: a binary
write over a float left the float slot and graph node, and a float write over a
binary left the engram in the resident array and both binary indexes. Now a
write that leaves a non-float row at a key drops the model's float lane with a
membership-epoch bump, and a write that leaves a non-binary row retires the
key's binary slots. The rule covers both directions and every write path that
can change the kind: the single-row write, the batch write (whose float-lane
drop now covers every model with a serving row of any kind in the batch), the
batched binary write and the container-vector writes. No interface change, no
new error case; the version moves with SYNAPSEKIT_INTERFACE 4.4.0.

### 4.3.1 -- 2026-10-22

PATCH (code moves to the SPEC, synapse-exact-build-race, K-349, K-348): B-13h
says a stale index is never served, and it now names the query-path build of
the exact float index under the install guard. Swift read the model's serving
float rows, built the exact index across an await, then installed it; a delete
that landed in that window left the deleted row served by `findNearestFloat`
and `findFarthestFloat` wherever the exact index answers (below the HNSW
threshold, an L2 or dot request at any size per B-13d, and every farthest
request), and a write in that window was missing from the index until the next
lane drop. The Swift build now takes the membership stamp before its read
and checks it before its install; on a mismatch it installs nothing, releases
its ledger charge, and the query answers from the table scan. Rust was not
exposed: it holds the store lock from the read to the install, so the locked
half of a write or delete runs after the install and extends or drops the lane.
The gates
are R-14 twins in both ports, and the five Rust K-330 install-guard gates now
carry their Swift twins' names (K-348). No surface change; the version moves
with SYNAPSEKIT_INTERFACE 4.3.1.

### 4.3.0 -- 2026-10-22

MINOR (new requirement with a behaviour change, synapse-shadow-write-lanes,
R-251, K-345): B-16a gains "A shadow-generation write touches no resident
structure of the serving generation." Before this, B-16a covered reads only.
Swift already split a batch into shadow and serving inputs and fed only the
serving ones to the resident lanes. Rust filtered the binary rows the same way
but chose the float models to invalidate from the whole batch, so a float
batch into a model's shadow dropped the serving model's float index, HNSW
graph and live count, cleared its dirty flag (discarding unflushed graph
growth) and bumped its membership epoch (abandoning a rebuild or load in
flight). Every shadow batch of a reindex then made the next serving query
rebuild the float index and reload the graph. Rust now routes the float lane
from the serving inputs only. B-13h says the batch path drops the lane of a
model with a serving float row in the batch. No surface change; the version
moves with SYNAPSEKIT_INTERFACE 4.3.0.

### 4.2.0 -- 2026-10-22

MINOR (new requirement, both ports, synapse-hnsw-build-race, K-330): B-13h
adds the install guard. A rebuild or query-path load read the table, then
installed the graph it built; a serving write or delete that landed between
the read and the install was lost, so batch and single-row writes went missing
from the served graph and a deleted row stayed a node `findNearestFloat` /
`find_nearest_float` served. Every serving float write and every HNSW lane drop
now invalidates a rebuild or load whose read it overtook; that rebuild or load
abandons its install and persists nothing, and the next qualifying query
loads. A load installs only into a vacant slot (Rust already did; Swift
installed unconditionally), so it never replaces a newer graph. No surface
change; the version moves with SYNAPSEKIT_INTERFACE 4.2.0.

### 4.1.1 -- 2026-10-22

PATCH (code moves to the SPEC, synapse-batch-hnsw-drop, K-328): B-13h already
says the batch path (`addPayloads` / `add_payloads`) drops the model's lane.
Rust did so under every residency hint. Swift did so only under
`.ramResident`, so under `.diskBacked` a graph installed by
`publishShadowGeneration`, `rebuildHNSWIndex` or the single-row mirror
survived a batch that replaced its rows, holding the old bytes, and `flush()`
or compaction could persist that topology. The batch path now drops the float
index and the HNSW lane of every touched float32 model under every residency
hint, so Swift `.diskBacked` matches Rust. No SPEC text or surface change; the
version moves with SYNAPSEKIT_INTERFACE 4.1.1.

### 4.1.0 -- 2026-10-22

MINOR (behaviour change, both ports, synapse-hnsw-mirror-resident, K-325): B-13h adds
that graph membership follows every write. While an HNSW graph is resident for
a model, every single-row float write (`addPayload` / `add_payload`), a
replaced vector included, reaches that graph whether or not the model's float
index is built, and marks the partition dirty. Before this, the mirror ran only
inside the float-index guard: after `publishShadowGeneration` installs a graph
without a float index, a single write before the next float query reached the
table but not the graph, and the next query served a graph without the new row
or with a replaced row's old bytes. The batch path is unchanged. No surface
change; the version moves with SYNAPSEKIT_INTERFACE 4.1.0.

### 4.0.0 -- 2026-10-22

MAJOR (public Rust method removed, R-240, K-320): the Rust-only
`VectorStore::delete_payload` is removed. The SPEC states no behaviour change:
exact-position deletion stays through `deleteVectors(keys:)` /
`delete_vectors`. The version moves with SYNAPSEKIT_INTERFACE 4.0.0.

### 3.2.0 -- 2026-10-22

MINOR (documentation, no code, R-239): § 10 adds one sentence: GeniusLocusKit's
`destroy()` is the one composed caller allowed to call `destroyAllVectors` /
`destroy_all_vectors`, because retiring the estate proves exclusive ownership
of its vector store. The prohibition for every other composed path stays as
written.

### 3.1.0 -- 2026-10-20

MINOR (behaviour change, both ports, R-161): B-13h requires a query-path load
of a persisted HNSW graph to insert every missing serving-generation float
row of the model, one at a time in B-13b order, and mark the installed
partition dirty when it grows so the next `flush()` persists the reconciled
membership. No inline bulk build or first graph is introduced; the exact
index answers without persisted topology until a swap builds one.
Reconciliation is deterministic within a port only. BETA compaction converges
topology and order, not membership. B-13b's existing caveat is unchanged.

### 3.0.1 -- 2026-10-18

PATCH (bug fix, both ports): the v5→v6 vector migration had no PostgreSQL step,
so a v5 PostgreSQL estate failed to open with `MigrationFailed(6)` (the
`generation` column was never added). The hop now carries four PostgreSQL-only
`.custom` operations that add the column and replace the UNIQUE constraint in
place; the Schema v6 paragraph states both backends' paths, and the I-10
ledger notes say the generation fold is the SQLite rebuild's.

### 3.0.0 -- 2026-10-17

MAJOR: the public VectorStore initializers are removed from the public surface.
§ 11: direct construction is test-only and the shared lookup is the only
production path to a store. Swift `VectorStore.init(storage:...)` is
`internal` (reached from tests through `@testable import SynapseKit`); the
Rust constructors `new`, `new_with_threshold`, `new_with_deferred_limit`,
`new_no_sidecar`, `open`, `open_with_hnsw_threshold` and the setter
`with_resident_memory_ledger` compile only under `cfg(test)` or the
`test-support` feature. § 11 also states that a `Storage` conformer used with
the lookup must be a reference type and one instance per estate, because the
registry keys on instance identity. § 12 is unchanged in substance: a private
ledger is set only on a directly constructed, so test-only, store.

### 2.25.0 -- 2026-10-17

B-7 and C-7: `findByKeyword` / `find_by_keyword` matches the query
literally in both ports. The query is escaped with PersistenceKit's
`escapeLikeLiteral` / `escape_like_literal` and matched with escape `\`,
so `%`, `_` and `\` in the query are ordinary characters. Before this
version `%` and `_` acted as LIKE wildcards. Behaviour change, approved;
signatures unchanged.

### 2.24.1 -- 2026-10-17

§ 12 wording: PersistenceKit removed `EstateConfiguration.residentIndexBudget`
(PERSISTENCEKIT_SPEC 4.0.0), so § 12 now says there is no per-estate cap and
`EstateConfiguration` carries none (PERSISTENCEKIT_SPEC I-22). No behaviour
change.

### 2.24.0 -- 2026-10-16

Added § 12 (multi-estate-mount): the float-index admission gate charges
PersistenceKit's process-wide `ResidentMemoryLedger` instead of resolving the
estate's `residentIndexBudget` per store, so every mounted estate's stores share
one cap. Reserve before the build, release at every index drop and at
`deinit` / `Drop`, refusal falls back to the table scan. The ledger is
injectable (Swift `init(..., residentMemoryLedger:)`, Rust
`with_resident_memory_ledger`); the § 11 lookup uses the shared ledger. In the
Rust port the projection is now charged under every cap, Unbounded included, so
a row with no readable `dim` declines the build under Unbounded too, as Swift
already did.

### 2.23.0 -- 2026-10-16

Added § 11, one store per storage. `VectorStore.shared(for:sidecarURL:)` /
`VectorStore::shared_for` returns the same store for every caller with the same
storage instance (keyed on identity, held weakly, swept on every call,
concurrent callers get one store), and refuses a second opener asking for a
different sidecar with the new error case `storeConfigurationMismatch` /
`StoreConfigurationMismatch` (§ 6 row added). Sidecars are compared as
lexically normalised absolute paths, the same rule in both ports. Rust adds
`VectorStore::open_shared`, the schema-opening shared counterpart of `open`.
Direct construction stays public
in this version and becomes non-public in a later one. The 2.22.0 entry now
records its approval.

### 2.22.0 -- 2026-10-16

Added B-13g: finite floats only. Every float write path in both ports refuses a
NaN or infinite float with the new error case `nonFiniteVector` /
`NonFiniteVector` before any row is written, and a batch with one such vector
writes nothing. Covered: float32 and container payload elements and payload
scales (`addPayload`, `addPayloads`, `replaceModelVectors`,
`reconcileModelVectors`), span scales (`writeSpanVectors`), container
coefficients (`upsertContainerVector`, `writeContainerVectors`; a non-finite
coefficient was `ContainerVectorError.invalidVector` in Swift and
`InvalidPayload` in Rust, an empty one still is) and RI representation vectors
(`addRIRepresentation`; was `invalidPayload`). § 6: `nonFiniteVector` row
added; the `notFound` / `NotFound` case, which nothing raised, is removed.
The `nonFiniteVector` refusal and the `notFound` removal are contract changes,
approved 2026-10-16 18:39.

### 2.21.0 -- 2026-10-16

R-60. Added B-13f: a float lane's `DenseHit` raw distance is its f32 distance
in lossless order-preserving integer form in both ports (the bit pattern when
non-negative, the non-sign bits flipped when negative, -0.0 as 0). The Rust
port stored the distance × 10 000 truncated to i32, which merged distances
closer than 1e-4 and was inexact on decode; the Swift port stored the plain bit
pattern, whose integer order runs backwards for negative distances. Rust's
resident-index `VectorMatch.distance` now rounds the decoded distance like its
table scan and the Swift port. B-13e corrected: each port pins its own bulk
build golden digest; cross-port graph identity is a non-goal. Shared fixture
`Tests/Conformance/float_raw_distance_order.json`.

### 2.20.0 -- 2026-10-16

R-62: B-16d in § 5. A shadow the registry records as `building` is active
across a reopen: writes keep routing into it, `reclaimSupersededGenerations` /
`reclaim_superseded_generations` never deletes it (in `vectors` or
`hnsw_graph`), and it ends only by publish or an explicit abandon. Before this
version reclaim deleted the rows of a building shadow the current process had
not begun. New query `buildingShadowGenerations()` /
`building_shadow_generations()` lists building shadows from the registry; the
owning re-embed job is responsible for calling it on start and resuming or
abandoning each unfinished build. No owner calls it yet: until one does, a
building shadow left by a stopped process stays active and takes that model's
writes, and the owner's next begin ends it (B-16b). Both ports, with twin
tests.

### 2.19.1 -- 2026-10-16

Description line corrected (R-60): the B-13e bulk build is deterministic within
a port; cross-port graph identity stays a non-goal, as B-13e's body says.

### 2.19.0 -- 2026-10-14

Brought into line with the code in both ports. Corrections:

- I-3: the `vectors` UNIQUE key is `(item_id, vector_index, model_id,
  generation)` since schema v6 (the invariant still named the three-column
  key; B-4a and the 1.6.0 entry already had the four-column key).
- I-10: the `SynapseKit` ladder ends at v7, not v6. The pinned regressions are
  restated as the tests pin them: the in-memory ledger move uses v6/v1 rows;
  the SQLite generation-3 estate and its conflict variant seed their ledger
  rows at the current declaration version (v7).
- The 1.6.0 entry's "Swift-only; the Rust port is a follow-up" no longer
  holds: `begin_shadow_generation`, `publish_shadow_generation`,
  `abandon_shadow_generation`, `reclaim_superseded_generations`,
  `peak_shadow_storage_bytes` and `last_served_graph_generation` ship in the
  Rust port, and B-16…B-16c bind both ports.
- § 7: C-15 (the shared int8 fixture) is stated in § 7. The body and the
  2.0.0 entry cited C-15, but § 7 ended at C-14 and C-SIG. C-15 and the
  int8 body give the fixture count as the tests assert it: 20 vectors at each
  of three dims (60) plus four edge vectors.

No behavioural change.

### 2.18.2 -- 2026-10-13

Changelog wording: process references removed. No contract change.

### 2.18.1 -- 2026-10-12

Combines the entries of two development lines (one to 2.14.0, the other to 2.18.0). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, newest date first.

### 2.18.0 -- 2026-10-09

B-13e (HNSW bulk build: stored norms, parallel and deterministic). A publish of a new basis rebuilt the HNSW graph one row at a time on one thread, recomputing the stored node's norm on every distance call (measured: about 65 minutes for a 1.17M-drawer estate; 153 s for 100k × 384 in Rust, 137 s in Swift). Node norms are now stored once (bit-identical distances; the one-row-at-a-time graph and its search results are unchanged, pinned by a golden digest captured before the change), and every bulk build runs `buildBulk` / `build_bulk`: fixed batches of 256, neighbour searches on worker threads against the batch-start graph, all graph writes in fixed row order. Same graph across runs, thread counts and ports; recall@10 against brute force no lower than the one-row-at-a-time build.

### 2.17.0 -- 2026-10-08

Span-vector batch writes (INTERFACE 2.16.0): a batch of items' span sets is replaced in one storage transaction, one commit and one WAL autocheckpoint check per batch instead of one per item. Invariants: all or nothing (every set validated first; a failure part way rolls every item back); each item's resulting rows equal the single-item write's.

### 2.16.0 -- 2026-10-08

Container-vector batch writes (INTERFACE 2.15.0): `writeContainerVectors` / `write_container_vectors` applies upserts and deletes of container vectors in one storage transaction, one commit and one WAL autocheckpoint check for the whole batch instead of one per container. Invariants: all or nothing (a failure rolls every row back; an invalid upsert or a non-serving span generation is refused before any row is written); each write's effect equals the single-call form; the resident bookkeeping of a delete runs only after the commit.

### 2.15.0 -- 2026-10-08

B-3f (batch writes join the caller's transaction). `addPayloads(_:into:)` / `add_payloads_into` issue the `vectors` upserts through a caller-supplied row store, so the whole-estate re-embed commits a chunk's vector rows, coverage rows and checkpoints as one transaction instead of one autocommit per vector row. Shadow routing, resident-array mirroring and index maintenance are unchanged; the bare `addPayloads` / `add_payloads` keep their contract.

### 2.14.0 -- 2026-10-08

B-3e (batched fingerprint write; appends never copy the resident array). `addVectors` / `add_vectors` is the batched binary Engram write in both ports. Indexing no longer slows as the estate grows: the resident array was copied whole on every append because the brute-force index held a snapshot sharing its buffers (measured on a 1.17M-drawer estate: about 3,900 records/min at 600k indexed, about 2,000/min at 1M). The store now owns the array in a lock-guarded cell the index follows, and appends are in place. Search results are unchanged.

### 2.14.0 -- 2026-10-05

Every multi-row VectorStore write is one block
that writes through its own handle (PERSISTENCEKIT_SPEC B-2a), in both ports, so
it is atomic on every backend; a caller's block passes its row store to
`addPayloads(_:into:)` / `add_payloads_into`.


### 2.13.0 -- 2026-10-01

B-4a (batched point read). `vectors(forItemIDs:modelID:vectorIndex:)` / `vectors_for_item_ids(item_ids, model_id, vector_index)` read the serving-generation payloads of an id list in one statement per 900 ids, keyed by id; missing ids are absent; order-independent. Both ports filter to the serving generation (the Rust `get_payload` point read does not; the batched read does, as the Swift point read always has).

### 2.12.0 -- 2026-09-30

Both ports: the multi-index hashing index stores each record under a dense integer slot (its key, code and content hash in slot arrays; posting lists hold slots sorted ascending; the per-query seen set is one flag per slot). Every candidate a query enumerated had been hashed and compared as the three strings of its VectorRecordKey, for the seen set, the codes map and the posting order, which was two thirds of one search on a 1.2-million-vector estate (call-stack sample). Results, tie order and the enumeration budget are unchanged, pinned by the MIH gate vectors, the fuzz comparisons against brute force and the delete-then-query tests; the public surface is unchanged.

### 2.11.0 -- 2026-09-29

B-13d (HNSW serves cosine only). `findNearestFloat(probe:modelID:limit:metric:)` / `find_nearest_float` routed every request at or above `hnswThreshold` through the HNSW graph, whose edges and search are cosine; an L2 or dot request above the threshold was answered in cosine order. The graph now serves cosine requests only; a non-cosine request takes the exact `FloatBruteForceIndex`, which scores the requested metric, and records no served graph generation. Swift `HNSWIndexTests` HI-7 and Rust `non_cosine_metric_above_threshold_takes_the_exact_index` pin it.

### 2.10.1 — 2026-09-28

Removed links to private lab records and lab/test commentary; the contract text is unchanged.

### 2.8.0 — 2026-09-22

Define the admitted exact float scan before top-k, scoped to the serving vector generation.


### 2.7.0 -- 2026-09-20

Swift: the multi-index hashing table removes a key from a posting list in
place by binary search, as the Rust twin does. It had taken the list out
of the table, copied it on the removal, freed the old one and searched it
linearly, once per table per record; on a re-embed pass every record
replaces its vector, so this was the whole of the Swift encode drain.
Behaviour unchanged, pinned by the existing delete-then-query tests.

### 2.6.0 -- 2026-09-20

Schema v7: `idx_vectors_item_model_kind_generation` on `vectors`, the index
the span write's delete of an item's previous span rows uses (all four
equality terms); the v6→v7 migration adds it to existing estates. Without it
the planner took the model-plus-generation index for that predicate and each
drawer's write walked every span row of the model. Both ports.

### 2.5.0 -- 2026-09-20
§ 9: the single-add path appends in place, tombstones through the store's
live-slot index, detects replacement through the live-key map, and hands
the brute-force index the store's snapshot; `BruteForceIndex.add` / `remove`
work in place. Outcomes unchanged; the equality test for the single-add
loop pins them on both ports.

### 2.4.0 -- 2026-09-20
§ 9: the deferred window appends in place (`appendBatchDeferred` /
`append_batch_deferred`), maintains the partition table incrementally, pays
one sidecar write per window at publish, swaps the array-store snapshot
into the brute-force index and adds to the MIH index incrementally, and
keeps its live-key map across windows. Outcomes unchanged; the cost per
window is the window's size, not the array's. Both ports.

### 2.3.0 -- 2026-09-07
The `.vec` sidecar format is 0x0003: the header carries the serving-generation
stamp (the `vector_generations` registry the array was built under, ascending
model_id, byte-identical across ports). B-3a: a store accepts a sidecar only
when the stamp equals the registry read at open AND the live count equals
the serving-generation row count; every rebuild writes the stamp with the
rows. C-12a pins the equal-count publish crash both ports. Sidecars at
0x0001 or 0x0002 are rejected and rebuilt once.

### 2.2.0 -- 2026-09-07
`reclaimWholeRecordFloatRows()` / `reclaim_whole_record_float_rows()` on
`VectorStore`, both ports: the whole-record float vacuum the GeniusLocusKit
1.6→1.7 capsule runs (GENIUSLOCUSKIT_SPEC I-26). Deletes every `vectors` row
of kind 1 and every `hnsw_graph` row, drops the resident float and HNSW
state, rebuilds the binary index and the `.vec` sidecar from the surviving
rows, returns the two row counts. Kind 0 and kind 2 rows are untouched;
idempotent. Additive (MINOR).

### 2.1.0 -- 2026-09-07
New I-10 (schema-ledger continuity across a kit-id rename): `VectorStore`
and `VectorRepresentationClaims` name their current ledger id (`kitID` /
`KIT_ID`) and the ids that row carried before (`formerKitIDs` /
`FORMER_KIT_IDS`, `["VectorKit"]` and `["VectorKitClaims"]`), and expose
`prepareSchemaLedger(storage:)` / `prepare_schema_ledger`, which every open
path calls before `migrate(to:)` so a populated pre-rename estate never
replays the vector ladder (on SQLite v5→v6 folds every `generation` to 0). `.noRow`
and `.renamed` pass; `.conflict` (rows under both ids) leaves both rows,
logs one warning, and returns so the estate still opens and `migrate(to:)`
runs under the current id without replaying; only a failed rename call
throws `storeUnavailable`. The CorpusKit standalone constructors and the GeniusLocusKit 1.4 → 1.5
capsule read the pair from these constants (one source). Additive (MINOR).

### 2.0.0 -- 2026-09-05
I-4a rewritten: the int8 quantisation policy is ratified (symmetric
per-vector, SubstrateKernel `Int8Vec`), so int8 payloads are written and
read like float32 (table-only) and the fail-closed rejection is gone. The
error case `int8QuantizationPolicyUndefined` / `Int8QuantizationPolicyUndefined`
is removed (BREAKING; MAJOR). New I-4b: encoder span rows over the existing
`vectors` table and the `writeSpanVectors` / `spanVectors` /
`deleteSpanVectors` / `reclaimRetiredVectorRows` surface (both ports). New
C-15: the shared int8 conformance fixture `int8_vectors.json`, asserted by
both ports (`q`, `scale` bit-exact; `dotQuery` within 1e-5).

### 1.12.0 -- 2026-09-05
Sidecar freshness (B-3a, C-12, § 9): the count compared against the sidecar
`live_count` is the table's serving-generation binary-row count (the row set
the sidecar is built from) not every binary row. The Swift port counted every
binary row, so any estate holding superseded generations pending reclaim
rebuilt and rewrote its sidecar on every open while the Rust port loaded it;
both ports now apply the serving-generation predicate. Added C-14: the shared
top-K boundary-tie conformance vector (`hamming_topk_boundary_ties.json`)
asserted by BruteForceIndex, MIHIndex (m=16, m=4), and both VectorStore index
tiers in both ports. Additive requirement (MINOR).

### 1.11.0 -- 2026-09-04
Renamed from VectorKit to SynapseKit. The name VectorKit collides with an Apple private framework in MapKit. All behavioral contracts, invariants, and conformance requirements are unchanged. File renamed from VECTORKIT_SPEC.md to SYNAPSEKIT_SPEC.md. Additive rename (MINOR).

### 1.10.1 -- 2026-08-26

Hedging-vocabulary sweep (ruling 2026-08-25): normative prose now states facts as facts. No contract change.

### 1.10.0 -- 2026-08-26
Added B-13b: HNSW BULK graph builds (rebuildHNSWIndex / rebuild_hnsw_index,
HNSWIndex compact) insert rows in content-stable (vecHash ASC, key ASC)
order, and in-build neighbour-truncation cuts tie-break by (vecHash,
itemID) instead of arrival order. This closes the REPLAY_DRIFT_RCA
queued follow-up left open by 1.9.0: the graph STRUCTURE previously rode
insertion order, which rode per-run-random item UUIDs, so approximate
results were per-run stable but not cross-run stable. Incremental
single-row inserts keep arrival order (documented caveat: only bulk
rebuilds guarantee cross-run identity). Cross-port graph identity remains
a non-goal. Behavioral (MINOR).

### 1.9.0 -- 2026-08-26
The universal k-NN tie-break becomes content-stable in the BINARY lane:
B-6 orders (distance, vecHash, itemID) where vecHash is FNV-1a 64 over
the stored vector payload bytes. B-13/B-13a wording corrected to record
the same rule the float engines already implement (the code predated
this spec text). Rationale: item UUIDs are assigned per provisioning,
so a UUID tie-break is stable within one estate but NOT across
independent builds of the same content, measured as association-graph
run variance in the dream associate sweep (REPLAY_DRIFT_RCA
2026-08-26). Residual: byte-identical vectors still fall to itemID.
MaxSim (ColBERT lane, no production consumers) and HNSW graph BUILD
order are explicitly out of this change; HNSW cross-run graph stability
is a queued follow-up. Behavioral (MINOR).

### 1.7.0 -- 2026-08-15

Gate hardening (VEC-SHADOWSWAP-01, Unit A2):
- Updated B-16: `reclaimSupersededGenerations` now accepts `batchLimit` (Swift) /
  `batch_limit` (Rust). `nil`/`None` = unbounded production path (unchanged behavior).
  `Some(n)` = bounded pass that leaves registry 'pending-reclaim' for resumability.
  Adds explicit crash-safe resumability guarantee: a second unbounded pass after a
  mid-reclaim kill finishes without error and produces correct query results.
- Updated B-16 public API reference: `reclaimSupersededGenerations(batchLimit:)`.
- D-7: Swift `HNSWGraphMaintenance.clearFloatIndex(now:)` removed from the protocol
  and `EstateHNSWGraphMaintenance`; ALPHA cadence manages the float index through
  `publishShadowGeneration`. Rust `HNSWGraphMaintenance.clear_float_index` retained
  (called at `dreaming_cycle.rs:1847`).

### 1.6.0 -- 2026-08-15

Added shadow-generation vector swap (VEC-SHADOWSWAP-01):

**Schema v6:** The `vectors` table UNIQUE constraint changes from
`(item_id, vector_index, model_id)` to `(item_id, vector_index, model_id, generation)`,
allowing serving and shadow rows to coexist for the same item/model. A new
`generation INTEGER NOT NULL DEFAULT 0` column is added to `vectors` and `hnsw_graph`.
A new `vector_generations` registry table tracks `(model_id, serving_generation,
shadow_generation, shadow_state)` per model. A new index `idx_vectors_model_generation`
on `(model_id, generation)` supports generation-filtered scans. On SQLite the v5→v6
migration recreates the `vectors` table via four `.custom(sqlite:)` operations (SQLite
cannot ALTER TABLE to change UNIQUE constraints) and copies all existing rows at
generation 0. On PostgreSQL it alters `vectors` in place via four
`.custom(postgresql:)` operations: `ADD COLUMN IF NOT EXISTS generation BIGINT NOT NULL
DEFAULT 0` (existing rows read generation 0), drop the v5 constraint
`vectors_item_id_vector_index_model_id_key`, and (re)install the wider constraint as
`vectors_item_id_vector_index_model_id_generation_key`, the name PostgreSQL gives the
fresh v6+ table's constraint, so a migrated estate and a fresh one have the same
catalog. Both backends then add the `hnsw_graph` generation column, the
`vector_generations` table, and the indices.

**New behavioral contracts:**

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
float/HNSW lane, findByKeyword, recentItemIDs, vectors(forItemID:)) filter to the current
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

**New public API:** `beginShadowGeneration(modelIDs:)`, `publishShadowGeneration(modelIDs:)`,
`reclaimSupersededGenerations(batchLimit:)`, `peakShadowStorageBytes(for:)`,
`lastServedGraphGeneration(for:)`. See SYNAPSEKIT_INTERFACE.md §1.9.0 for signatures.

**Swift-only (Unit A):** The Rust port (Unit B) is a sequenced follow-up mission.

### 1.5.0 -- 2026-07-20

- Defined canonical `Drawer.id` keys for GLK Corpus vectors and limited passage
  identities to standalone CorpusKit.
- Required lane/model ownership-scoped deletion in GLK and removed
  `destroyAllVectors` from composed lifecycle and migration paths.

### 1.4.0 -- 2026-07-16
Added B-3d: behavioral contract for `replaceModelVectors(modelID:_:)` /
`replace_model_vectors`: the bulk re-embed path that deletes all rows for a
model and plain-INSERTs the replacement batch in ONE transaction, rebuilding
the resident binary index ONCE (O(N) vs O(N²) for N individual removes+adds).
Documents int8 fail-closed precondition (I-4a), deferred-index flush guarantee,
and the deliberate design boundary vs `addPayloads` (live-capture path).
Additive (MINOR).

### 1.2.0 -- 2026-06-17
Added invariant I-8 (the `ext` forward-compat slot, the forward-compatible ext-slot contract): the `vectors` table carries one nullable `.json` `ext` column at schema v3, inert in 1.0. Pre-ship pre-provisioning during the 1.0.0 free-migration window.

### 1.3.0 -- 2026-06-17
Added the "Cross-restart persistence (both ports)" conformance requirement
under the crash-safety section: a `VectorStore` over the on-disk SQLite
backend reconstructs resident state (binary Hamming lane + Lane D float lane)
across a process restart, with no table rebuild on the happy sidecar path, so
`findNearest`/`findNearestFloat`/`findFarthestFloat` reproduce their pre-close
results on reopen. Gated in both ports (Swift `findNearestSurvivesReopenSQLite`
/ `floatIndexSurvivesReopenSQLite`; Rust `find_nearest_survives_reopen_sqlite`,
`find_nearest_survives_reopen_sqlite_with_sidecar`,
`float_index_survives_reopen_sqlite`). No public symbol change: the SQLite
backend ships in PersistenceKit and the store is already backend-agnostic;
this records the contract and closes the Rust conformance-coverage gap.
PostgreSQL persistence remains v1.1 (federation). Additive (MINOR).

### 1.1.0 -- 2026-06-17
Added B-13a: the Lane D float FARTHEST (anti-similarity) retrieval contract:
`findFarthestFloat` / `find_farthest_float`
returns the bottom-K by cosine similarity (most dissimilar first), the "find
things UNLIKE this" objective, reusing the same cosine and item-id tie-break
with the sort order inverted. Names the `SearchDirection` enum. The nearest
contract (B-13) is unchanged. Additive (MINOR).

### 1.0.1 -- 2026-06-17
Lane D float nearest (B-13) now maintains ONE `FloatBruteForceIndex` per modelID
instead of a single shared index. The single shared index built from the first
record's stride was correct only while one model's float rows occupied the
`vectors` table; with several models' float rows present (an N-provider corpus) it corrupted every other model's dimension and errored on
query. The per-model index honors the long-stated B-13 contract ("scans only the
float32 rows tagged with `modelID`") and spec I-4's disjoint-partition rule.
Public surface unchanged (`findNearestFloat(probe:modelID:limit:)` /
`find_nearest_float` signatures preserved); behavior fix only, both ports. Float
writes invalidate/update only the affected model's index; `destroyAllVectors`
clears all per-model indices; `deleteAllVectors`/`delete*` clear the affected
model's index.

### 1.0.0 -- 2026-06-14
Established under VERSIONING.md: version number removed from the filename; front matter normalized; baselined at 1.0.0.- **1.8.0 (2026-08-20)**, Jaccard binary metric unlocked (W2.5 Track M1): BruteForceIndex serves .binary(.jaccard), set-overlap/union over 256-bit fingerprints, composed from the conformance-gated zip4+popcount primitives (SubstrateTypes.Jaccard; scalar is the oracle). Jaccard always serves from the brute-force engine (MIH is Hamming-specific). DenseHit stores the [0,1] distance as an f32 bit pattern (the float-lane encoding; the original reserved Double-through-Int32 encoding could never round-trip and was corrected before first use). VectorMatch gains an additive `score` field carrying metric-native similarity; `distance` maps Jaccard onto the 0…256 integer scale as the ordering key.



### 2.9.0 — 2026-09-22

Optional RI representations and stored-space identity contracts.

### 2.10.0 — 2026-09-22

Scoped shadow replacement and actual stored-epoch requirements. Retain defaults. Additive contract.

## 5.3.5 -- 2026-11-11

- 2026-11-11 — agent-ad53543464ba2c659 (S-447; no K or R id): SynapseKit's SPEC and INTERFACE carry the 5.3.4 changelog entry the version line already states: Rust commit observation moves a model's HNSW membership epoch whenever its registry is unloaded, so a cold store's session-staged shadow write can make an in-flight rebuild or load abandon its install (SPEC B-16a, B-13h); no surface change, Swift unchanged. Docs only; public twins regenerated.

## 5.3.6 -- 2026-11-11

- 2026-11-11 — agent-ad7fda95017fc9699 (no K or R id; request synapse-flush-publication-turn): Swift VectorStore.flush waits for the publication turn before it writes the sidecar, so it never writes over a sidecar a publish, delete, warm load or recovery installed; B-3c in SPEC and INTERFACE says flush writes no sidecar when nothing is dirty, and states the Rust state-lock equivalent.

## 5.4.0 -- 2026-11-12

- 2026-11-12 — agent-a45dfc1bef69845b1 (request synapse-commit-worker-deferred-recheck; no K or R id cited): SynapseKit drops the Swift twin of the read-to-install window test, whose worker holds the publication turn through both steps, so it could not fail; the Rust test stays and says why.

## 5.4.1 -- 2026-11-12

- 2026-11-12 — agent-a173b7ba93a82c12c (no K or R id cited; S-488 authorises the seam): SynapseKit's recovery now awaits an internal test-only hold (`_setRecoveryCandidateAdoptionHoldForTesting`) after each candidate is built and before its revision check and adoption; unset, recovery is unchanged. Documented in SYNAPSEKIT_INTERFACE beside the other test seams (source and `_public` twin). Swift only (S-488 item 2). A unit test shows the rebuilt sidecar is on disk and adoption has not happened while the hold is armed, and that adoption completes after release.

## 5.5.0 -- 2026-11-21

- 2026-11-21 — agent-aa9cabd1f1e0042d4 (SynapseKit, request synapse-shadow-busy-predicate): adds a public predicate that recognises the shadow mutation busy refusal without matching its text: `SynapseKitError.isShadowMutationBusy` in Swift and `SynapseKitError::is_shadow_mutation_busy` in Rust. It is true only for the `storeUnavailable` / `StoreUnavailable` refusal carrying the shadow busy text; the case and its text are unchanged. Twin tests in both ports; the INTERFACE documents the predicate in § 4 and in the concordance table. No behaviour change.

## 5.5.1 -- 2026-11-22

- 2026-11-21 — synapse-b16-restore (no K or R id recorded; Designer-Moot ruling #38402): restores the SynapseKit SPEC sections for B-16, B-16a, B-16b and B-16c into section 5, word for word, where the 11-11 changelog split had moved them out. The SPEC and its public twin only; no behaviour change.

## 6.0.0 -- 2026-11-28

- zzzmyuqnllrlnrurkkoospuowsnrxqqt: SynapseKit: shadow-mutation code in small files, both ports; clearAllHNSWIndices / clear_all_hnsw_indices removed; live PostgreSQL v5 migration tests restored in the integration group
- usvmkzxwnknmmkllyzmmyqmrrkqrnnnu: SynapseKit: Rust get_payload reads the serving generation; SPEC recovery and clear carry
- rsvuptwopoxryqkyyqvsvnmywztvzlvr: SynapseKit: Rust vectors_for_item serves the serving generation only

## 6.1.0 -- 2026-12-09

- yutwquzxozuwnklmlyvmtnolsnokvyut: land yutwquzxozuwnklmlyvmtnolsnokvyut (zone/orc)
- vrulkwzrpyruqysvwnuwykzlsxoykuzz: land vrulkwzrpyruqysvwnuwykzlsxoykuzz (zone/SynapseKit)
- mlvvsyyxousupwmmwvtrkokruzlkptnl: land mlvvsyyxousupwmmwvtrkokruzlkptnl (zone/SynapseKit)

## 6.1.1 -- 2026-12-09

- ynuzywlrovlqoutonupxnwslytotmurs: orc: spec text for published code. GENIUSLOCUSKIT_SPEC states GeniusLocusKit's batch 2: the stale-handle exceptions under B-2 (the owed reads answer false and 0, the transport and queue mount do nothing, the owed vector encode and lexicon rebuild throw estateNotOpen) and in the error model, serve transport and census, derivation sync with only the access-taking constructor and no allow-all default, and provenance sensitivity read through LocusKit's fail-closed decode for the strict transcript pool and the persisted consolidation, branch and merge tiers. LOCUSKIT_SPEC names that persisted-tier use of the decode. SYNAPSEKIT_SPEC and SYNAPSEKIT_INTERFACE say substrate-types is a Rust dev-dependency used only by test code. Public copies regenerated.

## 6.1.2 -- 2026-12-10

- lzvvvszopzlqxwmwqtszynzkwszxwrqx: orc: MOOTX01_CLI_SPEC 5.5 states the drain instants; SYNAPSEKIT_SPEC B-13b names CorpusKit's post-publish rebuild and BETA compaction in place of THETA; MOOTX01_CLI_INTERFACE says a fact-extraction preference read storage error exits 1 in both ports; ARIA_MCP_SPEC says the one-shot dream ends on a failed open, a closed estate or a failed preference read, and a resident worker ends silently on a closed estate; SIGNAL_SCHEDULE_SPEC states one dream order for both ports and drops the order gap; jin.toml lists scripts/build_target_scheme.py wherever narrow_scheme.py is listed. Public twins regenerated.

## 7.0.0 -- 2026-12-10

- mmtmnltvutmlvylxrxmsssxtktykltwp: SynapseKit: remove VectorStore.rebuildAllHNSWIndices / rebuild_all_hnsw_indices, both ports (no caller anywhere: AriaMcpKit dropped its adapter, NeuronKit is removing the seam). rebuildHNSWIndex(for:) / rebuild_hnsw_index and their tests stay. AGENTS.md HNSW maintenance row updated. The removed Rust doc held the false 'only caller' sentence at hnsw_rebuild.rs:71 (Kong sev3, not yet filed). FIX-FORWARD: docs/reference/SYNAPSEKIT_INTERFACE.md:1961 sev2: prose describes the removed method (drafts sent to Orc-Moot, INTERFACE major). FIX-FORWARD: docs/reference/SYNAPSEKIT_INTERFACE.md:2001 sev2: Swift declaration of the removed method. FIX-FORWARD: docs/reference/SYNAPSEKIT_INTERFACE.md:2009 sev2: Rust declaration of the removed method. FIX-FORWARD: docs/reference/SYNAPSEKIT_SPEC.md:1059 sev2: names the removed method (SPEC minor).

## 7.0.1 -- 2026-12-10

- rzlpknqsrponnlurpoluxwstzmlmrvov: land rzlpknqsrponnlurpoluxwstzmlmrvov (orc)

## 7.0.2 -- 2026-12-23

- qqryvuskrlvxwxwmvyvpupkzsrvmwtmt: land qqryvuskrlvxwxwmvyvpupkzsrvmwtmt (orc)

## 7.0.3 -- 2026-12-23

- nxntrknwklklosqqylopuonzzkpnlrrt: docs(orc): reapply the designer's spec work held back for the recovery batch: ADRs 0206-0230 with their spec and interface lines, public twins and jin.toml (the reverse of the recovery back-out; ConvergenceKit spec lines already on develop)

## 7.1.0 -- 2026-12-24

- qymvxrmsyutwpvqsmoppksmwprwvlnpw: land qymvxrmsyutwpvqsmoppksmwprwvlnpw (SynapseKit)

## 7.2.0 -- 2026-12-24

- lnkrtynkppzwmlxunlktrotwwpkzwmrp: land lnkrtynkppzwmlxunlktrotwwpkzwmrp (SynapseKit)

## 7.3.0 -- 2026-12-25

- nrvkyrysnwvxtvpyxxxsztuuxlmlpuwt: land nrvkyrysnwvxtvpyxxxsztuuxlmlpuwt (SynapseKit)

## 7.4.0 -- 2026-12-28

- konzouuzqwpklwwottvzzvqmnszxokoy: land konzouuzqwpklwwottvzzvqmnszxokoy (orc)
- znvouxomylsqvmmxuwnqktsvpwvzqmul: land znvouxomylsqvmmxuwnqktsvpwvzqmul (SynapseKit)

## 7.4.1 -- 2026-12-28

- nmznspsmvtmyumrnxwytrlqrwrzxpwmt: land nmznspsmvtmyumrnxwytrlqrwrzxpwmt (orc)
