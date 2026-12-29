//! The `limit` bounds of `moot_recall_similar`. One family of constants of one
//! purpose, so they share this file.

/// Smallest and largest accepted `limit`; the default applies when the caller
/// omits it.  Mirrored in the catalog schema.
pub const SIMILAR_RECALL_MIN_LIMIT: i64 = 1;
pub const SIMILAR_RECALL_MAX_LIMIT: i64 = 50;
pub const SIMILAR_RECALL_DEFAULT_LIMIT: i64 = 10;
