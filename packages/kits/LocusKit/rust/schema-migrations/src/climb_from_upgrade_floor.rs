use crate::upgrade_declaration::upgrade_declaration;
use crate::{kg_fact_identity_backfill, KGFactForeignKeyResolver, KGFactIdentityBackfillReport,
    LocusKitSchemaUpgradeError};
use locus_kit::error::LocusKitError;
use persistence_kit::{BackendConfiguration, IsolationLevel, Storage};
use persistence_kit_schema_migrations::{migrate_schema, SchemaMigrationError, SchemaUpgradeAdmission};

pub(crate) fn climb_from_upgrade_floor(
    storage: &dyn Storage,
    admission: &SchemaUpgradeAdmission,
    resolver: &dyn KGFactForeignKeyResolver,
) -> Result<Option<KGFactIdentityBackfillReport>, LocusKitSchemaUpgradeError> {
    if matches!(&storage.configuration().backend, BackendConfiguration::Postgresql { .. }) {
        return Err(LocusKitSchemaUpgradeError::LocusKit(LocusKitError::NotSupported(
            "LocusKit schema 10 cannot be upgraded on PostgreSQL: migrateSchema does not join the upgrade transaction".into(),
        )));
    }
    let mut backfill = Ok(None);
    storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        backfill = match migrate_schema(storage, &upgrade_declaration(19), Some(admission)) {
            Ok(()) => Ok(Some(kg_fact_identity_backfill::run(txn.row_store().as_ref(), resolver)?)),
            Err(SchemaMigrationError::NotAdmitted(refusal)) => Err(refusal),
            Err(SchemaMigrationError::Storage(error)) => return Err(error),
        };
        Ok(())
    })?;
    backfill.map_err(LocusKitSchemaUpgradeError::NotAdmitted)
}
