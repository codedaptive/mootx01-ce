//! # What these tests prove
//!
//! SQLite and in-memory backends wire semantic recall — `Corpus` + `VectorStore`
//! are registered after `coord.open`. `moot_memory_search` uses BM25 + vector
//! lanes from the first capture on these backends.
//!
//! # Per-backend wiring policy
//!
//! - SQLite (a SQLite catalog record): semantic recall wired via the DrawerStore's
//!   shared `Storage` connection (the storage `EstateRegistry` hands to GLK
//!   `wire_glk_substores`).
//!   One connection for ALL sub-stores — LocusKit, Corpus, VectorStore. A second
//!   independent SqliteStorage handle on an encrypted WAL-mode estate fails to
//!   receive the PRAGMA key (NOTADB on Windows ARM).
//! - In-memory (default, neither env var set): semantic recall wired via a
//!   second `InMemoryStorage` handle. Corpus + VectorStore tables are disjoint
//!   from the LocusKit tables — two handles, same ephemeral process.
//! - PostgreSQL: env-gated proof in the sibling `inmemory_semantic_lanes_tests.rs`.
//!
//! # Test coverage
//!
//! 1. `sqlite_impatient_capture_then_search_returns_result` — impatient write
//!    (inline BM25 ingest) → `moot_memory_search` returns the captured content.
//!    No drain wait needed: impatient mode writes directly into the Corpus.
//!
//! 2. `sqlite_regular_capture_drain_then_search_returns_result` — regular write
//!    (encode-queue path) → `await_encode_drain` → `moot_memory_search` returns
//!    the captured content. Proves the full queue+drain+BM25-search path.
//!
//! 3. `inmemory_semantic_recall_is_wired` — in-memory estate HAS a Corpus
//!    registered and capture → search works through BM25/vector lanes.
//!    Proves the all-backends policy: no dark lanes.
//!
//! 5. `sqlite_encrypted_estate_semantic_lanes_lit` — encrypted estate (db.key present)
//!    wires semantic recall via the shared DrawerStore storage. Guards the Windows-ARM
//!    case: Corpus + VectorStore share the already-keyed connection rather than opening
//!    a second independent handle that would see NOTADB on encrypted WAL-mode files.
//!
//! The tests live in `sqlite_semantic_lanes_tests/`; `support.rs` holds the
//! success check and the per-test SQLite estate path. The `args!` macro below
//! is declared before the `mod` lines so every piece can use it.

macro_rules! args {
    () => { BTreeMap::new() };
    ( $( $k:expr => $v:expr ),+ $(,)? ) => {{
        let mut m = BTreeMap::new();
        $( m.insert($k.to_string(), JsonValue::try_from(serde_json::json!($v)).unwrap()); )+
        m
    }};
}

mod support;
mod sqlite_capture_search;
mod inmemory_wiring;
mod encrypted_estate;
