use persistence_kit::{StorageError, StorageResult};
use rusqlite::Connection;
use crate::audit_chronology_index_healthy::audit_chronology_index_healthy;
use crate::audit_chronology_repair_columns::audit_chronology_repair_columns;
use crate::repair_legacy_migration_timestamps::repair_legacy_migration_timestamps;
use crate::audit_steps::{AUDIT_BACKFILL_FULL_HLC_SET, AUDIT_CHRONOLOGY_REPAIR_PREDICATE};
use crate::AuditChronologyRepairReport;
use persistence_kit::schema_migrations_seam::{
    SQLITE_AUDIT_CHRONO_INDEX as AUDIT_CHRONO_INDEX, SQLITE_AUDIT_INDEX as AUDIT_INDEX,
};

pub(super) fn repair_audit_chronology_in_transaction(
    conn: &Connection,
    timestamp: &str,
) -> StorageResult<AuditChronologyRepairReport> {
    let columns = audit_chronology_repair_columns(conn)?;
    let backend = |e: rusqlite::Error| StorageError::BackendError { underlying: e.to_string() };
    let additions: Vec<_> = [
        ("reason", "TEXT"),
        ("physical_time", "INTEGER NOT NULL DEFAULT 0"),
        ("logical_count", "INTEGER NOT NULL DEFAULT 0"),
        ("node_id", "INTEGER NOT NULL DEFAULT 0"),
    ].into_iter().filter(|(name, _)| !columns.iter().any(|column| column == name)).collect();
    let predicate = if additions.iter().any(|(name, _)| *name != "reason") {
        "1"
    } else {
        AUDIT_CHRONOLOGY_REPAIR_PREDICATE
    };
    let rows_repaired: i64 = conn.query_row(
        &format!(r#"SELECT COUNT(*) FROM "_storagekit_audit" NOT INDEXED WHERE {predicate}"#),
        [], |row| row.get(0),
    ).map_err(backend)?;
    for (name, definition) in additions {
        conn.execute_batch(&format!(r#"ALTER TABLE "_storagekit_audit" ADD COLUMN "{name}" {definition}"#))
            .map_err(backend)?;
    }
    for name in ["_storagekit_audit_hlc", "_storagekit_audit_row_hlc"] {
        let exists: bool = conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'index' AND name = ?1)",
            [name], |row| row.get(0),
        ).map_err(backend)?;
        if exists {
            conn.execute_batch(&format!(r#"DROP INDEX "{name}""#)).map_err(backend)?;
        }
    }
    repair_legacy_migration_timestamps(conn, timestamp)?;
    let mut rebuilt_indexes = Vec::new();
    for (name, columns, ddl) in [
        ("_storagekit_audit_chrono", &["physical_time", "logical_count", "node_id"][..], AUDIT_CHRONO_INDEX),
        ("_storagekit_audit_row_chrono", &["row_id", "physical_time", "logical_count", "node_id"][..], AUDIT_INDEX),
    ] {
        if !audit_chronology_index_healthy(conn, name, columns)? {
            conn.execute_batch(&format!(r#"DROP INDEX IF EXISTS "{name}"; {ddl};"#)).map_err(backend)?;
            rebuilt_indexes.push(name.to_owned());
        }
    }
    if rows_repaired != 0 {
        conn.execute_batch(&format!(r#"UPDATE "_storagekit_audit" NOT INDEXED {AUDIT_BACKFILL_FULL_HLC_SET}
WHERE {predicate}"#)).map_err(backend)?;
    }
    Ok(AuditChronologyRepairReport { rows_repaired, rebuilt_indexes })
}
