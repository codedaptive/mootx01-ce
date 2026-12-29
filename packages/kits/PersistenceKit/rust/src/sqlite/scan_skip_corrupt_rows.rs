use super::*;
use crate::skip_log::SkipLog;

pub(super) fn scan_skip_corrupt_rows(
    store: &SqliteRowStore,
    inner: &Inner,
    rows: &mut rusqlite::Rows<'_>,
    table: &str,
    strip_key_id: bool,
) -> StorageResult<(Vec<StorageRow>, usize)> {
    let mut skip_log = match &inner.skip_summary_sink {
        Some(sink) => SkipLog::with_sink(table, Arc::clone(sink)),
        None => SkipLog::new(table),
    };
    let result = read_rows(store, inner, rows, table, strip_key_id, &mut skip_log);
    skip_log.emit();
    result
}

fn read_rows(
    store: &SqliteRowStore,
    inner: &Inner,
    rows: &mut rusqlite::Rows<'_>,
    table: &str,
    strip_key_id: bool,
    skip_log: &mut SkipLog,
) -> StorageResult<(Vec<StorageRow>, usize)> {
    let mut col_names: Option<Vec<String>> = None;
    let mut out: Vec<StorageRow> = Vec::new();
    let mut skipped: usize = 0;
    'rows: while let Some(row) = rows.next().map_err(|e| map_sql_err(e, table))? {
        let col_names = col_names.get_or_insert_with(|| {
            row.as_ref().column_names().map(|s| s.to_string()).collect()
        });
        let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
        for (i, name) in col_names.iter().enumerate() {
            let vref = row.get_ref(i).map_err(|e| map_sql_err(e, table))?;
            let kit = table_column_type(inner.schema.as_ref(), table, name);
            match read_value(vref, kit, table, name) {
                Ok(v) => { values.insert(name.clone(), v); }
                Err(StorageError::CorruptStoredValue { column, stored_text, .. }) => {
                    let (failure, out_of_range) = skipped_cell(kit, &stored_text);
                    skip_log.record(&column, failure, out_of_range);
                    skipped += 1;
                    continue 'rows;
                }
                Err(other) => return Err(other),
            }
        }
        let mut values = decrypted_for_read(values, table, &store.encryption_config, store.aead_provider.as_ref())?;
        if strip_key_id {
            values.remove(KEY_ID_COL);
        }
        out.push(StorageRow::new(values));
    }
    Ok((out, skipped))
}
