//! `pg_upsert_sql` and `extract_row_key`: the upsert statement and its candidate key.

use super::*;

/// Derive the outbound `RowKey` from the written values: use the first
/// declared PK column, or `row_id` when the table declares no key.
///
/// UUID values and exactly 36-byte hyphenated UUID text identify the row
/// directly, in either letter case. A single-column TEXT primary key
/// content-derives other text via `deterministic_row_key`, an integer in a
/// single-column key declared `ColumnType::Int` derives `integer_row_key`, and
/// a primary key of two or more columns derives `composite_row_key` from all
/// its columns, keeping one identity across spokes. Any other single-column
/// value, and an absent or undecodable `row_id`, mints a fresh insert key
/// rather than content-deriving one. Upsert can replace that candidate with a
/// decoded RETURNING identity, or the CTE's pre-write identity when row_id is
/// written. An undecodable snapshot-visible hit suppresses the change and
/// leaves a freshly minted handle key (SPEC B-11).
pub(super) fn extract_row_key(
    schema: Option<&SchemaDeclaration>,
    table: &str,
    values: &BTreeMap<String, TypedValue>,
) -> RowKey {
    let declaration = schema.and_then(|s| s.tables.iter().find(|t| t.name == table));
    let pk_columns: &[String] = declaration.map(|t| t.primary_key.as_slice()).unwrap_or(&[]);
    let pk_col = pk_columns.first().map(String::as_str).unwrap_or("row_id");
    match values.get(pk_col) {
        Some(TypedValue::Uuid(key)) => return *key,
        Some(TypedValue::Text(text)) => {
            if let Some(key) = crate::row_key_derivation::parse_uuid_text(text) {
                return key;
            }
            if pk_columns.len() == 1 {
                return crate::row_key_derivation::deterministic_row_key(text);
            }
        }
        Some(TypedValue::Int(value)) if declaration.is_some_and(crate::row_key_derivation::keys_by_integer) => {
            return crate::row_key_derivation::integer_row_key(*value);
        }
        _ => {}
    }
    if pk_columns.len() >= 2 {
        return crate::row_key_derivation::composite_row_key(pk_columns, values);
    }
    Uuid::new_v4()
}

/// Build one upsert statement for both connection paths (SPEC B-11). An omitted
/// row_id comes from RETURNING; writing an undecodable row_id uses the CTE's
/// snapshot-visible pre-write identity, subject to the snapshot limits below.
pub(super) fn pg_upsert_sql(
    table: &str,
    keys: &[&String],
    conflict_columns: &[String],
    needs_stored_key: bool,
    key_column: Option<&str>,
) -> String {
    let cols = keys.iter().map(|key| quote_identifier(key)).collect::<Vec<_>>().join(", ");
    let placeholders = (1..=keys.len()).map(|i| format!("${i}")).collect::<Vec<_>>().join(", ");
    let insert = format!("INSERT INTO {} ({cols})", quote_identifier(table));
    let mut on_conflict = String::new();
    if !conflict_columns.is_empty() {
        let conflict = conflict_columns.iter().map(|column| quote_identifier(column)).collect::<Vec<_>>().join(", ");
        let updates = keys.iter()
            .filter(|key| !conflict_columns.contains(key))
            .map(|key| format!("{} = EXCLUDED.{}", quote_identifier(key), quote_identifier(key)))
            .collect::<Vec<_>>();
        on_conflict = format!("ON CONFLICT ({conflict})");
        if updates.is_empty() {
            on_conflict.push_str(" DO NOTHING");
        } else {
            on_conflict.push_str(&format!(" DO UPDATE SET {}", updates.join(", ")));
        }
    }
    if !needs_stored_key {
        return format!("{insert} VALUES ({placeholders}) {on_conflict} RETURNING 1");
    }
    let stored_key = key_column.map(quote_identifier).unwrap_or_else(|| "NULL::text".to_string());
    let predicate = conflict_columns.iter().map(|column| {
        keys.iter().position(|key| *key == column)
            .map(|index| format!("{} = ${}", quote_identifier(column), index + 1))
            .unwrap_or_else(|| "FALSE".to_string())
    }).collect::<Vec<_>>().join(" AND ");
    let returned_key = if keys.iter().any(|key| key.as_str() == "row_id") {
        "(SELECT \"_pk_row_id\" FROM \"_pk_existing\")"
    } else {
        "\"_pk_written\".\"_pk_row_id\""
    };
    // The CTE locks snapshot-visible pre-write identity for A2 and distinguishes
    // an R1 hit from an insert. COUNT supplies one input row even without a match
    // and orders the read before ON CONFLICT. An omitted row_id is not in SET, so
    // RETURNING gives its stored value even for a conflict committed after the
    // snapshot or via a default; its decodable key does not depend on the CTE.
    // Residual: under READ COMMITTED, a hit committed after the snapshot whose
    // post-write row_id does not decode (R1 or A2) is read as an insert.
    // PostgreSQL 18 RETURNING old.* would close it; ruling open (BUG K-638).
    format!(
        r#"WITH "_pk_existing" AS MATERIALIZED (
    SELECT {stored_key} AS "_pk_row_id" FROM {table}
    WHERE {predicate} FOR UPDATE
), "_pk_written" AS (
    {insert} SELECT {placeholders}
    FROM (SELECT COUNT(*) AS "_pk_count" FROM "_pk_existing") AS "_pk_locked"
    WHERE "_pk_locked"."_pk_count" >= 0
    {on_conflict} RETURNING {stored_key} AS "_pk_row_id"
)
SELECT {returned_key} AS "_pk_row_id",
       EXISTS (SELECT 1 FROM "_pk_existing") AS "_pk_exists"
FROM "_pk_written""#,
        table = quote_identifier(table),
    )
}
