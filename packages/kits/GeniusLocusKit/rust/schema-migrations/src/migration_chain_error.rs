use persistence_kit_schema_migrations::SchemaUpgradeNotAdmitted;
use genius_locus_kit::estate_format::{EstateFormatError, EstateFormatVersion, MigrationRequiredCause};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MigrationChainError {
    BelowCompiledFloor {
        found: EstateFormatVersion,
        floor: EstateFormatVersion,
    },
    UnsupportedFuture {
        found: EstateFormatVersion,
        current: EstateFormatVersion,
    },
    NoHistoricalMigrationsCompiled {
        found: EstateFormatVersion,
        current: EstateFormatVersion,
    },
    Storage(String),
    NotAdmitted(SchemaUpgradeNotAdmitted),
    Capsule(String),
    MigrationRequired { cause: MigrationRequiredCause },
    NotNewDatabase { found: EstateFormatVersion },
    TokenForAnotherDatabase,
}

impl std::fmt::Display for MigrationChainError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BelowCompiledFloor { found, floor } => {
                EstateFormatError::BelowCompiledFloor { found: *found, floor: *floor }.fmt(f)
            }
            Self::UnsupportedFuture { found, current } => {
                write!(f, "estate format {found} is newer than this GLK {current} runtime")
            }
            Self::NoHistoricalMigrationsCompiled { current, .. } => {
                write!(f, "this GLK {current} build contains no historical migration capsules")
            }
            Self::NotAdmitted(error) => error.fmt(f),
            Self::Storage(reason) => write!(f, "estate-format store: {reason}"),
            Self::Capsule(reason) => write!(f, "{reason}"),
            Self::MigrationRequired { cause } => write!(f, "{cause}"),
            Self::NotNewDatabase { found } => write!(
                f,
                "estate format {found} is already stamped; only a new database takes the current layout"
            ),
            Self::TokenForAnotherDatabase => {
                write!(f, "the new-database token was minted for another database")
            }
        }
    }
}

impl std::error::Error for MigrationChainError {}

impl From<SchemaUpgradeNotAdmitted> for MigrationChainError {
    fn from(error: SchemaUpgradeNotAdmitted) -> Self {
        Self::NotAdmitted(error)
    }
}

impl From<EstateFormatError> for MigrationChainError {
    fn from(error: EstateFormatError) -> Self {
        match error {
            EstateFormatError::MigrationRequired { cause, .. } => Self::MigrationRequired { cause },
            EstateFormatError::BelowCompiledFloor { found, floor } => Self::BelowCompiledFloor { found, floor },
            other => Self::Storage(other.to_string()),
        }
    }
}
