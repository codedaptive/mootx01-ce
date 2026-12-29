//! One branch id and its discard outcome.
use serde::Serialize;
use uuid::Uuid;

use super::V2DiscardOutcomeStatus;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct V2DiscardOutcome { pub branch_id: Uuid, pub status: V2DiscardOutcomeStatus }
