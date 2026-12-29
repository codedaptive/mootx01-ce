//! `V2ReclassifyFdcRequest`: the `moot_reclassify_fdc` arguments.

use uuid::Uuid;

use super::{V2FdcReclassifyMode, V2FdcScorerSelection};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2ReclassifyFdcRequest {
    pub estate_id: Option<Uuid>,
    /// Apply anchor changes. Default false (dry run).
    pub apply: bool,
    /// Which anchors qualify as candidates. Default SuspectOnly.
    pub mode: V2FdcReclassifyMode,
    /// Cap the candidate set to at most this many drawers. None = no cap.
    /// Must be 1–50000 when present; out-of-range is an invalid-argument refusal.
    pub limit: Option<usize>,
    pub selections: Vec<V2FdcScorerSelection>,
}
