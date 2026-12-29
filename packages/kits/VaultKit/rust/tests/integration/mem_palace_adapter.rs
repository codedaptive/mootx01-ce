//! MemPalaceChromaAdapter conformance tests that read files: the integration-program half.
//!
//! Loads the fixture palace at `Tests/VaultKitTests/Fixtures/mempalace/`
//! (chroma.sqlite3 +
//! tunnels.json + knowledge_graph.sqlite3; regenerate with
//! `generate_fixture.sh`) and asserts the same values: the cross-language
//! field-mapping conformance contract. Any change to the fixture or the mapping
//! must keep both ports green in the same commit. It also holds the missing-store error,
//! the bridge import, the guarded live-palace import and the import-bound tests that read a
//! palace on disk. The file-free tests (timestamp normalization, the write-direction refusal,
//! the default limits, the budget message and map_sql_error's message format) are in the unit
//! program's `tests/mem_palace_adapter.rs`.

mod support;
mod store_errors;
mod fixture_shape;
mod chroma_rows;
mod tunnel_rows;
mod knowledge_graph_rows;
mod keyless_kg_rows;
mod bridge_import;
mod signature_collisions;
mod live_palace;
mod import_bounds;
