use std::path::Path;

use crate::{BackendConfiguration, EstateConfiguration, StorageError, StorageResult};

/// The `Sqlite` backend's path, or `""` for any other backend; for messages.
pub(super) fn backend_path(config: &EstateConfiguration) -> &str {
    match &config.backend {
        BackendConfiguration::Sqlite { path, .. } => path,
        _ => "",
    }
}

/// The path and busy timeout of a `Sqlite` backend configuration that names an
/// estate file. Admission requires a file at a path, so everything else is
/// `InvalidConfiguration`, as in the Swift
/// port (the ordinary constructor's own refusals are unchanged):
///
/// - a backend that is not `Sqlite`;
/// - the empty path, `":memory:"`, and any path whose final component is
///   `":memory:"` (the Swift port's `lastPathComponent` rule);
/// - a SQLite URI (`file:` prefix). This port opens with `SQLITE_OPEN_URI`, so
///   SQLite would read such a string as a URI (an in-memory database, or a
///   file other than the one the `lstat` steps saw), while the guards, the
///   `lstat` would treat it as a relative path. The Swift
///   port opens without URI support and its configuration is a file URL, so it
///   has no such path.
pub(super) fn file_backend_of(config: &EstateConfiguration) -> StorageResult<(String, f64)> {
    let BackendConfiguration::Sqlite { path, busy_timeout_secs } = &config.backend else {
        return Err(StorageError::InvalidConfiguration {
            reason: "the admission open needs a Sqlite backend configuration".to_string(),
        });
    };
    let names_memory = Path::new(path).file_name().is_some_and(|name| name == ":memory:");
    if path.is_empty() || path == ":memory:" || names_memory || path.starts_with("file:") {
        return Err(StorageError::InvalidConfiguration {
            reason: format!(
                "the admission open needs an estate file path, not {path:?}"
            ),
        });
    }
    Ok((path.clone(), *busy_timeout_secs))
}
