// GLK's `NewEstateDatabase` token for a new InMemory storage or SQLite file, or the refusal.
// Shared by `make_storage` and the `test-support` seam.

use std::path::Path;

use genius_locus_kit::estate_database_classifier::{classify, sqlite_file};
use genius_locus_kit::estate_format::EstateFormatError;
use genius_locus_kit::{EstateDatabaseState, NewEstateDatabase};
use persistence_kit::storage::Storage;

use super::AdminError;

/// GLK's token for an InMemory storage no store has opened on yet, or the refusal.
pub(super) fn new_in_memory_database(storage: &dyn Storage) -> Result<NewEstateDatabase, AdminError> {
    match classify(storage) {
        Ok(EstateDatabaseState::New(new_database)) => Ok(new_database),
        Ok(other) => Err(AdminError::EngineFailure {
            reason: format!("source database is not new: {other:?}"),
        }),
        Err(e) => Err(unclassified_database(e)),
    }
}

/// GLK's token for the SQLite file at `path`, read before any storage opens on it, or the
/// refusal. A path that already holds a database is refused untouched.
pub(super) fn new_sqlite_database(path: &str) -> Result<NewEstateDatabase, AdminError> {
    match sqlite_file(Path::new(path)) {
        Ok(Some(new_database)) => Ok(new_database),
        Ok(None) => Err(AdminError::EngineFailure {
            reason: format!("source database is not new: {path} already holds a database"),
        }),
        Err(e) => Err(unclassified_database(e)),
    }
}

fn unclassified_database(e: EstateFormatError) -> AdminError {
    AdminError::EngineFailure {
        reason: format!("source database could not be classified: {e:?}"),
    }
}
