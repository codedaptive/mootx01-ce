// grant_store.rs — Durable grant store over a PersistenceKit `Storage`.
//
// Grant rows survive process restarts when the caller supplies a
// `SqliteStorage` instance (the default for production estates). The table
// layout is declared in `GrantStore::grants_table` (`grant_store/schema.rs`).
//
// Security posture (access-control fail-closed):
//   A grant row that cannot be decoded MUST surface an error and grant NOTHING.
//   Silent widening (fabricated epoch-0 issue dates) or fabricated defaults are
//   prohibited. The caller must receive an error and make an explicit decision.
//
// Concurrency / double-spend:
//   All writes go through the `Storage` `RowStore`, which provides the
//   per-storage synchronisation boundary. For the `InMemoryStorage` backend
//   (used in tests) the `Mutex<State>` inside the storage is the lock; for
//   `SqliteStorage` (production) WAL-mode SQLite serialises writes. In both
//   cases, `debit_budget` is a read-then-write pair on the same storage;
//   callers that need atomic debit-before-read must serialise at the
//   `EstateCoordinator` level (the Rust coordinator is `!Sync` behind a
//   `Mutex` in the MCP server, providing the same serial-dispatch guarantee
//   as an actor).
//
// The struct lives here so its pieces (`grant_store/`) reach its private
// `storage` field.

use std::sync::Arc;
use persistence_kit::storage::Storage;

mod debit_budget;
mod decode_lifetime_column;
mod decode_row;
mod decode_scope_column;
mod decode_storage_row;
mod existing;
mod grant_lifetime_serde;
mod grant_scope_serde;
mod grant_store_error;
mod grant_store_error_display;
mod legacy_refusal;
mod legacy_swift_form;
mod legacy_wire_form_fix_it;
mod read;
mod revoke;
mod row_from;
mod schema;
mod token_decoders;
mod unconverted_wire_form_fix_it;
mod unix_seconds;
mod wire_form;
mod write;
#[cfg(test)]
mod budget_and_revoke_tests;
#[cfg(test)]
mod count_rendezvous;
#[cfg(test)]
mod decode_row_tests;
#[cfg(test)]
mod rendezvous_count_storage;
#[cfg(test)]
mod rendezvous_count_storage_tests;
#[cfg(test)]
mod revoked_at_read_tests;
#[cfg(test)]
mod store_tests;
#[cfg(test)]
mod test_support;

pub(crate) use decode_lifetime_column::decode_lifetime_column;
pub(crate) use decode_scope_column::decode_scope_column;
pub use grant_store_error::GrantStoreError;
pub use legacy_wire_form_fix_it::legacy_wire_form_fix_it;
pub use unconverted_wire_form_fix_it::unconverted_wire_form_fix_it;
pub(crate) use unix_seconds::UNREADABLE_REVOCATION_UNIX_SECS;

/// Durable grant store backed by a PersistenceKit `Storage` instance.
///
/// Every public operation delegates to the `Storage`'s `RowStore`. For
/// production use, supply a `SqliteStorage`; for tests, `InMemoryStorage`
/// gives the same interface with no disk I/O.
///
/// Construction opens the `grants` table schema only.
pub struct GrantStore {
    storage: Arc<dyn Storage>,
}
