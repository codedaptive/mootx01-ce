use super::*;
use crate::error::validate_group_column;
use crate::{GroupKey, RowGroupCount};

pub(super) fn pg_count_grouped(
    schema: Option<&SchemaDeclaration>,
    encryption_config: &EstateEncryptionConfig,
    table: &str,
    group_by: &GroupKey,
    predicate: Option<&StoragePredicate>,
    run: impl FnOnce(&str, &[PgParam]) -> StorageResult<Vec<postgres::Row>>,
) -> StorageResult<Vec<RowGroupCount>> {
    let declaration = schema.and_then(|s| s.tables.iter().find(|t| t.name == table));
    validate_group_column(table, group_by, declaration)?;
    refuse_protected_group_column(table, group_by.column(), encryption_config)?;
    let column = quote_identifier(group_by.column());
    let key = match group_by {
        GroupKey::Column(_) => column,
        GroupKey::AsciiLowercased(_) => {
            format!("translate({column}, '{POSTGRES_LIKE_UPPER}', '{POSTGRES_LIKE_LOWER}')")
        }
    };
    let mut sql = format!(
        "SELECT ({key}) COLLATE \"C\" AS \"k\", COUNT(*) AS \"c\" FROM {}",
        quote_identifier(table)
    );
    let mut binds: Vec<TypedValue> = Vec::new();
    if let Some(p) = predicate {
        sql.push_str(&format!(" WHERE {}", row_where_sql(schema, table, p, &mut binds)?));
    }
    sql.push_str(" GROUP BY 1 ORDER BY 1 NULLS FIRST");
    let params: Vec<PgParam> = binds.iter().map(to_param).collect();
    run(&sql, &params)?
        .iter()
        .map(|row| {
            let count: i64 = read_cell(row, 1, table, "c")?;
            Ok(RowGroupCount {
                key: read_cell(row, 0, table, "k")?,
                count: usize::try_from(count).map_err(|_| StorageError::CorruptStoredValue {
                    table: table.to_owned(),
                    column: "c".to_owned(),
                    stored_text: "postgres read failed: count is negative".to_owned(),
                })?,
            })
        })
        .collect()
}
