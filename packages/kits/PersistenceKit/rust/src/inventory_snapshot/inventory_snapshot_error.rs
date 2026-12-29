//! InventorySnapshotError: why a capture failed.

use crate::error::StorageError;

/// Snapshot capture failed before a usable result was produced.
#[derive(Debug, Clone, PartialEq)]
pub enum InventorySnapshotError {
    Storage(StorageError),
    LimitExceedsProduction {
        limit: String,
        requested: usize,
        maximum: usize,
    },
    RowLimitExceeded { table: String, limit: usize },
    ByteLimitExceeded { limit: usize },
}

impl From<StorageError> for InventorySnapshotError {
    fn from(error: StorageError) -> Self {
        Self::Storage(error)
    }
}

impl std::fmt::Display for InventorySnapshotError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Storage(error) => write!(f, "inventory snapshot storage error: {error}"),
            Self::LimitExceedsProduction {
                limit,
                requested,
                maximum,
            } => write!(
                f,
                "inventory snapshot {limit} exceeds production ceiling: {requested} > {maximum}"
            ),
            Self::RowLimitExceeded { table, limit } => {
                write!(f, "inventory snapshot row limit exceeded for {table}: {limit}")
            }
            Self::ByteLimitExceeded { limit } => {
                write!(f, "inventory snapshot serialized byte limit exceeded: {limit}")
            }
        }
    }
}

impl std::error::Error for InventorySnapshotError {}
