/// Escape a CSV field value for RFC-4180 output.
///
/// Wraps the field in double-quotes if it contains commas, double-quotes, or
/// line terminators. Embedded double-quotes are doubled.
pub(super) fn escape_vault_csv_field(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') || s.contains('\r') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}
