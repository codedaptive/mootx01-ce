use std::fmt;

use persistence_kit::StorageError;
use persistence_kit_schema_migrations::SchemaUpgradeNotAdmitted;

use crate::StatsStoreUpgradeError;

impl From<SchemaUpgradeNotAdmitted> for StatsStoreUpgradeError {
    fn from(error: SchemaUpgradeNotAdmitted) -> Self {
        Self::NotAdmitted(error)
    }
}

impl From<StorageError> for StatsStoreUpgradeError {
    fn from(error: StorageError) -> Self {
        Self::Storage(error)
    }
}

impl fmt::Display for StatsStoreUpgradeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAdmitted(error) => error.fmt(f),
            Self::Storage(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for StatsStoreUpgradeError {}
