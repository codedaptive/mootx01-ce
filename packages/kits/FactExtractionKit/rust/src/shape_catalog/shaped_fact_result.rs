use serde::{Deserialize, Serialize};

use super::{FactShapeCoverage, ShapedFactCandidate, ShapedFactOutcome};
use crate::FactExtractionResponse;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShapedFactResult {
    pub response: FactExtractionResponse,
    pub canonical_candidates: Vec<ShapedFactCandidate>,
    pub coverage: FactShapeCoverage,
    pub rejected_reasons: Vec<String>,
    pub outcome: ShapedFactOutcome,
    pub stop_reason: Option<String>,
}
