use fact_extraction_kit::ShapedFactRequest;

use super::bind_speaker_evidence::bind_speaker_evidence;

/// Keep one exact short excerpt while carrying separately verifiable speaker
/// provenance. A missing copied value may extend the excerpt backwards only
/// within the same proven turn, never past the 600-character evidence bound.
pub(crate) fn bind_native_evidence(request:&ShapedFactRequest,quote:&str,subject:&str,value:&str,attribution:&str)
    ->Result<(String,Option<fact_extraction_kit::SourceAttributionProof>),String> {
    let source=&request.request.source_text;
    if attribution.is_empty() {
        return bind_speaker_evidence(source,quote,subject,attribution).map(|evidence|(evidence,None));
    }
    let [chunk_span]=request.request.eligible_source_spans.as_slice() else {
        return Err("ambiguous_attribution_chunk".into());
    };
    let proof=fact_extraction_kit::SourceAttributionProof::create_in_chunk(source,quote,attribution,
        &request.request.source_digest,chunk_span).ok_or_else(||"unresolved_literal_speaker_proof".to_owned())?;
    let quote_start=proof.evidence_span.start_utf8_byte.checked_sub(chunk_span.start_utf8_byte)
        .ok_or_else(||"invalid_attribution_offsets".to_owned())?;
    let quote_end=proof.evidence_span.end_utf8_byte.checked_sub(chunk_span.start_utf8_byte)
        .ok_or_else(||"invalid_attribution_offsets".to_owned())?;
    let header_start=proof.header_span.start_utf8_byte.checked_sub(chunk_span.start_utf8_byte)
        .ok_or_else(||"invalid_attribution_offsets".to_owned())?;
    let mut start=quote_start;
    for field in [value,subject] {
        if field==subject&&subject==attribution {continue;}
        if source[start..quote_end].contains(field) {continue;}
        let eligible=source[header_start..start].match_indices(field)
            .map(|(offset,_)|header_start+offset)
            .filter(|offset|source[*offset..quote_end].chars().count()<=fact_extraction_kit::FactGroundingValidator::MAXIMUM_EVIDENCE_CHARACTERS)
            .collect::<Vec<_>>();
        // Choosing among repeated field mentions would invent a binding.
        let [only]=eligible.as_slice() else {return Err("typed_field_not_in_bounded_evidence".into());};
        start=*only;
    }
    let evidence=source[start..quote_end].to_owned();
    if evidence.chars().count()>fact_extraction_kit::FactGroundingValidator::MAXIMUM_EVIDENCE_CHARACTERS {
        return Err("evidence_bound_exceeded".into());
    }
    let proof=fact_extraction_kit::SourceAttributionProof::create_in_chunk(source,&evidence,attribution,
        &request.request.source_digest,chunk_span).ok_or_else(||"unresolved_literal_speaker_proof".to_owned())?;
    Ok((evidence,Some(proof)))
}
