use super::grounding_text::grounding_tokens;
use super::FactGroundingReport;
use crate::contract::{FactExtractionRequest, FactExtractionResponse, FactExtractorModelSpec};

pub struct FactGroundingValidator;

impl FactGroundingValidator {
    pub const MAXIMUM_FIELD_CHARACTERS: usize = 240;
    pub const MAXIMUM_EVIDENCE_CHARACTERS: usize = 600;
    pub const MAXIMUM_ALIAS_COUNT: usize = 12;

    pub fn object_is_grounded(object:&str,evidence:&str)->bool {
        !object.trim().is_empty() && grounding_tokens(object).is_subset(&grounding_tokens(evidence))
    }

    pub fn validate(
        response: &FactExtractionResponse,
        request: &FactExtractionRequest,
        original_source: &str,
        expected_spec: &FactExtractorModelSpec,
    ) -> FactGroundingReport {
        Self::validate_scoped(response, request, original_source, expected_spec, None)
    }
}
