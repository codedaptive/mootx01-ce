mod impl_display_for_schema_migration_error;
mod impl_error_for_schema_migration_error;
mod impl_from_schema_upgrade_not_admitted_for_schema_migration_error;
mod impl_from_storage_error_for_schema_migration_error;

use crate::SchemaUpgradeNotAdmitted;
use persistence_kit::StorageError;

#[derive(Debug, PartialEq)]
pub enum SchemaMigrationError {
    NotAdmitted(SchemaUpgradeNotAdmitted),
    Storage(StorageError),
}
