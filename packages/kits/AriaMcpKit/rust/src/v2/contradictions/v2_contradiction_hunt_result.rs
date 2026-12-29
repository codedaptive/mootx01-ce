use serde::{Deserialize, Serialize};

use super::v2_contradiction_candidate::V2ContradictionCandidate;

/// Successful hunt data. `expires_at_ms` is server controlled and derived
/// solely from `created_at_ms`; reads never extend it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct V2ContradictionHuntResult {
    pub analysis_ref: String,
    pub expires_at_ms: i64,
    pub candidates: Vec<V2ContradictionCandidate>,
}
