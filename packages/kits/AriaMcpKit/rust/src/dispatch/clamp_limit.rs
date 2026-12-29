//! `clamp_limit`: the one clamping funnel for `limit`/`count`/`k` arguments.

use serving_lib::{JSONRPCError, JSONRPCErrorCode};

/// Clamp a caller-supplied `limit`/`count`/`k` to the safe MCP boundary range
/// `[1, ceiling]`. This is the single clamping funnel for all such arguments
/// across the ARIA_MCP tool surface (interface tools, recipe tools, lens tools).
///
/// - `None` (absent arg)  → returns `default_value`.
/// - raw ≤ 0             → returns `Err(invalidParams)`; negative/zero values
///                         crash downstream range and iterator operations.
/// - raw > `ceiling`     → silently clamped to `ceiling`; prevents DoS via
///                         unbounded substrate scans.
/// - Otherwise           → converted to `usize` and returned.
pub fn clamp_limit(
    raw: Option<i64>,
    name: &str,
    default_value: usize,
    ceiling: usize,
) -> Result<usize, JSONRPCError> {
    match raw {
        None => Ok(default_value),
        Some(v) if v <= 0 => Err(JSONRPCError::new(
            JSONRPCErrorCode::INVALID_PARAMS,
            format!("{name} must be 1 or greater; received {v}"),
        )),
        Some(v) => Ok((v as usize).min(ceiling)),
    }
}
