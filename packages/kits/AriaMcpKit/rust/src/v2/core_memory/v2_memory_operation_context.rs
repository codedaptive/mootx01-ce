use uuid::Uuid;

use super::v2_sensitivity::V2Sensitivity;

/// Typed context carried unchanged across decode, admission, service, and
/// result projection.  `estate_id` remains optional until selected-surface
/// wiring resolves the caller's default estate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2MemoryOperationContext {
    pub estate_id: Option<Uuid>,
    pub caller_identity: String,
    pub now_millis: i64,
    pub sensitivity_ceiling: Option<V2Sensitivity>,
    /// The id of the live grant `sensitivity_ceiling` comes from, read in the
    /// same instant; `None` when no grant is live or the ceiling is fixed.
    pub grant_id: Option<Uuid>,
}
