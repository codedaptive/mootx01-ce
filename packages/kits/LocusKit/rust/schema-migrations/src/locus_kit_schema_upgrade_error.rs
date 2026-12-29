mod impl_from_schema_migration_error_for_locus_kit_schema_upgrade_error;

use locus_kit::error::LocusKitError;
use persistence_kit::StorageError;
use persistence_kit_schema_migrations::SchemaUpgradeNotAdmitted;
use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub enum LocusKitSchemaUpgradeError {
    NotAdmitted(SchemaUpgradeNotAdmitted),
    LocusKit(LocusKitError),
}

impl fmt::Display for LocusKitSchemaUpgradeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAdmitted(error) => fmt::Display::fmt(error, f),
            Self::LocusKit(error) => fmt::Display::fmt(error, f),
        }
    }
}

impl std::error::Error for LocusKitSchemaUpgradeError {}

impl From<StorageError> for LocusKitSchemaUpgradeError {
    fn from(error: StorageError) -> Self {
        Self::LocusKit(LocusKitError::Storage(error))
    }
}
