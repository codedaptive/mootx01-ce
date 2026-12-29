use crate::fact_source_regrade::undeclared_access;

/// The reason of one repair event, naming the table and the cause, never the
/// values: an undeclared value mapped up (with I-22 applied when that made the
/// row secret and public), or a declared row that was secret and public written
/// private.
pub fn reason(prior: i64, table: &str) -> String {
    if undeclared_access(prior).is_some() {
        format!("undeclared access value mapped to the next declared value ({table})")
    } else {
        format!("secret with public exportability written private, I-22 ({table})")
    }
}
