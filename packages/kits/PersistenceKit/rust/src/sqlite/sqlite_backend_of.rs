//! The path and busy timeout of a `Sqlite` backend configuration.

use super::*;

/// The path and busy timeout of a `Sqlite` backend configuration; any other
/// backend is `BackendError`.
pub(super) fn sqlite_backend_of(config: &EstateConfiguration) -> StorageResult<(String, f64)> {
    match &config.backend {
        BackendConfiguration::Sqlite {
            path,
            busy_timeout_secs,
        } => Ok((path.clone(), *busy_timeout_secs)),
        _ => Err(StorageError::BackendError {
            underlying: "SqliteStorage requires a Sqlite backend configuration".into(),
        }),
    }
}
