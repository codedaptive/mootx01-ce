use uuid::Uuid;

use super::v2_answer_mode::V2AnswerMode;
use super::v2_search_door::V2SearchDoor;
use super::v2_search_filter::V2SearchFilter;
use super::v2_search_media_type::V2SearchMediaType;
use super::v2_search_ordering::V2SearchOrdering;
use super::v2_search_scoring::V2SearchScoring;
use super::v2_search_target::V2SearchTarget;

// PartialEq only: `formula_params` carries f32 values.
#[derive(Debug, Clone, PartialEq)]
pub struct V2MemorySearchRequest {
    pub estate_id: Option<Uuid>,
    pub target: V2SearchTarget,
    pub limit: usize,
    /// Validated at decode; unknown values return -32602 INVALID_PARAMS.
    pub filter: Option<V2SearchFilter>,
    /// Every string including empty is valid; no validation at decode.
    pub wing: Option<String>,
    /// Validated at decode; only "voice" and "image" are accepted.
    pub media_type: Option<V2SearchMediaType>,
    pub explain: Option<bool>,
    /// Validated at decode; "guess" resolves to provisioned config in the service.
    pub door: Option<V2SearchDoor>,
    /// Validated at decode; applied when door is absent.
    pub scoring: Option<V2SearchScoring>,
    /// Validated at decode; "byRelevanceDesc" maps to ByEventTimeDesc in the service.
    pub ordering: Option<V2SearchOrdering>,
    pub frontier_k: Option<i64>,
    /// The Ranker formula this search selects (a `RecallFormula` name: the
    /// Shape names the calculation), or None to let the estate manifest and
    /// then the scoring strategy decide. Validated at decode.
    pub formula: Option<String>,
    /// Parameter overrides for `formula` (`formula_params`, an object of
    /// numbers). Empty when absent.
    pub formula_params: std::collections::HashMap<String, f32>,
    /// Validated at decode; unknown values return -32602 INVALID_PARAMS.
    /// Default (absent) is Never — dense rows only, no synthesis block.
    pub answer: Option<V2AnswerMode>,
}
