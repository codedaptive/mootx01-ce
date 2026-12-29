// brain/fact_qualification_workflow/route.rs — routes one chunk through
// optional qualification to the shaped extractor.
use std::sync::Arc;
use fact_extraction_kit::{FactExtractionError,FactExtractionRequest,FactQualificationPolicy,FactQualificationRequest,
    FactQualificationRouter,FactQualifier,FactShapeCatalog,FactSourceChunk,
    ShapedFactResult,FactQualificationDisposition};
use locus_kit::drawer::Drawer;
use persistence_kit::Storage;
use super::super::fact_qualification_derivation::FactQualificationDerivation;
use super::{shaped_request,QualificationRoute};

pub(crate) fn route(estate_id:&str,source:&Drawer,chunk:&FactSourceChunk,request:&FactExtractionRequest,
    extractor:&dyn fact_extraction_kit::FactExtractor,qualifier:Option<&dyn FactQualifier>,policy:Option<&FactQualificationPolicy>,
    language_hint:Option<&str>,storage:Arc<dyn Storage>,now:i64)->Result<QualificationRoute,FactExtractionError> {
    let self_selecting=extractor.as_shaped().is_some_and(|s|s.selects_templates());
    let shaped=shaped_request(estate_id,source,request,extractor,language_hint)?;
    let mut routed=shaped.clone(); let mut excluded=vec![]; let mut proof=None; let mut template_selection=None;
    if let (false,Some(qualifier),Some(policy))=(self_selecting,qualifier,policy) {
        let mut qualifying = shaped.clone();
        qualifying.work_budget.maximum_chunks = 32;
        let qualification=FactQualificationRequest::new(qualifying,qualifier.package_id(),qualifier.provider_recipe_id(),qualifier.task_recipe_id());
        let (qualified,templates)=match qualifier.qualify_templates(&qualification) {
            Ok((result,templates))=>(Ok(result),templates),Err(error)=>(Err(error),None)};
        let plan=FactQualificationRouter::plan(&qualification,qualified,policy);
        if plan.disposition==FactQualificationDisposition::Negative
            && shaped.shape_ids.len()==FactShapeCatalog::SHAPES.len()
            && chunk.span.start==0 && chunk.span.start_utf8_byte==0
            && chunk.span.end_utf8_byte==source.content.len() {
            let disposition=FactQualificationDerivation::publish_negative(estate_id,source,qualifier,policy,language_hint,storage.clone(),now).ok();
            if disposition==Some(crate::derivations::DerivationDisposition::Accepted) {
                return Ok(QualificationRoute { shaped_result:None,excluded_shape_ids:vec![],qualification_work_key:None,template_selection:None,filtered_negative:true });
            }
        }
        if plan.disposition==FactQualificationDisposition::Negative && plan.coverage_complete {
            let saved=FactQualificationDerivation::publish_exclusions(estate_id,source,qualifier,policy,language_hint,
                storage.clone(),now,shaped.shape_ids.clone(),crate::derivations::SourceByteRange::new(
                    chunk.span.start_utf8_byte as i64,chunk.span.end_utf8_byte as i64));
            if let Ok((crate::derivations::DerivationDisposition::Accepted,key))=saved {
                let spec=extractor.spec();
                let result=ShapedFactResult {
                    response:fact_extraction_kit::FactExtractionResponse { source_digest:request.source_digest.clone(),
                        provider_id:spec.provider_id.clone(),model_id:spec.model_id.clone(),model_version:spec.model_version.clone(),
                        schema_version:spec.schema_version.clone(),candidates:vec![] },
                    canonical_candidates:vec![],rejected_reasons:vec![],outcome:fact_extraction_kit::ShapedFactOutcome::CompleteEmpty,
                    stop_reason:Some("qualified_chunk_negative".into()),
                    coverage:fact_extraction_kit::FactShapeCoverage {requested_shape_ids:vec![],covered_spans_by_shape:Default::default(),
                        unsupported_shape_ids:vec![],unattempted_shape_ids:vec![],complete:true}};
                return Ok(QualificationRoute {shaped_result:Some(result),excluded_shape_ids:shaped.shape_ids,
                    qualification_work_key:Some(key),template_selection:None,filtered_negative:false});
            }
        }
        routed=plan.extraction_request.unwrap_or_else(||shaped.clone());
        // Classification subdivisions never enlarge generation's budget.
        routed.work_budget = shaped.work_budget.clone();
        // The source's access posture is the source's, whatever the plan rebuilt.
        routed.source_access = shaped.source_access;
        if plan.disposition==FactQualificationDisposition::Positive && plan.coverage_complete {
            excluded=shaped.shape_ids.iter().filter(|id|!routed.shape_ids.contains(id)).cloned().collect();
            if !excluded.is_empty() {
                let saved=FactQualificationDerivation::publish_exclusions(estate_id,source,qualifier,policy,language_hint,
                    storage.clone(),now,excluded.clone(),crate::derivations::SourceByteRange::new(
                        chunk.span.start_utf8_byte as i64,chunk.span.end_utf8_byte as i64));
                match saved {
                    Ok((crate::derivations::DerivationDisposition::Accepted,key)) => proof=Some(key),
                    _ => {routed=shaped.clone();excluded.clear();} // No durable proof means extract all shapes.
                }
            }
            if let (Some(ids),Some(catalog))=(templates,qualifier.template_catalog_id()) {
                if !ids.is_empty() {
                    let saved=FactQualificationDerivation::publish_template_selection(estate_id,source,qualifier,policy,
                        language_hint,storage.clone(),now,catalog,ids.clone(),crate::derivations::SourceByteRange::new(
                            chunk.span.start_utf8_byte as i64,chunk.span.end_utf8_byte as i64));
                    match saved {
                        Ok((crate::derivations::DerivationDisposition::Accepted,key,coverage))=> {
                            routed.template_ids=Some(ids);template_selection=Some((key,coverage));
                        },
                        _=>{routed=shaped.clone();excluded.clear();proof=None;}
                    }
                }
            }
        }
    }
    let Some(shaped_extractor)=extractor.as_shaped() else {
        return Ok(QualificationRoute { shaped_result:None,excluded_shape_ids:vec![],qualification_work_key:None,template_selection:None,filtered_negative:false });
    };
    Ok(QualificationRoute { shaped_result:Some(shaped_extractor.extract_shaped(&routed)?),
        excluded_shape_ids:excluded,qualification_work_key:proof,template_selection,filtered_negative:false })
}
