//! `GeneratedExpression`: the structured integer expression a generated column computes.

use super::integer_value;
use crate::error::{validate_sql_identifier, StorageResult};
use crate::sql_quoting::quote_identifier;
use crate::types::TypedValue;
use std::collections::BTreeMap;

/// Structured integer expression over row columns. Covers the
/// bit-field algebra the GeniusLocus substrate needs: masking,
/// field extraction via shift-then-mask, and presence tests.
/// Evaluates to an i64 (booleans are 0 or 1) so a single evaluator
/// and a single SQL renderer serve every backend.
#[derive(Debug, Clone, PartialEq)]
pub enum GeneratedExpression {
    /// Reference another column in the same row. The referenced
    /// column must hold an integer-family value (Int, Bitmap, Bool,
    /// or Hlc); other variants evaluate to 0.
    Column(String),
    /// A constant.
    Literal(i64),
    BitAnd(Box<GeneratedExpression>, Box<GeneratedExpression>),
    BitOr(Box<GeneratedExpression>, Box<GeneratedExpression>),
    BitXor(Box<GeneratedExpression>, Box<GeneratedExpression>),
    ShiftRight(Box<GeneratedExpression>, u8),
    ShiftLeft(Box<GeneratedExpression>, u8),
    /// Equality test. Evaluates to 1 when equal, 0 otherwise.
    Equal(Box<GeneratedExpression>, Box<GeneratedExpression>),
    /// Inequality test. Evaluates to 1 when not equal, 0 otherwise.
    NotEqual(Box<GeneratedExpression>, Box<GeneratedExpression>),
}

impl GeneratedExpression {
    /// Refuse the expression if any column it reads is not a valid SQL
    /// identifier (SPEC I-21), left to right, naming the first offender.
    /// `SchemaDeclaration::validate_table_names` reaches this through
    /// `validate_table_identifiers` at registration, before `render_sql` embeds
    /// the names in generated-column DDL. Crate-private: the only caller is
    /// that registration walk.
    pub(crate) fn validate_column_references(&self) -> StorageResult<()> {
        match self {
            GeneratedExpression::Column(name) => validate_sql_identifier(name),
            GeneratedExpression::Literal(_) => Ok(()),
            GeneratedExpression::BitAnd(lhs, rhs)
            | GeneratedExpression::BitOr(lhs, rhs)
            | GeneratedExpression::BitXor(lhs, rhs)
            | GeneratedExpression::Equal(lhs, rhs)
            | GeneratedExpression::NotEqual(lhs, rhs) => {
                lhs.validate_column_references()?;
                rhs.validate_column_references()
            }
            GeneratedExpression::ShiftRight(inner, _) | GeneratedExpression::ShiftLeft(inner, _) => {
                inner.validate_column_references()
            }
        }
    }

    /// Render to SQL text. SQLite and PostgreSQL share identical
    /// syntax for integer bit operators and double-quoted
    /// identifiers, so one renderer serves both. Column names go through
    /// `quote_identifier`, the one quoter. Equality is
    /// rendered through CASE so the result is an integer 0/1 on both
    /// backends rather than a native boolean.
    pub fn render_sql(&self) -> String {
        match self {
            GeneratedExpression::Column(name) => quote_identifier(name),
            GeneratedExpression::Literal(value) => value.to_string(),
            GeneratedExpression::BitAnd(lhs, rhs) => {
                format!("({} & {})", lhs.render_sql(), rhs.render_sql())
            }
            GeneratedExpression::BitOr(lhs, rhs) => {
                format!("({} | {})", lhs.render_sql(), rhs.render_sql())
            }
            GeneratedExpression::BitXor(lhs, rhs) => {
                // SQLite lacks a binary XOR operator; both backends
                // can express it as (a | b) - (a & b).
                let a = lhs.render_sql();
                let b = rhs.render_sql();
                format!("(({} | {}) - ({} & {}))", a, b, a, b)
            }
            GeneratedExpression::ShiftRight(expr, bits) => {
                format!("({} >> {})", expr.render_sql(), bits)
            }
            GeneratedExpression::ShiftLeft(expr, bits) => {
                format!("({} << {})", expr.render_sql(), bits)
            }
            GeneratedExpression::Equal(lhs, rhs) => format!(
                "(CASE WHEN {} = {} THEN 1 ELSE 0 END)",
                lhs.render_sql(),
                rhs.render_sql()
            ),
            GeneratedExpression::NotEqual(lhs, rhs) => format!(
                "(CASE WHEN {} <> {} THEN 1 ELSE 0 END)",
                lhs.render_sql(),
                rhs.render_sql()
            ),
        }
    }

    /// Evaluate against a row for the InMemory backend. Returns the
    /// integer result; the caller wraps it in the GeneratedColumn's
    /// declared TypedValue variant.
    pub fn evaluate(&self, row: &BTreeMap<String, TypedValue>) -> i64 {
        match self {
            GeneratedExpression::Column(name) => integer_value(row.get(name)),
            GeneratedExpression::Literal(value) => *value,
            GeneratedExpression::BitAnd(lhs, rhs) => lhs.evaluate(row) & rhs.evaluate(row),
            GeneratedExpression::BitOr(lhs, rhs) => lhs.evaluate(row) | rhs.evaluate(row),
            GeneratedExpression::BitXor(lhs, rhs) => lhs.evaluate(row) ^ rhs.evaluate(row),
            GeneratedExpression::ShiftRight(expr, bits) => {
                // Logical shift over the bit pattern, matching SQLite
                // and PostgreSQL for non-negative operands.
                ((expr.evaluate(row) as u64) >> (*bits as u64)) as i64
            }
            GeneratedExpression::ShiftLeft(expr, bits) => {
                ((expr.evaluate(row) as u64) << (*bits as u64)) as i64
            }
            GeneratedExpression::Equal(lhs, rhs) => {
                if lhs.evaluate(row) == rhs.evaluate(row) {
                    1
                } else {
                    0
                }
            }
            GeneratedExpression::NotEqual(lhs, rhs) => {
                if lhs.evaluate(row) != rhs.evaluate(row) {
                    1
                } else {
                    0
                }
            }
        }
    }
}
