use genius_locus_kit::estate_format::{EstateFormatError, EstateFormatVersion, MigrationRequiredCause};
use persistence_kit_schema_migrations::SchemaUpgradeNotAdmitted;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PreferenceTableMigrationError {
    NotAdmitted(SchemaUpgradeNotAdmitted),
    MigrationRequired { cause: MigrationRequiredCause },
    BelowCompiledFloor { found: EstateFormatVersion, floor: EstateFormatVersion },
    UnsupportedFuture { found: EstateFormatVersion, current: EstateFormatVersion },
    Unreadable,
    NotAnObject,
    RepeatsAKey,
    SectionNotAnObject(String),
    NotAString(String),
    Unwritten(String),
    Storage(String),
}

impl std::fmt::Display for PreferenceTableMigrationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotAdmitted(error) => error.fmt(f),
            Self::MigrationRequired { cause } => cause.fmt(f),
            Self::BelowCompiledFloor { found, floor } => {
                EstateFormatError::BelowCompiledFloor { found: *found, floor: *floor }.fmt(f)
            }
            Self::UnsupportedFuture { found, current } => {
                crate::MigrationChainError::UnsupportedFuture { found: *found, current: *current }.fmt(f)
            }
            Self::Unreadable => f.write_str("config.json is unreadable"),
            Self::NotAnObject => f.write_str("config.json is not a well formed JSON object"),
            Self::RepeatsAKey => f.write_str("config.json repeats a key"),
            Self::SectionNotAnObject(section) => write!(f, "config.json {section} is not a JSON object"),
            Self::NotAString(key) => write!(f, "config.json {key} is not a string"),
            Self::Unwritten(reason) | Self::Storage(reason) => f.write_str(reason),
        }
    }
}

impl std::error::Error for PreferenceTableMigrationError {}

impl From<EstateFormatError> for PreferenceTableMigrationError {
    fn from(error: EstateFormatError) -> Self {
        match error {
            EstateFormatError::MigrationRequired { cause, .. } => Self::MigrationRequired { cause },
            EstateFormatError::BelowCompiledFloor { found, floor } => Self::BelowCompiledFloor { found, floor },
            EstateFormatError::Unsupported { found, current } => Self::UnsupportedFuture { found, current },
            EstateFormatError::Storage(reason) => Self::Storage(reason),
        }
    }
}

impl From<persistence_kit::StorageError> for PreferenceTableMigrationError {
    fn from(error: persistence_kit::StorageError) -> Self {
        Self::Storage(error.to_string())
    }
}
