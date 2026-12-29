# synapsekit (Rust)

Rust port of the Swift `SynapseKit` Swift Package. On-device embedding generation, model-tagged vector storage, and Hamming-distance nearest-neighbour retrieval.

**Status:** v0.2.0, refactored 2026-05-19 (Rust mission 6) per `docs/engineering/SYSTEM_ENGINEERING_REFERENCE.md#21-dependency-direction-and-kit-ownership` section 4.6.

## What changed in v0.2.0

- **Storage moved off direct rusqlite onto `storage-kit`.** `VectorStore` now consumes `Arc<dyn Storage>`; the application picks the backend (InMemory today, SQLite + PostgreSQL when those backends land in storage-kit follow-on R-missions).
- **`FloatSimHashEmbeddingProvider` added** alongside the existing `MockEmbeddingProvider` and `ScalarEmbeddingProvider` stubs. Mirrors Swift's MiniLM / mpnet / EmbeddingGemma providers in CorpusKit: closure-injected inference, stable per-provider FloatSimHash seed (`0x4D49_4E4C_4D_5F76_31` for MiniLM, `0x4D50_4E45_54_5F76_31` for mpnet, `0x454D_4247_4D_5F76_31` for EmbeddingGemma).
- **FTS5 removed.** `find_by_keyword` is now a substring `LIKE` on `drawer_id`; full BM25 lives in CorpusKit per the kit graph.
- **`filed_at_ms: i64` uses Unix epoch milliseconds.** Swift uses `Date`; PersistenceKit stores both as ISO8601 TEXT in SQLite.
- **`find_nearest` is still a linear Hamming scan.** ANN via `storage_kit::VectorIndex` is a follow-on; the public API does not change when that lands.

## API surface

- `EmbeddingProvider` trait (unchanged): `model_id()`, `model_version()`, `embed(&str) -> Result<Engram, SynapseKitError>`
- `MockEmbeddingProvider`: deterministic FNV stub for tests
- `ScalarEmbeddingProvider`: pure-Rust FNV stub for Linux builds
- `FloatSimHashEmbeddingProvider`: closure-injected inference + FloatSimHash projection; `::minilm`, `::mpnet`, `::embedding_gemma` convenience constructors with Swift-matching seeds
- `VectorStore`: storage-kit-backed CRUD; methods unchanged: `add_vector`, `get_vector`, `vectors_for_drawer`, `find_nearest`, `find_by_keyword`, `delete_vector`. `schema_declaration()` is a public static for callers that want to call `storage.open(&schema)` themselves.

## Tests

Two `[[test]]` targets in `Cargo.toml`:

- `main` (`tests/main.rs`, unit group): every other file and folder directly under `tests/`, as modules, including `simhash_provider_tests/` (provider model identity, determinism, seeds, inference failure) and `vector_store_tests/` (`VectorStore` add/get, delete, `find_nearest`, `find_by_keyword`, schema, reopen)
- `integration` (`tests/integration/main.rs`, integration group; `test = false`, run with `GROUP=integration`): real files, the commit worker and, for the live migration cases, a PostgreSQL server

## What does NOT ship at v0.2.0

- ANN over `storage_kit::VectorIndex` (linear Hamming scan continues for now)
- Full BM25 keyword retrieval (deferred to CorpusKit per the kit graph)
- Real model-inference bundles for the FloatSimHash providers (closure-injected; the engine-neutral `neural-embed` backend is a standalone tool crate outside the kits, and in-kit bundles land in a follow-on R-mission)

## Building

```
cd SynapseKit/rust
cargo build
cargo test
```

Requires Rust 1.75+ and sibling `substrate-kit`, `engram-kit`, `storage-kit` crates.

## See also

- Swift counterpart: `SynapseKit/Sources/`
- Kit graph rule: `docs/engineering/SYSTEM_ENGINEERING_REFERENCE.md#21-dependency-direction-and-kit-ownership`
