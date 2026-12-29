use std::fmt;

/// The first line of an error's text: one rung's reason. Swift twin:
/// `ModelComputeLadder.reason`.
pub fn rung_reason(error: &impl fmt::Display) -> String {
    error.to_string().lines().next().unwrap_or("").to_string()
}
