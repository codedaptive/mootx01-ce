// estate_database_identity.rs: which database a storage is, the identity a new-database token binds to.

use crate::estate_format::EstateFormatError;
use persistence_kit::storage::BackendConfiguration;
use persistence_kit::Storage;
use std::path::Path;

/// Which database a storage is, read from its `EstateConfiguration`
/// (`Storage::configuration()`, which wrappers forward):
/// - SQLite: the database path with its parent directory canonicalized
///   (`std::fs::canonicalize`) and the file name joined back on. The parent
///   must resolve; the file itself need not exist.
/// - PostgreSQL: the connection string, exactly as configured.
/// - InMemory: the configured estate id.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(super) enum EstateDatabaseIdentity {
    Sqlite(String),
    Postgresql(String),
    InMemory(uuid::Uuid),
}

impl EstateDatabaseIdentity {
    /// `Err(Storage)` when a SQLite parent directory does not resolve.
    pub(super) fn of(storage: &dyn Storage) -> Result<Self, EstateFormatError> {
        let configuration = storage.configuration();
        match &configuration.backend {
            BackendConfiguration::Sqlite { path, .. } => Self::of_sqlite_path(Path::new(path)),
            BackendConfiguration::Postgresql { connection_string, .. } => {
                Ok(Self::Postgresql(connection_string.clone()))
            }
            BackendConfiguration::InMemory => Ok(Self::InMemory(configuration.estate_id)),
        }
    }

    /// A path with no parent or no file name (`/`, `..`) has no identity, nor
    /// does one whose parent cannot be canonicalized; a bare file name's
    /// parent is the empty path, which does not canonicalize.
    pub(super) fn of_sqlite_path(path: &Path) -> Result<Self, EstateFormatError> {
        let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else {
            return Err(EstateFormatError::Storage(format!(
                "cannot resolve the parent directory of the database path {}",
                path.display()
            )));
        };
        let parent = std::fs::canonicalize(parent).map_err(|error| {
            EstateFormatError::Storage(format!(
                "cannot resolve the parent directory of the database path {}: {error}",
                path.display()
            ))
        })?;
        Ok(Self::Sqlite(parent.join(name).to_string_lossy().into_owned()))
    }
}
