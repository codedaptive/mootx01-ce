//! The integrity check of a database, and its findings as display text.

use crate::{MigrationResult, open_raw, quoted_for_display, sqlite_error, sqlite_error_escaped_detail};
use std::path::Path;

/// The findings of a failed `PRAGMA integrity_check` as display text (R-67). An
/// empty result reads `no result rows`. Otherwise each finding is quoted by
/// `quoted_for_display`, so its raw text is escaped exactly once, and the entries
/// are joined by `; `. A finding names a table or index from the file being
/// checked, so it is never written bare.
pub(crate) fn integrity_findings_description(findings: &[String]) -> String {
    if findings.is_empty() {
        return "no result rows".to_string();
    }
    findings.iter().map(|finding| quoted_for_display(finding)).collect::<Vec<_>>().join("; ")
}

/// `PRAGMA integrity_check`. Errors unless the result is exactly the single
/// row "ok". Structural soundness is a precondition the row-count gate cannot
/// see: counts read intact B-tree paths and say nothing about corruption
/// elsewhere in a page. The findings in the error are display text from
/// `integrity_findings_description` (R-67), escaped once.
pub fn assert_integrity(path: &Path, key: Option<&[u8]>) -> MigrationResult<()> {
    let conn = open_raw(path, key)?;
    let mut stmt = conn
        .prepare("PRAGMA integrity_check;")
        .map_err(|e| sqlite_error("integrity_check", e.to_string()))?;
    let findings: Vec<String> = stmt
        .query_map([], |r| r.get::<_, String>(0))
        .and_then(|rows| rows.collect())
        .map_err(|e| sqlite_error("integrity_check", e.to_string()))?;
    if findings != ["ok"] {
        return Err(sqlite_error_escaped_detail(
            "integrity_check",
            integrity_findings_description(&findings),
        ));
    }
    Ok(())
}
