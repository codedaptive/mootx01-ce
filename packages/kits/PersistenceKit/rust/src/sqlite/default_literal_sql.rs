//! A column default as a SQL literal.

use super::*;

/// Render a TypedValue as a SQLite literal for DEFAULT clauses. Only trivial cases
/// render; complex defaults render NULL. Declared defaults must be emitted: bitmap
/// columns carry `DEFAULT 0`, and dropping it changes the estate layout.
pub(super) fn default_literal_sql(v: &TypedValue) -> String {
    match v {
        TypedValue::Null => "NULL".to_string(),
        TypedValue::Bool(b) => {
            if *b {
                "1".to_string()
            } else {
                "0".to_string()
            }
        }
        TypedValue::Int(i) => i.to_string(),
        TypedValue::Bitmap(i) => i.to_string(),
        TypedValue::Float(d) => d.to_string(),
        TypedValue::Text(s) => crate::sql_quoting::quote_string_literal(s),
        TypedValue::Uuid(u) => format!("'{}'", u.to_string().to_uppercase()),
        TypedValue::Hlc(h) => (h.packed() as i64).to_string(),
        _ => "NULL".to_string(),
    }
}
