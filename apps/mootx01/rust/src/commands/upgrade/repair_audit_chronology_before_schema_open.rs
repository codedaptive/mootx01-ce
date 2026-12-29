use persistence_kit::storage::Storage;
use persistence_kit_schema_migrations::{
    repair_audit_chronology, AuditChronologyRepairReport, SchemaMigrationError, SchemaUpgradeAdmission,
};

pub(crate) fn repair_audit_chronology_before_schema_open(
    storage: &persistence_kit::sqlite::SqliteStorage,
    admission: &SchemaUpgradeAdmission,
    now_ms: i64,
) -> Result<Option<AuditChronologyRepairReport>, SchemaMigrationError> {
    if storage.has_no_tables()? {
        return Ok(None);
    }
    repair_audit_chronology(storage, Some(admission), now_ms).map(Some)
}
