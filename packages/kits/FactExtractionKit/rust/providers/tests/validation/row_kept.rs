use fact_extraction_kit::{apply_confidence_floor_to_response, FactAssertionKind, FactCandidate, FactExtractionResponse};

/// Whether a row scored `score` is kept at `cut`: the kit's own floor decides,
/// on a response carrying one candidate with that confidence.
pub fn row_kept(cut: f64, score: f64) -> bool {
    let candidate = FactCandidate {
        source_attribution_proof: None, subject: "s".into(), predicate: "p".into(), object: "o".into(),
        evidence_quote: "q".into(), confidence: score, assertion_kind: FactAssertionKind::Asserted, search_aliases: vec![],
    };
    let response = FactExtractionResponse {
        source_digest: "d".into(), provider_id: "p".into(), model_id: "m".into(), model_version: "1".into(),
        schema_version: "1".into(), candidates: vec![candidate],
    };
    apply_confidence_floor_to_response(cut, &response).0.candidates.len() == 1
}
