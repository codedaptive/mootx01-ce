// classify_existing_sqlite.rs: classifies a storage over an existing non-empty SQLite file.

use crate::estate_format::EstateFormatError;
use persistence_kit::Storage;

use super::ledger_state::ledger_state;
use super::EstateDatabaseState;

/// SQLite, on a storage over an existing non-empty file (`sqlite_file`
/// returned `Ok(None)`), before any store opens on it. Never `New`: on SQLite
/// only `sqlite_file` mints the token, so `has_no_tables` is not read. An
/// absent ledger is `NotAnEstate` (S-234 R-1), even with no tables; a present ledger
/// is `MigrationRequired` without a stamp row and `Stamped` with one. Every
/// PersistenceKit failure is `EstateFormatError::Storage`.
pub fn classify_existing_sqlite(storage: &dyn Storage) -> Result<EstateDatabaseState, EstateFormatError> {
    ledger_state(storage)
}
