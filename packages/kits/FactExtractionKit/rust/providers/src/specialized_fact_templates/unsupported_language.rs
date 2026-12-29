use fact_extraction_kit::ShapedFactRequest;

/// Explicit language admission, not language detection. Unknown metadata retains
/// existing behavior; a declared unsupported language never invokes generation.
pub(crate) fn unsupported_language(request:&ShapedFactRequest,spec:&fact_extraction_kit::FactExtractorModelSpec,
    supported:&[&str],shapes:&[String])->Option<fact_extraction_kit::ShapedFactResult> {
    use fact_extraction_kit::{FactExtractionResponse,FactShapeCoverage,ShapedFactResult,ShapedFactOutcome};
    let hint=request.language_hint.as_deref()?.trim().to_lowercase();
    let language=hint.split(['-','_']).next().unwrap_or("");
    if ["","und","unknown","zxx"].contains(&language)||supported.contains(&language){return None;}
    Some(ShapedFactResult {
        response:FactExtractionResponse {source_digest:request.request.source_digest.clone(),provider_id:spec.provider_id.clone(),
            model_id:spec.model_id.clone(),model_version:spec.model_version.clone(),schema_version:spec.schema_version.clone(),candidates:Vec::new()},
        canonical_candidates:Vec::new(),coverage:FactShapeCoverage {requested_shape_ids:shapes.to_vec(),
            covered_spans_by_shape:Default::default(),unsupported_shape_ids:shapes.to_vec(),unattempted_shape_ids:Vec::new(),complete:false},
        rejected_reasons:Vec::new(),outcome:ShapedFactOutcome::Unsupported,stop_reason:Some(format!("unsupported explicit language: {hint}")),
    })
}
