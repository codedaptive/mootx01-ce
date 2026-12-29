//! `admit_existing_sqlite_estate`: the format check of an existing SQLite
//! estate file, with the refusal texts only it writes.

use genius_locus_kit::estate_database_classifier::{classify_existing_sqlite, EstateDatabaseState};
use genius_locus_kit::estate_format::{EstateFormatError, EstateFormatVersion, MigrationRequiredCause};
use persistence_kit::storage::{BackendConfiguration, EstateConfiguration, Storage};
use persistence_kit::SqliteStorage;
use uuid::Uuid;

use super::{estate_format_refusal, NOT_AN_ESTATE_REASON};
use crate::estate_registry::SQLITE_BUSY_TIMEOUT_SECS;

/// Why a database with `_storagekit_audit` but no schema ledger is refused:
/// PersistenceKit wrote that file before it kept a ledger, so it is an
/// estate that `mootx01 upgrade` brings current, not someone else's data.
const PRE_LEDGER_REASON: &str =
    "the estate predates the PersistenceKit schema ledger; run mootx01 upgrade with the estate stopped";

/// Requires the existing SQLite file at `path` (`sqlite_file` answered
/// `Ok(None)`) to be an estate at the current estate format. The file is opened
/// with PersistenceKit's `SqliteStorage::admit`, which makes no journal-mode
/// change and restores no `db.key`, and classified through that
/// storage with GeniusLocusKit's `classify_existing_sqlite`:
/// - the current stamp is `Ok(())`;
/// - no schema ledger, with the storage's `audit_table_exists` answering
///   `true`, is refused as
///   `aria-mcp: cannot open SQLite estate at {path:?}: {PRE_LEDGER_REASON}`;
/// - no schema ledger and no audit table is refused as
///   `aria-mcp: cannot open SQLite estate at {path:?}: {NOT_AN_ESTATE_REASON}`;
/// - a ledger with no stamp, an older or a newer stamp, and a failed read are
///   refused through `estate_format_refusal`;
/// - an admission error, a failed audit-table read, or a file gone before it
///   is admitted, is refused as
///   `aria-mcp: cannot open SQLite estate at {path:?}: {reason}`.
///
/// The storage is dropped unactivated when this returns: an admitted storage's
/// close does not checkpoint, so a refused file keeps its main file and `-wal`
/// bytes (SQLite's read may still add an empty `-wal` and a `-shm` beside a WAL
/// file, and roll back a hot `-journal`). An admitted estate is opened again by
/// `SqliteDrawerStore::from_path`, the ordinary open.
pub(crate) fn admit_existing_sqlite_estate(path: &str) -> Result<(), String> {
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.to_string(),
            busy_timeout_secs: SQLITE_BUSY_TIMEOUT_SECS,
        },
    );
    let refused = |reason: &dyn std::fmt::Display| format!("aria-mcp: cannot open SQLite estate at {path:?}: {reason}");
    let storage = SqliteStorage::admit(config).map_err(|e| refused(&e))?.ok_or_else(|| {
        refused(&format!("the database at {path} disappeared before it could be opened"))
    })?;
    let current = EstateFormatVersion::CURRENT;
    let error = match classify_existing_sqlite(&storage) {
        Ok(EstateDatabaseState::Stamped(found)) if found == current => return Ok(()),
        Ok(EstateDatabaseState::Stamped(found)) if found > current => EstateFormatError::Unsupported { found, current },
        Ok(EstateDatabaseState::Stamped(found)) => EstateFormatError::MigrationRequired {
            current,
            cause: MigrationRequiredCause::FormatStamp { stored: found, required: current },
        },
        Ok(EstateDatabaseState::MigrationRequired) => {
            EstateFormatError::MigrationRequired { current, cause: MigrationRequiredCause::Unstamped }
        }
        Ok(EstateDatabaseState::NotAnEstate) => {
            return Err(match storage.audit_table_exists() {
                Ok(true) => refused(&PRE_LEDGER_REASON),
                Ok(false) => refused(&NOT_AN_ESTATE_REASON),
                Err(e) => refused(&e),
            })
        }
        // Unreachable: on SQLite only `sqlite_file` mints a new-database token.
        Ok(EstateDatabaseState::New(_)) => {
            return Err(refused(&format!(
                "the classifier returned a new-database token for the existing file at {path}"
            )))
        }
        Err(error) => error,
    };
    Err(refused(&estate_format_refusal(&error)))
}
