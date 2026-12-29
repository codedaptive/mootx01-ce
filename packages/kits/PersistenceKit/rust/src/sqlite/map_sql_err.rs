use super::*;

pub fn map_sql_err(e: rusqlite::Error, table: &str) -> StorageError {
    let msg = e.to_string();
    if msg.contains("append-only") {
        StorageError::AppendOnlyViolation {
            table: table.to_string(),
        }
    } else if msg.contains("UNIQUE") {
        StorageError::DuplicateKey {
            table: table.to_string(),
            key: "(unique constraint)".into(),
        }
    } else {
        StorageError::BackendError { underlying: msg }
    }
}
