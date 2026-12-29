//! `classify_postgres_estate`: classifies a PostgreSQL database before any store is built on it.

use genius_locus_kit::estate_database_classifier::{classify, EstateDatabaseState};
use genius_locus_kit::estate_format::{EstateFormatError, EstateFormatVersion, MigrationRequiredCause};
use genius_locus_kit::NewEstateDatabase;
use persistence_kit::postgres::PostgresStorage;
use persistence_kit::redact_postgres_secrets;

use crate::admit_existing_sqlite_estate::{estate_format_refusal, NOT_AN_ESTATE_REASON};
use crate::server::redact_postgres_url;

use super::{estate_format_reason, postgres_storage_configuration};

pub(super) fn classify_postgres_estate(conn_str: &str) -> Result<Option<NewEstateDatabase>, String> {
    let refusal = |reason: String| {
        redact_postgres_secrets(
            &format!("aria-mcp: cannot open PostgreSQL estate at {}: {reason}", redact_postgres_url(conn_str)),
            conn_str,
        )
    };
    let storage = PostgresStorage::new(postgres_storage_configuration(conn_str)).map_err(|e| refusal(e.to_string()))?;
    let current = EstateFormatVersion::CURRENT;
    let error = match classify(&storage).map_err(|e| refusal(estate_format_reason(&e)))? {
        EstateDatabaseState::New(new_database) => return Ok(Some(new_database)),
        EstateDatabaseState::NotAnEstate => return Err(refusal(NOT_AN_ESTATE_REASON.to_string())),
        EstateDatabaseState::Stamped(found) if found == current => return Ok(None),
        EstateDatabaseState::Stamped(found) if found > current => EstateFormatError::Unsupported { found, current },
        EstateDatabaseState::Stamped(found) => EstateFormatError::MigrationRequired {
            current,
            cause: MigrationRequiredCause::FormatStamp { stored: found, required: current },
        },
        EstateDatabaseState::MigrationRequired => {
            EstateFormatError::MigrationRequired { current, cause: MigrationRequiredCause::Unstamped }
        }
    };
    Err(refusal(estate_format_refusal(&error).to_string()))
}
