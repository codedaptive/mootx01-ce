// MAX_NESTING: the deepest nesting a job file may have.

/// Deepest nesting of arrays and objects a job file may have, the root
/// object counting 1, wherever the nesting is.
pub(crate) const MAX_NESTING: usize = 512;
