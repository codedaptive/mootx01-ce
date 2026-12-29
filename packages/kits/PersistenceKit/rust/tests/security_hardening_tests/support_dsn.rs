//! DSN helper for the sslmode tests.

// Helper: extract the sslmode= value from a connection string (URL or DSN form).
// Asserts on the rewritten string without coupling the test to its format.
pub(super) fn extract_sslmode(s: &str) -> Option<&str> {
    let pos = s.find("sslmode=")?;
    let start = pos + "sslmode=".len();
    let is_url = s.starts_with("postgres://") || s.starts_with("postgresql://");
    let sep = if is_url { '&' } else { ' ' };
    let end = s[start..].find(sep).map(|i| start + i).unwrap_or(s.len());
    Some(&s[start..end])
}
