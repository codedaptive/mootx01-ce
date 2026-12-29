use super::BELOW_FLOOR_REASON;
use crate::FactExtractionResponse;

/// `response` without its candidates whose confidence is below `floor`, with
/// one `below_floor` reason per dropped candidate.
pub fn apply_confidence_floor_to_response(floor: f64, response: &FactExtractionResponse) -> (FactExtractionResponse, Vec<String>) {
    let mut kept = response.clone();
    kept.candidates.retain(|c| c.confidence >= floor);
    let dropped = response.candidates.len() - kept.candidates.len();
    (kept, vec![BELOW_FLOOR_REASON.to_owned(); dropped])
}
