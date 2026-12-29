use super::LocusKitSchemaUpgradeError;
use locus_kit::error::LocusKitError;
use persistence_kit_schema_migrations::SchemaMigrationError;

impl From<SchemaMigrationError> for LocusKitSchemaUpgradeError {
    fn from(error: SchemaMigrationError) -> Self {
        match error {
            SchemaMigrationError::NotAdmitted(refusal) => Self::NotAdmitted(refusal),
            SchemaMigrationError::Storage(error) => Self::LocusKit(LocusKitError::Storage(error)),
        }
    }
}
