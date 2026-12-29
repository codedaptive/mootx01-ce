use std::collections::BTreeSet;

use serving_lib::JsonValue;
use crate::v2::codec::{optional_uuid, required_string, strict_object, V2DecodeResult, V2InvalidArgument};

use super::cache_limits::MAX_CANDIDATES_PER_ANALYSIS;
use super::v2_contradiction_proposal_request::V2ContradictionProposalRequest;

impl V2ContradictionProposalRequest {
    /// Decode order, message and correction at every check: the reference, the
    /// estate, then the candidate array (missing or not an array, count,
    /// entries, uniqueness).
    pub fn decode(value: &JsonValue) -> V2DecodeResult<Self> {
        let object = strict_object(value, ["analysis_ref", "candidate_ids", "estate_id"])?;
        let analysis_ref = required_string(object, "analysis_ref")?;
        if analysis_ref.is_empty() {
            return Err(V2InvalidArgument::new("$.analysis_ref", "analysis_ref must be a non-empty opaque reference.")
                .correction("Use the analysis_ref returned by moot_hunt_contradictions."));
        }
        let estate_id = optional_uuid(object, "estate_id")?;
        let array = object.get("candidate_ids").and_then(JsonValue::as_array).ok_or_else(|| {
            V2InvalidArgument::new("$.candidate_ids", "Argument 'candidate_ids' must be a non-empty array of opaque candidate IDs.")
                .correction("Provide the candidate_ids returned by moot_hunt_contradictions.")
        })?;
        if array.is_empty() || array.len() > MAX_CANDIDATES_PER_ANALYSIS {
            return Err(V2InvalidArgument::new(
                "$.candidate_ids",
                format!("candidate_ids must contain 1...{MAX_CANDIDATES_PER_ANALYSIS} entries."),
            )
            .correction("Select at least one and at most 1000 candidate IDs."));
        }
        let mut candidate_ids = Vec::with_capacity(array.len());
        for (index, value) in array.iter().enumerate() {
            let candidate_id = value.as_str().filter(|id| !id.is_empty()).ok_or_else(|| {
                V2InvalidArgument::new(format!("$.candidate_ids[{index}]"), "candidate_ids entries must be non-empty strings.")
                    .correction("Use opaque candidate IDs returned by the hunt result.")
            })?;
            candidate_ids.push(candidate_id.to_owned());
        }
        if candidate_ids.iter().collect::<BTreeSet<_>>().len() != candidate_ids.len() {
            return Err(V2InvalidArgument::new("$.candidate_ids", "candidate_ids must be unique.")
                .correction("Remove duplicate candidate IDs."));
        }
        Ok(Self {
            analysis_ref: analysis_ref.to_owned(),
            candidate_ids,
            estate_id,
        })
    }
}
