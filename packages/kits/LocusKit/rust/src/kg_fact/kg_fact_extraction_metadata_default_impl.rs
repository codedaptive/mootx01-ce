use super::*;

impl Default for KGFactExtractionMetadata {
    fn default() -> Self {
        Self {
            evidence_quote: String::new(),
            evidence_start: -1,
            evidence_end: -1,
            evidence_start_utf8_byte: -1,
            evidence_end_utf8_byte: -1,
            source_digest: String::new(),
            extractor_provider_id: String::new(),
            extractor_model_id: String::new(),
            extractor_model_version: String::new(),
            extraction_schema_version: String::new(),
            search_projection: String::new(),
            search_projection_version: String::new(),
            operational_bitmap: 0,
            template_bitmap: 0,
        }
    }
}
