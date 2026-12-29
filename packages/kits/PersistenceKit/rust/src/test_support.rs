//! Test-only storage fault decorators and SQLite initialization overrides.
//!
//! # Purpose
//!
//! Several GLK verbs perform a "fail-closed pre-read" before their main
//! operation: they query a specific table (e.g. `"drawers"` in `expunge`,
//! `"kg_facts"` in `withdraw_kg_fact`) and surface any error as a
//! `VerbError::UnderlyingEstateFailure`. Nothing currently tests the
//! thrown-error branch because the in-memory backend never throws.
//!
//! `FaultCell`, `FaultingRowStore`, and `FaultingStorage` together provide a
//! minimal seam: arm the cell for a target table, call the verb, and the
//! `query` for that table returns the injected `StorageError`. Disarm to
//! restore normal behaviour and verify the row survived.
//!
//! # Usage
//!
//! ```ignore
//! let storage = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
//! let cell = FaultCell::for_table("drawers");
//! let faulting = Arc::new(FaultingStorage::new(
//!     storage.clone() as Arc<dyn Storage>,
//!     cell.clone(),
//! ));
//! // Open the estate through the faulting wrapper.
//! let store = InMemoryDrawerStore::with_dyn_storage(
//!     faulting as Arc<dyn Storage>, NOW, None,
//! ).unwrap();
//! let mut coord = EstateCoordinator::new();
//! let handle = coord.open(Arc::new(store), owner, 0, 100).unwrap();
//! // Seed a row, arm the fault, call the verb, assert the error, disarm.
//! cell.arm(StorageError::BackendUnavailable { reason: "INJECTED".into() });
//! let err = coord.expunge(&handle, &row_id, "op", true, NOW, AdjectiveSensitivity::Elevated, false).unwrap_err();
//! cell.disarm();
//! ```
//!
//! # Transactions
//!
//! `transaction` hands the block a transaction whose row store is a
//! `FaultingRowStore` over the inner transaction's own row store, as a
//! decorator must (PERSISTENCEKIT_SPEC B-2a): the armed fault applies inside a
//! block exactly as it does through `row_store()`. Blob and audit handles are
//! the inner transaction's own.

/// The real EstateEncryption test-only seam: one type identity and the same
/// thread-local override used by its SQLite open routes, not a separate wrapper.
/// The recorded production initialization result is read first; the override
/// replaces only the refusal decision, never the production record.
///
/// `with_sqlite_initialize_override` scopes installation to its closure and
/// restores the enclosing override on return or panic, including nested calls.
/// A spawned thread does not inherit the override. `initialiser_runs()` is 0
/// before the first result read and 1 afterward; the returned rc is cached.
/// The initialiser runs under a mutex and must not open through the same seam.
/// PersistenceKit maps a refused open to `StorageError::SqliteInitializeFailed { rc }`.
pub use estate_encryption::{SqliteInitializeOverride, with_sqlite_initialize_override};

// ── FaultCell ─────────────────────────────────────────────────────────────

mod fault_cell;
pub use fault_cell::FaultCell;

// ── FaultingRowStore ──────────────────────────────────────────────────────

mod faulting_row_store;
pub use faulting_row_store::FaultingRowStore;

// ── FaultingStorage ───────────────────────────────────────────────────────

mod faulting_storage;
mod faulting_transaction;
pub use faulting_storage::FaultingStorage;

// ── BlockHandleOnlyStorage ────────────────────────────────────────────────

mod block_handle_only_storage;
mod outer_handles;
pub use block_handle_only_storage::BlockHandleOnlyStorage;

pub use crate::sqlite::maintenance_volume_available_bytes::maintenance_volume_available_bytes;
pub use crate::postgres::statement_recorder::record_postgres_statements;
