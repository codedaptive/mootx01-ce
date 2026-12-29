/// Optional machine-extraction fields threaded through the composed KGFact
/// capture door. Manual and imported callers use `Default::default()`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct KGFactExtractionMetadata {
    pub evidence_quote: String,
    pub evidence_start: i64,
    pub evidence_end: i64,
    pub evidence_start_utf8_byte: i64,
    pub evidence_end_utf8_byte: i64,
    pub source_digest: String,
    pub extractor_provider_id: String,
    pub extractor_model_id: String,
    pub extractor_model_version: String,
    pub extraction_schema_version: String,
    pub search_projection: String,
    pub search_projection_version: String,
    pub operational_bitmap: i64,
    /// Templates that produced the fact (ADR-037); see `KGFact::template_bitmap`.
    pub template_bitmap: i64,
}
