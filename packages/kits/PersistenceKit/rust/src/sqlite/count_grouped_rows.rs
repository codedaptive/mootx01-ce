use super::*;
use crate::error::validate_group_column;
use crate::{GroupKey, RowGroupCount};

pub(super) fn count_grouped_rows(
    store: &SqliteRowStore,
    table: &str,
    group_by: &GroupKey,
    predicate: Option<&StoragePredicate>,
) -> StorageResult<Vec<RowGroupCount>> {
    let guard = store.inner.lock().unwrap();
    let declaration = guard
        .schema
        .as_ref()
        .and_then(|schema| schema.tables.iter().find(|t| t.name == table));
    validate_group_column(table, group_by, declaration)?;
    validate_text_predicate_columns(table, predicate, |c| declaration?.declared_column_type(c))?;
    refuse_protected_group_column(table, group_by.column(), &store.encryption_config)?;
    let column = quote_identifier(group_by.column());
    let key = match group_by {
        GroupKey::Column(_) => format!("{column} COLLATE BINARY"),
        GroupKey::AsciiLowercased(_) => format!("lower({column})"),
    };
    let mut sql = format!("SELECT {key} AS \"k\", COUNT(*) FROM {}", quote_identifier(table));
    let mut binds: Vec<SqlValue> = Vec::new();
    if let Some(p) = predicate {
        sql.push_str(&format!(" WHERE {}", compile_predicate(p, &mut binds)?));
    }
    sql.push_str(" GROUP BY 1 ORDER BY 1 NULLS FIRST");
    let mut stmt = guard
        .conn
        .prepare_cached(&sql)
        .map_err(|e| map_sql_err(e, table))?;
    let groups = stmt
        .query_map(params_from_iter(binds), |r| {
            Ok(RowGroupCount {
                key: r.get::<_, Option<String>>(0)?,
                count: r.get::<_, i64>(1)? as usize,
            })
        })
        .map_err(|e| map_sql_err(e, table))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| map_sql_err(e, table));
    groups
}
