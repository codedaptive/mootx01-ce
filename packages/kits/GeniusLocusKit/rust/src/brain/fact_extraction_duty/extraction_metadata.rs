// brain/fact_extraction_duty/extraction_metadata.rs — the extraction metadata
// of one grounded candidate.

use fact_extraction_kit::contract::{FactExtractorModelSpec, GroundedFactCandidate};
use fact_extraction_kit::grounding::FactSearchProjection;
use locus_kit::kg_fact::KGFactExtractionMetadata;

use super::fact_operational_bitmap;

/// The extraction metadata of one grounded candidate, its operational bitmap
/// recording `judge_source` (the typed candidate's; `Local` for an untyped one).
pub(in crate::brain) fn extraction_metadata(
    candidate: &GroundedFactCandidate,
    source_digest: &str,
    spec: &FactExtractorModelSpec,
    judge_source: fact_extraction_kit::FactJudgeSource,
) -> KGFactExtractionMetadata {
    KGFactExtractionMetadata {
        evidence_quote: candidate.evidence_quote.clone(),
        evidence_start: candidate.evidence_span.start as i64,
        evidence_end: candidate.evidence_span.end as i64,
        evidence_start_utf8_byte: candidate.evidence_span.start_utf8_byte as i64,
        evidence_end_utf8_byte: candidate.evidence_span.end_utf8_byte as i64,
        source_digest: source_digest.into(),
        extractor_provider_id: spec.provider_id.clone(),
        extractor_model_id: spec.model_id.clone(),
        extractor_model_version: spec.model_version.clone(),
        extraction_schema_version: spec.schema_version.clone(),
        search_projection: candidate.search_projection.clone(),
        search_projection_version: FactSearchProjection::VERSION.into(),
        operational_bitmap: fact_operational_bitmap(
            spec.extractor_kind,
            candidate.assertion_kind,
            candidate.confidence,
            judge_source,
        ),
        // A grounded candidate carries no template; the workflow sets the
        // mask from the typed candidate's template payload (ADR-037).
        template_bitmap: 0,
    }
}
