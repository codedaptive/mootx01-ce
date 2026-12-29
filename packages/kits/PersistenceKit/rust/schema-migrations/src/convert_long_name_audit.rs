use persistence_kit::{StorageError, StorageResult};
use rusqlite::{Connection, OptionalExtension};

const AUDIT: &str = "_storagekit_audit";

const RENAMES: [(&str, &str); 8] = [
    ("before_adjective", "before_adj"),
    ("before_operational", "before_op"),
    ("before_provenance", "before_pv"),
    ("after_adjective", "after_adj"),
    ("after_operational", "after_op"),
    ("after_provenance", "after_pv"),
    ("before_lattice_anchor", "before_udc"),
    ("after_lattice_anchor", "after_udc"),
];

const QID_COLUMNS: [(&str, &str, &str); 2] = [
    ("before_lattice_qid", "before_qid", "INTEGER"),
    ("after_lattice_qid", "after_qid", "INTEGER NOT NULL DEFAULT 0"),
];

pub(super) fn convert_long_name_audit(conn: &Connection) -> StorageResult<()> {
    if !persistence_kit::schema_migrations_seam::main_base_table_exists(conn, AUDIT)?
        || !audit_column_exists(conn, "before_adjective")?
    {
        return Ok(());
    }
    let exec = |sql: String| {
        conn.execute_batch(&sql)
            .map_err(|e| StorageError::BackendError {
                underlying: format!("ddl: {e}"),
            })
    };
    for (long, short) in RENAMES {
        exec(format!(
            r#"ALTER TABLE "{AUDIT}" RENAME COLUMN "{long}" TO "{short}""#
        ))?;
    }
    for (long, short, column_type) in QID_COLUMNS {
        if audit_column_exists(conn, long)? {
            exec(format!(
                r#"ALTER TABLE "{AUDIT}" RENAME COLUMN "{long}" TO "{short}""#
            ))?;
        } else {
            exec(format!(
                r#"ALTER TABLE "{AUDIT}" ADD COLUMN "{short}" {column_type}"#
            ))?;
        }
    }
    Ok(())
}

pub(super) fn audit_column_exists(conn: &Connection, column: &str) -> StorageResult<bool> {
    conn.query_row(
        "SELECT 1 FROM pragma_table_info(?1) WHERE name = ?2",
        [AUDIT, column],
        |_| Ok(()),
    )
    .optional()
    .map(|row| row.is_some())
    .map_err(|e| persistence_kit::schema_migrations_seam::map_sql_err(e, AUDIT))
}
