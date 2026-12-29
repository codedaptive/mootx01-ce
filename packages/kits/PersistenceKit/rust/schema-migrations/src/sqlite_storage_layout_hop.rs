use crate::audit_steps::{AUDIT_BACKFILL_FULL_HLC_SET, AUDIT_DROP_PACKED_INDEXES};
use crate::convert_long_name_audit::{audit_column_exists, convert_long_name_audit};
use crate::current_layout_report::current_layout_report;
use crate::layout_hop_target::LayoutHopTarget;
use crate::StorageLayoutUpgradeReport;
use persistence_kit::schema_migrations_seam::{
    refuse_non_persistence_kit_sqlite_store, sqlite_layout_write, sqlite_storage_layout_version,
    stamp_sqlite_storage_layout, MIGRATIONS_TABLE, SQLITE_AUDIT_CHRONO_INDEX, SQLITE_AUDIT_INDEX,
    SQLITE_AUDIT_TABLE, SQLITE_BLOB_TABLE,
};
use persistence_kit::{
    SqliteStorage, Storage, StorageError, StorageResult, STORAGE_LAYOUT_KIT_ID, STORAGE_LAYOUT_VERSION,
};
use rusqlite::Connection;

impl LayoutHopTarget for SqliteStorage {
    fn stored_layout_version(&self) -> StorageResult<i32> {
        self.current_schema_version_for(STORAGE_LAYOUT_KIT_ID)
    }

    fn run_layout_hop(&self, stored: i32) -> StorageResult<StorageLayoutUpgradeReport> {
        sqlite_layout_write(self, "upgrade_storage_layout", |conn| {
            if !refuse_non_persistence_kit_sqlite_store(conn, self.configuration())? {
                return Ok(StorageLayoutUpgradeReport {
                    from_version: stored,
                    to_version: stored,
                    archived_relations: Vec::new(),
                });
            }
            if sqlite_storage_layout_version(conn)? >= STORAGE_LAYOUT_VERSION {
                return Ok(current_layout_report());
            }
            upgrade_audit_layout(conn)?;
            stamp_sqlite_storage_layout(conn)?;
            Ok(StorageLayoutUpgradeReport {
                from_version: stored,
                to_version: STORAGE_LAYOUT_VERSION,
                archived_relations: Vec::new(),
            })
        })
    }
}

fn upgrade_audit_layout(conn: &Connection) -> StorageResult<()> {
    let exec = |sql: &str| conn.execute_batch(sql).map_err(|e| StorageError::BackendError {
        underlying: format!("ddl: {e}"),
    });
    convert_long_name_audit(conn)?;
    exec(MIGRATIONS_TABLE)?;
    exec(SQLITE_BLOB_TABLE)?;
    exec(SQLITE_AUDIT_TABLE)?;
    if !audit_column_exists(conn, "reason")? {
        exec(r#"ALTER TABLE "_storagekit_audit" ADD COLUMN "reason" TEXT"#)?;
    }
    let mut added_hlc_columns = false;
    for column in ["physical_time", "logical_count", "node_id"] {
        if !audit_column_exists(conn, column)? {
            exec(&format!(
                r#"ALTER TABLE "_storagekit_audit" ADD COLUMN "{column}" INTEGER NOT NULL DEFAULT 0"#
            ))?;
            added_hlc_columns = true;
        }
    }
    if added_hlc_columns {
        exec(r#"
            DROP INDEX IF EXISTS "_storagekit_audit_row_chrono";
            DROP INDEX IF EXISTS "_storagekit_audit_chrono";
        "#)?;
    }
    exec(&format!(
        r#"UPDATE "_storagekit_audit" {AUDIT_BACKFILL_FULL_HLC_SET}
WHERE "physical_time" = 0 AND "hlc" != 0"#
    ))?;
    exec(AUDIT_DROP_PACKED_INDEXES)?;
    exec(SQLITE_AUDIT_INDEX)?;
    exec(SQLITE_AUDIT_CHRONO_INDEX)
}
