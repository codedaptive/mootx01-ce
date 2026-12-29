use crate::SynapseKitSchemaUpgradeError;
use persistence_kit_schema_migrations::SchemaMigrationError;
use synapsekit::SynapseKitError;

impl From<SchemaMigrationError> for SynapseKitSchemaUpgradeError {
    fn from(error: SchemaMigrationError) -> Self {
        match error {
            SchemaMigrationError::NotAdmitted(refusal) => Self::NotAdmitted(refusal),
            SchemaMigrationError::Storage(failure) => Self::Store(SynapseKitError::SchemaStoreFailed(failure)),
        }
    }
}
