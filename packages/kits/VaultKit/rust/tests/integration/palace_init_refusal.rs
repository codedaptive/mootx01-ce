//! The SQLite initialisation refusal reaches the caller as its own typed error.
//!
//! `persistence_kit::sqlite_open_v2` refuses every open once the process's recorded
//! `sqlite3_initialize` result is not `SQLITE_OK`. EstateEncryption's contract (ESTATEENCRYPTION_SPEC
//! § 7) is that the refusal propagates unchanged. VaultKit's foreign-store open sites carry it as
//! `VaultKitError::SqliteInitializeRefused(StorageError)`:
//!
//! - `PalaceBridge::import_palace`, the chroma read (`palace/chroma.sqlite3`);
//! - `PalaceBridge::import_palace`, the knowledge-graph read (`knowledge_graph.sqlite3`);
//! - the MemPalace adapter's read-only open, reached through `VaultBridge::import_mem_palace`.
//!
//! The contract under test, for each refused site:
//!
//! - the error is `SqliteInitializeRefused(StorageError::SqliteInitializeFailed { rc: 21 })`;
//! - its Display is the StorageError's text verbatim, with no VaultKit or file-name prefix;
//! - `std::error::Error::source()` yields that StorageError;
//! - the refused import writes nothing: no drawer, tunnel, KG fact or receipt is added.
//!
//! Two controls pin the rest. Each palace fixture imports normally with no seam installed, so the
//! refusal comes from the seam and not from a fixture that was never valid. A foreign file that
//! fails for its own reason keeps its `AdapterError` and does not take the typed variant.
//!
//! The refusal is injected through EstateEncryption's test-only seam, enabled for this crate from
//! `[dev-dependencies]` only. The seam is thread-local, and each import runs synchronously on the
//! test's own thread. Every test therefore builds its fixture and its estate first, and only the
//! VaultKit call runs inside `with_sqlite_initialize_override`.

mod support;
mod typed_refusals;
mod controls;
