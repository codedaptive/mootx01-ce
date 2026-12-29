//! commands/reindex/refuse_historical.rs — `refuse_historical`, the stamp
//! refusal `run` applies before the resident quiesce.

use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;

use genius_locus_kit::estate_database_classifier::sqlite_file;
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion, MigrationRequiredCause};
use genius_locus_kit_migrations::{compiled_floor, MigrationChainError};
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage};
use uuid::Uuid;

use crate::exit;

pub(super) fn refuse_historical(estate_path: &Path) -> Result<(), ExitCode> {
    let refuse = |reason: MigrationChainError| -> Result<(), ExitCode> {
        eprintln!("mootx01 reindex: keyword reindex failed: {reason}");
        Err(ExitCode::from(exit::FAILURE))
    };
    match sqlite_file(estate_path) {
        Ok(Some(_)) => return Ok(()),
        Ok(None) => {}
        Err(e) => return refuse(MigrationChainError::from(e)),
    }
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: estate_path.to_string_lossy().into_owned(),
            busy_timeout_secs: 5.0,
        },
    );
    let storage = match SqliteStorage::new(config) {
        Ok(storage) => storage,
        Err(e) => {
            eprintln!("mootx01 reindex: keyword reindex failed: {e}");
            return Err(ExitCode::from(exit::FAILURE));
        }
    };
    match EstateFormatStore::new(Arc::new(storage)).read_if_present() {
        Err(e) => refuse(MigrationChainError::from(e)),
        Ok(None) => refuse(MigrationChainError::MigrationRequired { cause: MigrationRequiredCause::Unstamped }),
        Ok(Some(found)) if found < EstateFormatVersion::CURRENT => {
            refuse(match compiled_floor().filter(|floor| found < *floor) {
                Some(floor) => MigrationChainError::BelowCompiledFloor { found, floor },
                None => MigrationChainError::MigrationRequired {
                    cause: MigrationRequiredCause::FormatStamp { stored: found, required: EstateFormatVersion::CURRENT },
                },
            })
        }
        Ok(Some(_)) => Ok(()),
    }
}
