//! SnapshotId: the opaque, string-typed identifier of a snapshot.

/// Opaque identifier for a snapshot. String-typed for cross-backend
/// portability (SQLite TEXT PK, PostgreSQL TEXT PK, InMemory dict key).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SnapshotId {
    pub raw_value: String,
}

impl SnapshotId {
    pub fn new(raw_value: impl Into<String>) -> Self {
        SnapshotId {
            raw_value: raw_value.into(),
        }
    }

    /// Mint a new snapshot id from a UUID.
    pub fn mint() -> Self {
        SnapshotId {
            raw_value: uuid::Uuid::new_v4().to_string(),
        }
    }
}

impl std::fmt::Display for SnapshotId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.raw_value)
    }
}
