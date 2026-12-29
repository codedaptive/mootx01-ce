// maintenance_decision/decision.rs
//
// The `Decision` struct.

use super::Category;

/// One emit decision: idempotency `key`, proposal `target`, `category`, and
/// an optional raw `detail_value` (the drift fraction for the
/// byReference-drift category, `None` otherwise) — a raw number, not formatted text, so it
/// carries identically across the language boundary.
#[derive(Clone, Debug, PartialEq)]
pub struct Decision {
    pub key: String,
    pub target: String,
    pub category: Category,
    pub detail_value: Option<f32>,
}
