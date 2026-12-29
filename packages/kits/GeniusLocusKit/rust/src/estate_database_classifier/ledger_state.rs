// ledger_state.rs: the ledger read and the stamp read the classifiers share.

use crate::estate_format::{EstateFormatError, EstateFormatStore};
use persistence_kit::{SchemaLedgerVersion, Storage};

use super::EstateDatabaseState;

/// The kit id whose ledger row the classifier reads. Any kit id answers the
/// one question asked here (does the ledger exist); the format kit's own id is
/// used so a present ledger also reports the stamp table's registration.
const FORMAT_KIT_ID: &str = "GLKEstateFormat";

/// The ledger read and, when the ledger exists, the stamp read: `NotAnEstate`,
/// `MigrationRequired` or `Stamped`. Never `New`.
pub(super) fn ledger_state(storage: &dyn Storage) -> Result<EstateDatabaseState, EstateFormatError> {
    match storage.schema_ledger_version_for(FORMAT_KIT_ID).map_err(storage_error)? {
        SchemaLedgerVersion::Absent => Ok(EstateDatabaseState::NotAnEstate),
        SchemaLedgerVersion::Version(_) => stamped_state(storage),
    }
}

pub(super) fn storage_error(error: persistence_kit::StorageError) -> EstateFormatError {
    EstateFormatError::Storage(error.to_string())
}

fn stamped_state(storage: &dyn Storage) -> Result<EstateDatabaseState, EstateFormatError> {
    Ok(match EstateFormatStore::read_if_present_on(storage)? {
        None => EstateDatabaseState::MigrationRequired,
        Some(found) => EstateDatabaseState::Stamped(found),
    })
}
