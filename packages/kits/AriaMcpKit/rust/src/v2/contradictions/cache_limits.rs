//! The bounds on retained contradiction analyses. They are one family of
//! constants of one purpose, so they share this file.

pub const ANALYSIS_REFERENCE_TTL_MS: i64 = 10 * 60 * 1000;
pub const MAX_LIVE_ANALYSES_PER_CONTEXT: usize = 32;
pub const MAX_LIVE_ANALYSES_SERVER_WIDE: usize = 256;
pub const MAX_ANALYSIS_RETAINED_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_CANDIDATES_PER_ANALYSIS: usize = 1_000;
