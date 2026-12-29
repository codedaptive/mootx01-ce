// JSON text helpers shared by the header and row lines: six-decimal numbers and quoted strings.

/// Six decimals; a non-finite value prints `null` so every line stays JSON
/// (a formula can produce no score for a row).
pub(super) fn num(v: f32) -> String { if v.is_finite() { format!("{:.6}", v as f64) } else { "null".to_string() } }
pub(super) fn str_json(s: &str) -> String { serde_json::to_string(s).unwrap_or_else(|_| "\"\"".to_string()) }
