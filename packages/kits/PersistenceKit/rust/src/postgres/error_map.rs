//! Server errors to `StorageError`: `pg_err_text`, `map_pg_err`, `typed_pg_error`.

use super::*;

pub fn pg_err_text(e: &postgres::Error) -> String {
    match e.as_db_error() {
        Some(db) => server_error_text(db.code().code(), db.message()),
        None => e.to_string(),
    }
}

pub(super) fn map_pg_err(e: postgres::Error, table: &str) -> StorageError {
    let msg = pg_err_text(&e);
    typed_pg_error(e.code(), &msg, table).unwrap_or(StorageError::BackendError { underlying: msg })
}

/// The typed `StorageError` the error table names for a server error, keyed on
/// SQLSTATE (not message text, so a server with localised messages maps the
/// same way), or `None` for an error with no typed variant. The rule:
///   23505 (unique_violation)                         → DuplicateKey
///   P0001 (raise_exception) naming "append-only"     → AppendOnlyViolation
/// The append-only message is our own trigger's text (`REJECT_MUTATION_FN`:
/// "table <name> is append-only"), never localised; the test is its exact
/// shape, and the table is the name in it. The key string is
/// "(unique constraint)", as SQLite writes it; the server's DETAIL is not
/// copied because it can carry the key value. `table` is the caller's label,
/// used for a unique violation.
pub(super) fn typed_pg_error(code: Option<&SqlState>, msg: &str, table: &str) -> Option<StorageError> {
    match code {
        Some(c) if *c == SqlState::UNIQUE_VIOLATION => Some(StorageError::DuplicateKey {
            table: table.to_string(),
            key: "(unique constraint)".into(),
        }),
        Some(c) if *c == SqlState::RAISE_EXCEPTION => {
            let name = msg.strip_suffix(" is append-only")?;
            Some(StorageError::AppendOnlyViolation {
                table: name.strip_prefix("table ").unwrap_or("").to_string(),
            })
        }
        _ => None,
    }
}
