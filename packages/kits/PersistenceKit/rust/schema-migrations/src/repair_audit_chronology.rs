use crate::repair_audit_chronology_in_transaction::repair_audit_chronology_in_transaction;
use crate::{
    require_schema_upgrade_admission, AuditChronologyRepairReport, SchemaMigrationError,
    SchemaUpgradeAdmission,
};
use persistence_kit::schema_migrations_seam::{sqlite_layout_write, sqlite_storage_layout_version};
use persistence_kit::timestamp::format_iso8601;
use persistence_kit::{SqliteStorage, Storage, StorageError, STORAGE_LAYOUT_KIT_ID, STORAGE_LAYOUT_VERSION};

pub fn repair_audit_chronology(
    storage: &SqliteStorage,
    admission: Option<&SchemaUpgradeAdmission>,
    now_ms: i64,
) -> Result<AuditChronologyRepairReport, SchemaMigrationError> {
    require_schema_upgrade_admission(admission)?;
    let timestamp = format_iso8601(now_ms);
    if timestamp == "1970-01-01T00:00:00.000Z" {
        return Err(StorageError::InvalidConfiguration {
            reason: "audit chronology repair now must not format to the epoch sentinel".into(),
        }.into());
    }
    let empty = AuditChronologyRepairReport { rows_repaired: 0, rebuilt_indexes: Vec::new() };
    if storage.current_schema_version_for(STORAGE_LAYOUT_KIT_ID)? >= STORAGE_LAYOUT_VERSION {
        return Ok(empty);
    }
    Ok(sqlite_layout_write(storage, "repair_audit_chronology", |conn| {
        if sqlite_storage_layout_version(conn)? >= STORAGE_LAYOUT_VERSION {
            return Ok(None);
        }
        repair_audit_chronology_in_transaction(conn, &timestamp).map(Some)
    })?.unwrap_or(empty))
}
