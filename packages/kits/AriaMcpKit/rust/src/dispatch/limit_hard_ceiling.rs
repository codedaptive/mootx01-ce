//! `LIMIT_HARD_CEILING`: the ceiling `clamp_limit` callers pass.

/// Hard ceiling for all caller-supplied `limit`/`count`/`k` arguments at the
/// MCP tool boundary.
pub const LIMIT_HARD_CEILING: usize = 500;
