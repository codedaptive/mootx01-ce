//! PowerShell single-quoting, shared by the Task Scheduler calls.

/// Single-quote a string for embedding in a PowerShell -Command (single
/// quotes double inside single-quoted PS strings).
#[cfg(target_os = "windows")]
pub(super) fn ps_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}
