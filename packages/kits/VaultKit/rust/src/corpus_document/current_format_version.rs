//! `CURRENT_FORMAT_VERSION`, the corpus format version this build reads and writes.

/// The format version this build reads and writes. Bumping it is a
/// deliberate compatibility change that requires the versioned interface
/// specification, fixtures, and both language implementations to advance
/// together.
pub const CURRENT_FORMAT_VERSION: i64 = 1;
