//! `EstateStorageBackend::label`: the backend's admin-surface label.

use super::EstateStorageBackend;

impl EstateStorageBackend {
    /// The label `/api/admin/estates` reports.
    pub fn label(self) -> &'static str {
        match self {
            EstateStorageBackend::Sqlite => "SQLite",
            EstateStorageBackend::Postgresql => "PostgreSQL",
            EstateStorageBackend::InMemory => "InMemory",
        }
    }
}
