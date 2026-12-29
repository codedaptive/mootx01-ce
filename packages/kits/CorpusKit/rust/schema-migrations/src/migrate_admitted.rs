use crate::CorpusSchemaUpgradeError;
use corpus_kit::schema_upgrade_seam::store_unavailable;
use persistence_kit::{SchemaDeclaration, Storage};
use persistence_kit_schema_migrations::{migrate_schema, SchemaMigrationError, SchemaUpgradeAdmission};

pub(crate) fn migrate_admitted(
    storage: &dyn Storage,
    declaration: &SchemaDeclaration,
    admission: &SchemaUpgradeAdmission,
    step: &str,
) -> Result<(), CorpusSchemaUpgradeError> {
    migrate_schema(storage, declaration, Some(admission)).map_err(|error| match error {
        SchemaMigrationError::NotAdmitted(error) => error.into(),
        SchemaMigrationError::Storage(error) => store_unavailable(step, error).into(),
    })
}
