//! `key_pragma_failure`: the text of a failed `PRAGMA key`, without the key.

/// Format a key failure without the SQL, which contains the raw key.
/// The primary result is the low byte of SQLite's extended result code.
pub(crate) fn key_pragma_failure(context: &str, error: &rusqlite::Error) -> String {
    let (code, message) = match error {
        rusqlite::Error::SqliteFailure(code, message) => (code, message.as_deref().unwrap_or("key pragma failed")),
        rusqlite::Error::SqlInputError { error, msg, .. } => (error, msg.as_str()),
        _ => return format!("{context}PRAGMA key failed: key pragma execution failed; rc=unavailable extended=unavailable"),
    };
    format!("{context}PRAGMA key failed: {message}; rc={} extended={}", i32::from(code.extended_code) & 0xff, i32::from(code.extended_code))
}
