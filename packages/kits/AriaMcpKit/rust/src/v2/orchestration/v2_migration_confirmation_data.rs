//! The typed receipt of a migration confirmation.
use serde::Serialize;
use uuid::Uuid;

use super::V2DiscardOutcome;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct V2MigrationConfirmationData {
    /// `"promoted"` when a winner was named, `"discarded"` for a discard-only
    /// release. The reply carries this value in its `status` field.
    pub status: &'static str,
    /// The promoted winner. The discard-only reply omits the key entirely.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub promoted_branch_id: Option<Uuid>,
    pub discarded_branch_ids: Vec<Uuid>,
    pub discard_outcomes: Vec<V2DiscardOutcome>,
}
