//! The constructors of `MigrationError::Sqlite` and SQLite's own message for an error.

use crate::{MigrationError, escaped_for_display};

/// The constructor for `MigrationError::Sqlite` over raw text. Step and detail
/// both pass through `escaped_for_display` here, so the escape is applied once
/// and `Display` stays raw. A detail that is already display-safe goes through
/// `sqlite_error_escaped_detail` instead; this constructor would escape it again.
pub(crate) fn sqlite_error(step: impl Into<String>, detail: impl Into<String>) -> MigrationError {
    MigrationError::Sqlite {
        step: escaped_for_display(&step.into()),
        detail: escaped_for_display(&detail.into()),
    }
}

/// The constructor for `MigrationError::Sqlite` whose detail is already
/// display-safe: the integrity findings, which
/// `integrity_findings_description` has quoted and escaped entry by entry, and the
/// rewritten-rows mismatch of the ROWID PASS, which `quoted_for_display` has quoted
/// for its table name. Only the step is escaped here, so the detail is escaped
/// exactly once and stored as given. Raw SQLite text goes through `sqlite_error`,
/// never this function.
pub(crate) fn sqlite_error_escaped_detail(
    step: impl Into<String>,
    escaped_detail: impl Into<String>,
) -> MigrationError {
    MigrationError::Sqlite {
        step: escaped_for_display(&step.into()),
        detail: escaped_detail.into(),
    }
}

/// SQLite's own message for a rusqlite error, never the SQL (ER-1). A
/// `SqlInputError` (a statement that fails to prepare) keeps its message and
/// drops the statement and the offset. The message for a syntax error still
/// quotes the token SQLite stopped at; SPEC § 12 records that residual. Any
/// other variant gets a fixed text, the same fallback the Swift port uses.
pub(crate) fn sqlite_message(e: &rusqlite::Error) -> String {
    match e {
        rusqlite::Error::SqliteFailure(_, Some(msg)) => msg.clone(),
        rusqlite::Error::SqlInputError { msg, .. } => msg.clone(),
        _ => "unknown sqlite error".to_string(),
    }
}
