use crate::{FactSourceChunk, FactSourceSpan};

impl crate::FactGroundingValidator {
    /// The caller supplies an exact chunk of its original-source snapshot.
    /// Bound scalar allocation/search to that chunk and restore global offsets.
    pub fn validate_chunk(
        response: &crate::FactExtractionResponse,
        request: &crate::FactExtractionRequest,
        chunk: &FactSourceChunk,
        expected_spec: &crate::FactExtractorModelSpec,
    ) -> crate::FactGroundingReport {
        let scalar_count = chunk.text.chars().count();
        if request.source_text != chunk.text
            || !request.eligible_source_spans.contains(&chunk.span)
            || chunk.span.end.checked_sub(chunk.span.start) != Some(scalar_count)
            || chunk
                .span
                .end_utf8_byte
                .checked_sub(chunk.span.start_utf8_byte)
                != Some(chunk.text.len())
        {
            return crate::FactGroundingReport {
                accepted: vec![],
                rejected: vec![crate::FactGroundingRejection::EvidenceOutsideSelectedSpans],
            };
        }
        let local = crate::FactExtractionRequest {
            source_id: request.source_id.clone(),
            source_digest: request.source_digest.clone(),
            source_text: chunk.text.clone(),
            eligible_source_spans: vec![FactSourceSpan {
                start: 0,
                end: scalar_count,
                start_utf8_byte: 0,
                end_utf8_byte: chunk.text.len(),
            }],
            maximum_facts: request.maximum_facts,
        };
        let mut result = Self::validate_scoped(response, &local, &chunk.text, expected_spec, Some(&chunk.span));
        for fact in &mut result.accepted {
            fact.evidence_span.start += chunk.span.start;
            fact.evidence_span.end += chunk.span.start;
            fact.evidence_span.start_utf8_byte += chunk.span.start_utf8_byte;
            fact.evidence_span.end_utf8_byte += chunk.span.start_utf8_byte;
        }
        result
    }
}
