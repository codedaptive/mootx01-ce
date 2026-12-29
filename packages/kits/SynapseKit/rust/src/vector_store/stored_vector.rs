//! `StoredVector`: one row of the `vectors` table.

use super::*;

/// One row of the `vectors` table.
///
/// `filed_at` is Unix epoch milliseconds; `vector_index` is 0 for
/// single-vector models.
#[derive(Debug, Clone, PartialEq)]
pub struct StoredVector {
    pub id: String,
    /// Owning item id.
    pub item_id: String,
    pub vector_index: u32,
    pub model_id: String,
    pub model_version: String,
    pub engram: Engram,
    /// Epoch milliseconds, passed through unchanged to `TypedValue::Timestamp`.
    /// This field does no unit conversion; the caller's `filed_at` is stored as given.
    pub filed_at: i64,
    /// Shadow-swap generation this row belongs to. Serving rows carry the
    /// model's `serving_generation`; shadow rows carry `shadow_generation` while
    /// a build is in flight. Defaults to 0.
    /// Every StoredVector construction site sets this (SPEC B-16).
    pub generation: i64,
}
