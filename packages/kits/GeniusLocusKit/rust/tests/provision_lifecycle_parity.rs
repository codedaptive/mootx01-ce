// provision_lifecycle_parity.rs — Rust parity of the Swift provision-lifecycle suites:
// EstateProvisionLifecycleTests.swift (T1–T3), EstateProvisionIdempotentTests.swift,
// EstateMountStateTests.swift, EstateDestroyTests.swift, EstateProvisionErrorTests.swift,
// EstateProvisionSeparateStorageTests.swift, EstateProvisionSQLiteTests.swift,
// DefaultWingSeedingTests.swift, ServePathWingSeedingTests.swift and
// EstateDestroyCanonicalContentTests.swift.
//
// These tests prove Rust `provision` wires VectorStore + Corpus by kind,
// as Swift does, rather than leaving it to the caller.
//
// Coverage mirrors the twelve Swift test groups:
//
//   T1  provision(Glk)       — kind-prefixed profile + Corpus + VectorStore wired
//   T2  provision(CorpusOnly) — Corpus wired, VectorStore absent
//   T3  provision(LocusOnly)  — no sub-stores wired
//   T4  Creation only (S-234 R-3)   — re-provisioning same store is refused: source not new
//   T5  mountState            — freshly provisioned estate is Mounted
//   T6  quiesce               — transitions Mounted → Quiesced; idempotent
//   T7  drain                 — transitions directly to Quiesced
//   T8  destroy(Glk)          — closes estate + coordinates VectorStore/Corpus teardown
//   T9  destroy(LocusOnly)    — works when no sub-stores were wired
//   T10 quiesce stale handle  — raises EstateNotOpen
//   T11 drain stale handle    — raises EstateNotOpen
//   T12 separate corpus_storage path — both stores wired; destroy succeeds
//
// The implementation contract these tests prove:
//   - `provision` takes the source's `NewEstateDatabase`, `Arc<dyn Storage>`, an
//     optional `EstateBackingStorage` (a separate backing, with its own token
//     when it is new) and the `EmbeddingModelConfig` ensemble, resolving the
//     DrawerStore/Storage trait impedance.
//   - Sub-store wiring is performed INSIDE provision, not deferred to the caller.
//   - The lifecycle methods (quiesce/drain/destroy) coordinate all wired sub-stores.
//   - destroy calls `Corpus::destroy_recall_index` and `VectorStore::destroy_all_vectors`
//     on registered sub-stores before dropping them.

mod support;
mod provision_by_kind;
mod mount_state_lifecycle;
mod destroy_and_stale_handles;
mod separate_corpus_storage;
mod sqlite_backend;
mod default_wings;
mod serve_path_wing_seeding;
mod destroy_keeps_canonical;
