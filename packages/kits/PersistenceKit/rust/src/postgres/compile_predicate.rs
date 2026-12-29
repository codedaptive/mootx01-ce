//! `compile_predicate`: a `StoragePredicate` to a parameterized WHERE clause.
//! Over 150 lines: one function, a match over every predicate variant, read in one pass.

use super::*;

/// Compile a `StoragePredicate` to a parameterized PostgreSQL WHERE clause.
///
/// Returns `Err(StorageError::InvalidIdentifier)` if any column name in the
/// predicate tree contains characters outside `[A-Za-z_][A-Za-z0-9_]*`.
/// Binds are safe (bound values, never interpolated); only column identifiers
/// reach the SQL string. `text_column` selects columns whose bound range
/// comparisons use byte ordering; literal predicates retain their DDL rendering.
pub(super) fn compile_predicate(
    p: &StoragePredicate,
    binds: &mut Vec<TypedValue>,
    text_column: &dyn Fn(&str) -> bool,
) -> StorageResult<String> {
    let range_column = |name: &str| {
        if text_column(name) {
            format!("\"{name}\" COLLATE \"C\"")
        } else {
            format!("\"{name}\"")
        }
    };
    // Each pushed bind takes the next positional placeholder ($len).
    match p {
        // Written into the SQL, binding nothing (`StoragePredicate::Literal`);
        // the literal rendering is the one PostgreSQL index DDL already uses.
        StoragePredicate::Literal(inner) => Ok(format!("({})", inner.literal_sql()?)),
        StoragePredicate::IsTrue => Ok("TRUE".into()),
        StoragePredicate::IsFalse => Ok("FALSE".into()),
        StoragePredicate::And(preds) => {
            if preds.is_empty() {
                return Ok("TRUE".into());
            }
            let parts = preds
                .iter()
                .map(|x| compile_predicate(x, binds, text_column))
                .collect::<StorageResult<Vec<_>>>()?;
            Ok(format!("({})", parts.join(" AND ")))
        }
        StoragePredicate::Or(preds) => {
            if preds.is_empty() {
                return Ok("FALSE".into());
            }
            let parts = preds
                .iter()
                .map(|x| compile_predicate(x, binds, text_column))
                .collect::<StorageResult<Vec<_>>>()?;
            Ok(format!("({})", parts.join(" OR ")))
        }
        StoragePredicate::Not(inner) => {
            Ok(format!("NOT ({})", compile_predicate(inner, binds, text_column)?))
        }
        StoragePredicate::Eq(c, v) => {
            validate_sql_identifier(&c.name)?;
            binds.push(v.clone());
            Ok(format!("\"{}\" = ${}", c.name, binds.len()))
        }
        StoragePredicate::Neq(c, v) => {
            validate_sql_identifier(&c.name)?;
            binds.push(v.clone());
            Ok(format!("\"{}\" != ${}", c.name, binds.len()))
        }
        StoragePredicate::Lt(c, v) => {
            validate_sql_identifier(&c.name)?;
            binds.push(v.clone());
            Ok(format!("{} < ${}", range_column(&c.name), binds.len()))
        }
        StoragePredicate::Lte(c, v) => {
            validate_sql_identifier(&c.name)?;
            binds.push(v.clone());
            Ok(format!("{} <= ${}", range_column(&c.name), binds.len()))
        }
        StoragePredicate::Gt(c, v) => {
            validate_sql_identifier(&c.name)?;
            binds.push(v.clone());
            Ok(format!("{} > ${}", range_column(&c.name), binds.len()))
        }
        StoragePredicate::Gte(c, v) => {
            validate_sql_identifier(&c.name)?;
            binds.push(v.clone());
            Ok(format!("{} >= ${}", range_column(&c.name), binds.len()))
        }
        StoragePredicate::IsNull(c) => {
            validate_sql_identifier(&c.name)?;
            Ok(format!("\"{}\" IS NULL", c.name))
        }
        StoragePredicate::IsNotNull(c) | StoragePredicate::IsText(c) => {
            validate_sql_identifier(&c.name)?;
            Ok(format!("\"{}\" IS NOT NULL", c.name))
        }
        StoragePredicate::In(c, values) => {
            validate_sql_identifier(&c.name)?;
            if values.is_empty() {
                return Ok("FALSE".into());
            }
            let ph = values
                .iter()
                .map(|v| {
                    binds.push(v.clone());
                    format!("${}", binds.len())
                })
                .collect::<Vec<_>>()
                .join(", ");
            Ok(format!("\"{}\" IN ({ph})", c.name))
        }
        // PostgreSQL's LIKE compares case-sensitively and takes backslash as
        // its default escape, where the `StoragePredicate::LikePattern` rule is
        // SQLite's (ASCII case-insensitive, no default escape). So the column
        // is ASCII-folded with translate() and the pattern is rewritten here
        // under the rule into a folded pattern escaped with backslash: the
        // same rows SQLite and InMemory return. translate() keeps a btree
        // index on the column from serving the LIKE.
        StoragePredicate::LikePattern(c, pattern, escape) => {
            validate_sql_identifier(&c.name)?;
            let Some(folded) = postgres_like_pattern(pattern, *escape) else {
                // A pattern ending in a lone escape matches no row.
                return Ok("FALSE".into());
            };
            binds.push(TypedValue::Text(folded));
            Ok(format!(
                "translate(\"{}\", '{POSTGRES_LIKE_UPPER}', '{POSTGRES_LIKE_LOWER}') LIKE ${} ESCAPE '\\'",
                c.name,
                binds.len()
            ))
        }
        StoragePredicate::BitmaskAll { column, mask } => {
            validate_sql_identifier(&column.name)?;
            binds.push(TypedValue::Int(*mask));
            let a = binds.len();
            binds.push(TypedValue::Int(*mask));
            Ok(format!("(\"{}\" & ${a}) = ${}", column.name, binds.len()))
        }
        StoragePredicate::BitmaskAny { column, mask } => {
            validate_sql_identifier(&column.name)?;
            binds.push(TypedValue::Int(*mask));
            Ok(format!("(\"{}\" & ${}) != 0", column.name, binds.len()))
        }
        StoragePredicate::BitmaskNone { column, mask } => {
            validate_sql_identifier(&column.name)?;
            binds.push(TypedValue::Int(*mask));
            Ok(format!("(\"{}\" & ${}) = 0", column.name, binds.len()))
        }
        StoragePredicate::BitwiseEq {
            column,
            expected,
            mask,
        } => {
            validate_sql_identifier(&column.name)?;
            binds.push(TypedValue::Int(*mask));
            let a = binds.len();
            binds.push(TypedValue::Int(*expected));
            Ok(format!("(\"{}\" & ${a}) = ${}", column.name, binds.len()))
        }
    }
}
