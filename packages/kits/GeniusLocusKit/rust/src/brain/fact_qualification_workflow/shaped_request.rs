// brain/fact_qualification_workflow/shaped_request.rs — the shaped request
// the extractor is handed for one source.

use fact_extraction_kit::{FactExtractionError,FactExtractionRequest,FactShapeCatalog,FactSourceRevision,FactWorkBudget,
    ShapedFactRequest};
use locus_kit::drawer::Drawer;

use super::{conversation_date,source_access,supported_shapes};

/// The shaped request `route` hands the extractor for `request` over
/// `source`; the fact batch's prefetch builds its requests here too, so a
/// prefetched stage answers exactly the request the loop later makes.
pub(crate) fn shaped_request(estate_id:&str,source:&Drawer,request:&FactExtractionRequest,
    extractor:&dyn fact_extraction_kit::FactExtractor,language_hint:Option<&str>)->Result<ShapedFactRequest,FactExtractionError> {
    let self_selecting=extractor.as_shaped().is_some_and(|s|s.selects_templates());
    let revision=crate::derivations::FactDerivationAdapter::source_revision(estate_id,source);
    let input_limit=extractor.as_shaped().and_then(|value| value.shape_capabilities().iter().map(|capability| capability.maximum_input_tokens).max()).unwrap_or(1024);
    let shape_ids=supported_shapes(extractor);
    if shape_ids.is_empty() {return Err(FactExtractionError::InvalidRequest("provider declares no supported catalog shapes".into()));}
    Ok(ShapedFactRequest { template_ids:None, request:request.clone(), source_revision:FactSourceRevision {
        estate_id:revision.estate_id,source_id:revision.source_id,content_digest:revision.content_digest,context_revision:revision.context_revision },
        catalog_id:FactShapeCatalog::CATALOG_ID.into(),shape_ids,
        language_hint:language_hint.map(str::to_owned),attribution:None,source_context:if self_selecting {Some(serde_json::json!({"conversation_date":conversation_date(source.event_time)}).to_string())}else{None},
        work_budget:FactWorkBudget { maximum_input_tokens:input_limit,maximum_chunks:if self_selecting {request.source_text.chars().count().max(1)}else{1},maximum_facts:request.maximum_facts,deadline_unix_milliseconds:None },
        source_access:source_access(source) })
}
