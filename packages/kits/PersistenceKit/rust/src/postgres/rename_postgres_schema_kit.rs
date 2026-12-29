use super::*;

pub(super) fn rename_postgres_schema_kit(
    storage: &PostgresStorage,
    old_kit_id: &str,
    new_kit_id: &str,
) -> StorageResult<SchemaKitRenameOutcome> {
    validate_kit_id(old_kit_id)?;
    validate_kit_id(new_kit_id)?;
    let mut conn = storage.checkout()?;
    let client = conn.get_mut();
    if !base_table_exists(client, "_storagekit_meta")? {
        return Ok(SchemaKitRenameOutcome::NoRow);
    }
    let mut txn = client.transaction().map_err(|e| StorageError::BackendError {
        underlying: format!("rename schema kit begin: {}", pg_err_text(&e)),
    })?;
    let mut ledger_version = |kit_id: &str| -> StorageResult<Option<i32>> {
        let kit_key = format!("schema_version:{}", kit_id);
        let rows = txn
            .query(
                r#"SELECT "value" FROM "_storagekit_meta" WHERE "key" = $1"#,
                &[&kit_key],
            )
            .map_err(|e| StorageError::BackendError {
                underlying: format!("ledger version: {}", pg_err_text(&e)),
            })?;
        match rows.first() {
            None => Ok(None),
            Some(r) => {
                let s: String = read_cell(r, 0, "_storagekit_meta", "value")?;
                s.parse::<i32>()
                    .map(Some)
                    .map_err(|_| StorageError::CorruptStoredValue {
                        table: "_storagekit_meta".to_string(),
                        column: "value".to_string(),
                        stored_text: s.clone(),
                    })
            }
        }
    };
    let outcome = match ledger_version(old_kit_id)? {
        None => SchemaKitRenameOutcome::NoRow,
        Some(old_version) => match ledger_version(new_kit_id)? {
            Some(new_version) => SchemaKitRenameOutcome::Conflict {
                old_version,
                new_version,
            },
            None => {
                let old_key = format!("schema_version:{}", old_kit_id);
                let new_key = format!("schema_version:{}", new_kit_id);
                txn.execute(
                    r#"UPDATE "_storagekit_meta" SET "key" = $1 WHERE "key" = $2"#,
                    &[&new_key, &old_key],
                )
                .map_err(|e| StorageError::BackendError {
                    underlying: format!("rename schema kit: {}", pg_err_text(&e)),
                })?;
                SchemaKitRenameOutcome::Renamed {
                    version: old_version,
                }
            }
        },
    };
    txn.commit().map_err(|e| StorageError::BackendError {
        underlying: format!("rename schema kit commit: {}", pg_err_text(&e)),
    })?;
    Ok(outcome)
}
