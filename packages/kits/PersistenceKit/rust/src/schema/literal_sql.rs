//! `StoragePredicate::literal_sql`: a predicate rendered with every value as a SQL literal.

use crate::error::StorageError;
use crate::predicate::StoragePredicate;
use crate::types::{Column, TypedValue};

impl StoragePredicate {
    /// This predicate as a SQL boolean expression with every value written as
    /// a literal: integers as digits, text single-quoted with `'` doubled.
    /// The one literal rendering partial-index DDL (SQLite and PostgreSQL),
    /// the layout signature and the `Literal` case of both predicate
    /// compilers share; both dialects accept it.
    pub fn literal_sql(&self) -> Result<String, StorageError> {
        render_literal(self)
    }
}

fn render_literal(predicate: &StoragePredicate) -> Result<String, StorageError> {
    fn column(c: &Column) -> Result<String, StorageError> {
        crate::error::validate_sql_identifier(&c.name)?;
        Ok(crate::sql_quoting::quote_identifier(&c.name))
    }
    fn literal(value: &TypedValue) -> Result<String, StorageError> {
        match value {
            TypedValue::Int(i) | TypedValue::Bitmap(i) => Ok(i.to_string()),
            TypedValue::Text(t) => Ok(crate::sql_quoting::quote_string_literal(t)),
            _ => Err(StorageError::InvalidQuery { detail: "a literal predicate value must be an integer or text".into() }),
        }
    }
    use StoragePredicate as P;
    Ok(match predicate {
        P::And(parts) if parts.is_empty() => "1=1".into(),
        P::And(parts) => format!("({})", parts.iter().map(render_literal).collect::<Result<Vec<_>, _>>()?.join(" AND ")),
        P::Or(parts) if parts.is_empty() => "1=0".into(),
        P::Or(parts) => format!("({})", parts.iter().map(render_literal).collect::<Result<Vec<_>, _>>()?.join(" OR ")),
        P::IsTrue => "1=1".into(),
        P::IsFalse => "1=0".into(),
        P::Eq(c, v) => format!("{} = {}", column(c)?, literal(v)?),
        P::Neq(c, v) => format!("{} != {}", column(c)?, literal(v)?),
        P::Lt(c, v) => format!("{} < {}", column(c)?, literal(v)?),
        P::Lte(c, v) => format!("{} <= {}", column(c)?, literal(v)?),
        P::Gt(c, v) => format!("{} > {}", column(c)?, literal(v)?),
        P::Gte(c, v) => format!("{} >= {}", column(c)?, literal(v)?),
        P::IsNull(c) => format!("{} IS NULL", column(c)?),
        P::IsNotNull(c) => format!("{} IS NOT NULL", column(c)?),
        P::BitmaskAll { column: c, mask } => format!("({} & {mask}) = {mask}", column(c)?),
        P::BitmaskAny { column: c, mask } => format!("({} & {mask}) != 0", column(c)?),
        P::BitmaskNone { column: c, mask } => format!("({} & {mask}) = 0", column(c)?),
        P::BitwiseEq { column: c, expected, mask } => format!("({} & {mask}) = {expected}", column(c)?),
        P::Literal(inner) => render_literal(inner)?,
        P::Not(_) | P::In(..) | P::LikePattern(..) | P::IsText(_) => {
            return Err(StorageError::InvalidQuery { detail: "a literal predicate cannot hold not, in, like or isText".into() })
        }
    })
}
