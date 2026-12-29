//! `InMemoryDatasetStore`: the in-memory `DatasetStore`, its tables and its catalog fact.

mod dataset_store_impl;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Arc, Mutex};

use crate::error::{StorageError, StorageResult};
use crate::types::{ColumnType, TypedValue};

/// In-memory table for dataset storage.
struct InMemoryDatasetTable {
    /// Declared primary-key column (when provided at `create_dataset`).
    pk_column: Option<String>,
    /// Column names declared at the first `create_dataset`: the set a
    /// projected `query_rows` is checked against (S-190).
    declared_columns: HashSet<String>,
    column_types: HashMap<String, ColumnType>,
    /// Rows keyed by monotone insertion counter. Dataset rows have no UUID
    /// primary key unless the user declares one; the counter provides a
    /// stable insertion-order key for iteration.
    rows: BTreeMap<u64, BTreeMap<String, TypedValue>>,
    /// Monotone counter for generating internal row keys.
    next_key: u64,
}

/// In-memory dataset state: one table per dataset UUID.
#[derive(Default)]
struct InMemoryDatasetState {
    tables: HashMap<String, InMemoryDatasetTable>,
}

/// In-memory implementation of `DatasetStore`.
///
/// Used in tests and rapid-iteration environments; not persisted across process
/// runs. Mirrors the behavior of `SqliteDatasetStoreShim` (in `sqlite/sqlite_dataset_store_shim.rs`).
pub struct InMemoryDatasetStore {
    state: Arc<Mutex<InMemoryDatasetState>>,
}

impl Default for InMemoryDatasetStore {
    fn default() -> Self {
        InMemoryDatasetStore {
            state: Arc::new(Mutex::new(InMemoryDatasetState::default())),
        }
    }
}

impl InMemoryDatasetStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// Reads the actual catalog so storage facts track dataset creation and
    /// removal without a second presence ledger.
    pub(crate) fn has_no_tables(&self) -> StorageResult<bool> {
        Ok(self.state.lock().map_err(|_| StorageError::BackendError {
            underlying: "has_no_tables: in-memory dataset catalog lock poisoned".to_string(),
        })?.tables.is_empty())
    }
}
