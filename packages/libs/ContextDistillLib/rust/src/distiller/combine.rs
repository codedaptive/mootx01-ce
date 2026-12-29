//! `combine`: core text and trailer joined by one space.

/// Concatenates core text and trailer with a single space separator.
///
/// Mirrors Python `_combine`:
/// ```python
/// def _combine(core: str, trailer: str) -> str:
///     if core and trailer:
///         return f"{core} {trailer}"
///     return core or trailer
/// ```
///
/// Returns `""` when both are empty, the non-empty one when only one is
/// non-empty, or `"{core} {trailer}"` when both are non-empty.
pub fn combine(core: &str, trailer: &str) -> String {
    match (core.is_empty(), trailer.is_empty()) {
        (false, false) => format!("{} {}", core, trailer),
        (false, true)  => core.to_string(),
        (true, false)  => trailer.to_string(),
        (true, true)   => String::new(),
    }
}
