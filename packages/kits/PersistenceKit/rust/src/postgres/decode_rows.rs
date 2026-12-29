use super::*;
use crate::skip_log::SkipLog;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum RowReadMode {
    Strict,
    SkipCorrupt,
}

pub(super) fn decode_rows(
    rows: &[postgres::Row],
    schema: Option<&SchemaDeclaration>,
    table: &str,
    encryption_config: &EstateEncryptionConfig,
    mode: RowReadMode,
    strip_key_id: bool,
    sink: &SharedSkipSummarySink,
) -> StorageResult<(Vec<StorageRow>, usize)> {
    let mut skip_log = match sink.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone() {
        Some(sink) => SkipLog::with_sink(table, sink),
        None => SkipLog::new(table),
    };
    let result = read_rows(rows, schema, table, encryption_config, mode, strip_key_id, &mut skip_log);
    skip_log.emit();
    result
}

fn read_rows(
    rows: &[postgres::Row],
    schema: Option<&SchemaDeclaration>,
    table: &str,
    encryption_config: &EstateEncryptionConfig,
    mode: RowReadMode,
    strip_key_id: bool,
    skip_log: &mut SkipLog,
) -> StorageResult<(Vec<StorageRow>, usize)> {
    let mut out = Vec::with_capacity(rows.len());
    let mut skipped = 0usize;
    'rows: for row in rows {
        let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
        for (i, col) in row.columns().iter().enumerate() {
            let name = col.name().to_string();
            let kit = table_column_type(schema, table, &name);
            match read_value(row, i, kit, table, &name) {
                Ok(value) => {
                    values.insert(name, value);
                }
                Err(StorageError::CorruptStoredValue { column, stored_text, .. })
                    if mode == RowReadMode::SkipCorrupt =>
                {
                    let (failure, out_of_range) = skipped_cell(&stored_text);
                    skip_log.record(&column, failure, out_of_range);
                    skipped += 1;
                    continue 'rows;
                }
                Err(other) => return Err(other),
            }
        }
        let mut values = decrypted_for_read(values, table, encryption_config, &AesGcmAeadProvider)?;
        if strip_key_id {
            values.remove(KEY_ID_COL);
        }
        out.push(StorageRow::new(values));
    }
    Ok((out, skipped))
}
