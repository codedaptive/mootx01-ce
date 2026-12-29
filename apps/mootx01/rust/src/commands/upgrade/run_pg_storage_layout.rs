use super::*;
use persistence_kit::{ARCHIVE_MANIFEST_TABLE_NAME, ARCHIVE_SCHEMA_NAME};
use persistence_kit_schema_migrations::{upgrade_storage_layout, SchemaUpgradeAdmission};

pub(super) fn run_pg_storage_layout(record: &EstateRecord, admission: &SchemaUpgradeAdmission) -> StepResult {
    let genius_locus_kit::EstateBackend::Postgresql { connection_string } = &record.backend else {
        return Ok(());
    };
    with_resident_daemon_quiesced(&record.pid_path(), "PostgreSQL storage layout upgrade", &PlatformDaemon, || {
        let failed = |error: StepCause| {
            println!("  ✗ PostgreSQL storage layout upgrade failed: {error}");
            error
        };
        let storage = open_postgres_estate(connection_string).map_err(failed)?;
        let moved = upgrade_storage_layout(&storage, Some(admission))
            .map_err(|error| failed(StepCause::owner_display(error)))?
            .archived_relations;
        if !moved.is_empty() {
            println!("  ✓ PostgreSQL estate-ID schemas: moved {} relation(s) into {ARCHIVE_SCHEMA_NAME} (manifest {ARCHIVE_MANIFEST_TABLE_NAME}); nothing deleted", moved.len());
            for relation in &moved {
                println!("    {}.{} -> {ARCHIVE_SCHEMA_NAME}.{}", relation.source_schema, relation.source_name, relation.archived_name);
            }
        }
        Ok(())
    }).unwrap_or(Err(StepCause::Refused(StepRefusal::Quiesce)))
}
