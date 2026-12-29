//! A `StoragePredicate` compiled to a SQL `WHERE` clause and its binds.

use super::*;

/// Compile a `StoragePredicate` to a parameterized SQLite WHERE clause.
///
/// Returns `Err(StorageError::InvalidIdentifier)` if any column name in the
/// predicate tree contains characters outside `[A-Za-z_][A-Za-z0-9_]*`.
/// Binds are safe (bound values, never interpolated); only column identifiers
/// reach the SQL string.
pub(super) fn compile_predicate(p: &StoragePredicate, binds: &mut Vec<SqlValue>) -> StorageResult<String> {
    match p {
        // Written into the SQL, binding nothing, so a partial index whose
        // WHERE holds the same literals answers the query from the index
        // alone (`StoragePredicate::Literal`).
        StoragePredicate::Literal(inner) => Ok(format!("({})", inner.literal_sql()?)),
        StoragePredicate::IsTrue => Ok("1=1".into()),
        StoragePredicate::IsFalse => Ok("1=0".into()),
        StoragePredicate::And(preds) => {
            if preds.is_empty() {
                return Ok("1=1".into());
            }
            let parts: Vec<String> = preds
                .iter()
                .map(|x| compile_predicate(x, binds))
                .collect::<StorageResult<_>>()?;
            Ok(format!("({})", parts.join(" AND ")))
        }
        StoragePredicate::Or(preds) => {
            if preds.is_empty() {
                return Ok("1=0".into());
            }
            let parts: Vec<String> = preds
                .iter()
                .map(|x| compile_predicate(x, binds))
                .collect::<StorageResult<_>>()?;
            Ok(format!("({})", parts.join(" OR ")))
        }
        StoragePredicate::Not(inner) => {
            Ok(format!("NOT ({})", compile_predicate(inner, binds)?))
        }
        StoragePredicate::Eq(c, v) => {
            validate_sql_identifier(&c.name)?;
            binds.push(to_sql(v));
            Ok(format!("\"{}\" = ?", c.name))
        }
        StoragePredicate::Neq(c, v) => {
            validate_sql_identifier(&c.name)?;
            binds.push(to_sql(v));
            Ok(format!("\"{}\" != ?", c.name))
        }
        StoragePredicate::Lt(c, v) => {
            validate_sql_identifier(&c.name)?;
            binds.push(to_sql(v));
            Ok(format!("\"{}\" < ?", c.name))
        }
        StoragePredicate::Lte(c, v) => {
            validate_sql_identifier(&c.name)?;
            binds.push(to_sql(v));
            Ok(format!("\"{}\" <= ?", c.name))
        }
        StoragePredicate::Gt(c, v) => {
            validate_sql_identifier(&c.name)?;
            binds.push(to_sql(v));
            Ok(format!("\"{}\" > ?", c.name))
        }
        StoragePredicate::Gte(c, v) => {
            validate_sql_identifier(&c.name)?;
            binds.push(to_sql(v));
            Ok(format!("\"{}\" >= ?", c.name))
        }
        StoragePredicate::IsNull(c) => {
            validate_sql_identifier(&c.name)?;
            Ok(format!("\"{}\" IS NULL", c.name))
        }
        StoragePredicate::IsNotNull(c) => {
            validate_sql_identifier(&c.name)?;
            Ok(format!("\"{}\" IS NOT NULL", c.name))
        }
        StoragePredicate::IsText(c) => {
            validate_sql_identifier(&c.name)?;
            Ok(format!("typeof(\"{}\") = 'text'", c.name))
        }
        StoragePredicate::In(c, values) => {
            validate_sql_identifier(&c.name)?;
            if values.is_empty() {
                return Ok("1=0".into());
            }
            let ph = vec!["?"; values.len()].join(", ");
            for v in values {
                binds.push(to_sql(v));
            }
            Ok(format!("\"{}\" IN ({ph})", c.name))
        }
        // SQLite's built-in LIKE is the rule `StoragePredicate::LikePattern` names
        // (ASCII case-insensitive, `_` one character, escape before the
        // wildcards, a lone trailing escape matching nothing), so the pattern
        // and the escape bind as given.
        StoragePredicate::LikePattern(c, pattern, escape) => {
            validate_sql_identifier(&c.name)?;
            binds.push(SqlValue::Text(pattern.clone()));
            match escape {
                Some(e) => {
                    binds.push(SqlValue::Text(e.to_string()));
                    Ok(format!("\"{}\" LIKE ? ESCAPE ?", c.name))
                }
                None => Ok(format!("\"{}\" LIKE ?", c.name)),
            }
        }
        StoragePredicate::BitmaskAll { column, mask } => {
            validate_sql_identifier(&column.name)?;
            binds.push(SqlValue::Integer(*mask));
            binds.push(SqlValue::Integer(*mask));
            Ok(format!("(\"{}\" & ?) = ?", column.name))
        }
        StoragePredicate::BitmaskAny { column, mask } => {
            validate_sql_identifier(&column.name)?;
            binds.push(SqlValue::Integer(*mask));
            Ok(format!("(\"{}\" & ?) != 0", column.name))
        }
        StoragePredicate::BitmaskNone { column, mask } => {
            validate_sql_identifier(&column.name)?;
            binds.push(SqlValue::Integer(*mask));
            Ok(format!("(\"{}\" & ?) = 0", column.name))
        }
        StoragePredicate::BitwiseEq {
            column,
            expected,
            mask,
        } => {
            validate_sql_identifier(&column.name)?;
            binds.push(SqlValue::Integer(*mask));
            binds.push(SqlValue::Integer(*expected));
            Ok(format!("(\"{}\" & ?) = ?", column.name))
        }
    }
}
