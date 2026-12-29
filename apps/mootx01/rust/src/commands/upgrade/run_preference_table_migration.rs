use super::*;

pub(super) fn run_preference_table_migration(record: &EstateRecord, admission: &persistence_kit_schema_migrations::SchemaUpgradeAdmission, now_ms: i64) -> StepResult {
    let settings_dir = aria_mcp::runtime::settings_directory_for(record);
    run_preference_table_migration_in(record, admission, now_ms, &settings_dir, &|| {
        EstateCatalog::load().map(|catalog| Some(catalog.records().to_vec()))
            .map_err(StepCause::owner_display)
    })
}
