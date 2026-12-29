//! Quotes a path as an SQL string literal.

/// Quote `path` as an SQL string literal: wrapped in single quotes, with every
/// embedded single quote doubled. Takes `&str`, because a path that is not
/// valid UTF-8 cannot be spelled in SQL without changing it. The caller
/// refuses such a path first (`export_encrypted_copy` does).
pub fn sql_quoted(path: &str) -> String {
    format!("'{}'", path.replace('\'', "''"))
}
