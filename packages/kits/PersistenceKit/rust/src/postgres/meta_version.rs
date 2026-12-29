//! The `_storagekit_meta` schema-version ledger: reads, the ledger probe and writes.

use super::*;

pub fn read_meta_version(client: &mut Client, key: &str) -> StorageResult<i32> {
    Ok(meta_row_version(client, key)?.unwrap_or(0))
}

const META_ROW_VERSION: &str = r#"SELECT "value" FROM "_storagekit_meta" WHERE "key" = $1"#;

const WRITE_META_VERSION: &str = r#"INSERT INTO "_storagekit_meta" ("key", "value") VALUES ($1, $2)
               ON CONFLICT ("key") DO UPDATE SET "value" = excluded.value"#;

pub fn meta_row_version(client: &mut Client, key: &str) -> StorageResult<Option<i32>> {
    note_statement(META_ROW_VERSION);
    let rows = client
        .query(META_ROW_VERSION, &[&key])
        .map_err(|e| StorageError::BackendError {
            underlying: format!("schema version {key}: {}", pg_err_text(&e)),
        })?;
    match rows.first() {
        None => Ok(None),
        Some(r) => {
            let s: String = read_cell(r, 0, "_storagekit_meta", "value")?;
            s.parse::<i32>().map(Some).map_err(|_| StorageError::CorruptStoredValue {
                table: "_storagekit_meta".to_string(),
                column: "value".to_string(),
                stored_text: s.clone(),
            })
        }
    }
}

pub fn read_meta_version_if_present(client: &mut Client, key: &str) -> StorageResult<i32> {
    if !estate_base_table_exists(client, "_storagekit_meta")? {
        return Ok(0);
    }
    read_meta_version(client, key)
}

pub(super) fn read_meta_ledger(client: &mut Client, key: &str) -> StorageResult<SchemaLedgerVersion> {
    if !base_table_exists(client, "_storagekit_meta")? {
        return Ok(SchemaLedgerVersion::Absent);
    }
    read_meta_version(client, key).map(SchemaLedgerVersion::Version)
}

pub(super) fn write_meta_version(client: &mut Client, key: &str, version: i32) -> StorageResult<()> {
    note_statement(WRITE_META_VERSION);
    client
        .execute(WRITE_META_VERSION, &[&key, &version.to_string()])
        .map_err(|e| StorageError::BackendError {
            underlying: format!("record schema version {key}: {}", pg_err_text(&e)),
        })?;
    Ok(())
}
