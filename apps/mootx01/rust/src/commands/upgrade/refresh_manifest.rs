use super::*;

pub(super) fn refresh_manifest(record: &EstateRecord, admission: &persistence_kit_schema_migrations::SchemaUpgradeAdmission, now_ms: i64) -> StepResult {
    refresh_manifest_with(
        record,
        admission,
        now_ms,
        clear_plaintext_declaration_before_key,
        || persistence_kit::InstallKeyBackup::platform_default().map_err(StepCause::owner_display),
    )
}
