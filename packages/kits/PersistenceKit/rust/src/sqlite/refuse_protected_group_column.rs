use super::*;

pub(crate) fn refuse_protected_group_column(
    table: &str,
    column: &str,
    config: &EstateEncryptionConfig,
) -> StorageResult<()> {
    if config.uses_row_crypto() && protected_cols_for_table(table).contains(&column) {
        return Err(StorageError::InvalidQuery {
            detail: format!("count_grouped: {table}.{column} is encrypted at rest and cannot be grouped"),
        });
    }
    Ok(())
}
