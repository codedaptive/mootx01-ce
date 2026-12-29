// maintenance_decision/broken_tag.rs
//
// The `broken_tag` function.

/// The stable broken-entry tag for the audit key/target: the first-broken
/// epoch-milliseconds string, or `"unknown"`.
pub fn broken_tag(first_broken_at_millis: Option<i64>) -> String {
    match first_broken_at_millis {
        Some(ms) => ms.to_string(),
        None => "unknown".to_string(),
    }
}
