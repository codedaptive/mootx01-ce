// brain/fact_extraction_duty/candidate_semantic_key.rs — the semantic key of
// one grounded candidate.

use fact_extraction_kit::contract::{FactExtractorModelSpec, GroundedFactCandidate};

pub(in crate::brain) fn candidate_semantic_key(
    candidate: &GroundedFactCandidate,
    digest: &str,
    spec: &FactExtractorModelSpec,
) -> String {
    let evidence_start = candidate.evidence_span.start.to_string();
    let evidence_end = candidate.evidence_span.end.to_string();
    [
        digest,
        &spec.provider_id,
        &spec.model_id,
        &spec.model_version,
        &spec.schema_version,
        &candidate.subject,
        &candidate.predicate,
        &candidate.object,
        &candidate.evidence_quote,
        &evidence_start,
        &evidence_end,
    ]
    .join("\0")
}
