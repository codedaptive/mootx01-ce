// classify.rs: classifies a storage on which no store has opened.

use crate::estate_format::EstateFormatError;
use persistence_kit::storage::BackendConfiguration;
use persistence_kit::Storage;

use super::estate_database_identity::EstateDatabaseIdentity;
use super::ledger_state::{ledger_state, storage_error};
use super::{EstateDatabaseState, NewEstateDatabase};

/// Classify `storage`, on which no store has opened. Read only (neither
/// PersistenceKit catalog read creates anything).
///
/// The reads, in order:
/// 1. PostgreSQL and InMemory: a storage with no tables is `New`, returned
///    before any other read, so not even the stamp table's declaration is
///    registered. A SQLite storage (`BackendConfiguration::Sqlite`) skips this
///    read and is never `New`: only `sqlite_file`, on the path before the
///    storage is built, mints a SQLite token (S-234 R-1, S-518).
/// 2. No PersistenceKit ledger is `NotAnEstate` (S-234 R-1): tables without one on
///    PostgreSQL and InMemory, or any SQLite storage without one.
/// 3. A present ledger is `MigrationRequired` without a stamp row and
///    `Stamped` with one.
///
/// A `New` token carries the storage's identity. Every PersistenceKit failure
/// is `EstateFormatError::Storage`, never `New`.
pub fn classify(storage: &dyn Storage) -> Result<EstateDatabaseState, EstateFormatError> {
    if matches!(storage.configuration().backend, BackendConfiguration::Sqlite { .. }) {
        return ledger_state(storage);
    }
    if storage.has_no_tables().map_err(storage_error)? {
        return Ok(EstateDatabaseState::New(NewEstateDatabase { identity: EstateDatabaseIdentity::of(storage)? }));
    }
    ledger_state(storage)
}
