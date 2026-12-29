//! Quotes a name as an SQL identifier.

/// Quote a table or column name as an SQL identifier: wrapped in `"` with
/// every embedded `"` doubled, the only escape SQLite reads inside a quoted
/// identifier. Names read from `sqlite_master` come from the file being
/// checked, so they are data, not trusted SQL: unquoted, a name such as
/// `x" WHERE 0 --` would rewrite the statement it is spliced into.
///
/// A NUL cannot be quoted (SQLite stops reading the statement there). No name
/// from `sqlite_master` carries one: SQLite rejects such a schema as malformed
/// when the file is read.
pub fn sql_identifier_quoted(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}
