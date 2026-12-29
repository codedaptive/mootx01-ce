use fact_extraction_kit::{
    FactAssertionKind, FactCandidate, FactExtractionError, FactExtractionRequest, FactExtractionResponse,
    FactGroundingValidator, FactShapeCapability, FactShapeCatalog, FactShapeCoverage, ShapedFactCandidate,
    ShapedFactExtractor, ShapedFactOutcome, ShapedFactRequest, ShapedFactResult,
};
use std::collections::{BTreeMap, BTreeSet};

use super::TinyFactTemplateAdapter;

impl ShapedFactExtractor for TinyFactTemplateAdapter {
    fn shape_capabilities(&self) -> Vec<FactShapeCapability> {
        vec![FactShapeCapability { shape_ids: FactShapeCatalog::SHAPES.iter().map(|s|s.id.to_owned()).collect(),
            languages: vec!["en".into()], text_only: true, maximum_input_tokens: 6144,
            supported_assertion_kinds: vec![FactAssertionKind::Asserted],
            template_adapter_id: "tiny-fact-values-v16".into() }]
    }

    fn extract_shaped(&self, request: &ShapedFactRequest) -> Result<ShapedFactResult, FactExtractionError> {
        if request.request.source_text.chars().count() > self.spec.maximum_input_characters
            || request.work_budget.maximum_input_tokens == 0 || request.work_budget.maximum_chunks == 0
            || request.work_budget.maximum_facts == 0 || request.work_budget.maximum_facts > request.request.maximum_facts
            || request.request.maximum_facts > self.spec.maximum_facts_per_source {
            return Err(FactExtractionError::InvalidRequest("shaped request exceeds work budget".into()));
        }
        let shape_ids = if request.shape_ids.is_empty() { FactShapeCatalog::SHAPES.iter().map(|s|s.id.to_owned()).collect::<Vec<_>>() } else { request.shape_ids.clone() };
        if shape_ids.iter().collect::<BTreeSet<_>>().len()!=shape_ids.len()
            ||shape_ids.iter().any(|id|FactShapeCatalog::shape(id).is_none()){
            return Err(FactExtractionError::InvalidRequest("requested shape is absent or duplicated".into()));
        }
        crate::specialized_fact_templates::authorized_predicates(request)?;
        if let Some(result)=crate::specialized_fact_templates::unsupported_language(request,&self.spec,&["en"],&shape_ids){return Ok(result);}
        // Small shape schemas avoid asking a compact extractor to reproduce
        // dozens of empty relation keys. Every pass sees the identical source.
        let groups=FactShapeCatalog::SHAPES.iter().filter(|shape|shape_ids.iter().any(|id|id==shape.id)).collect::<Vec<_>>();
        let mut parsed=Vec::new();let mut parse_rejections=Vec::new();let mut missing=BTreeSet::new();
        let mut completed=Vec::new();let mut interruption=None;
        for shape in groups {
            let attempt:Result<_,FactExtractionError>=(|| {
                let check=||->Result<(),FactExtractionError> {
                    if request.work_budget.deadline_unix_milliseconds.is_some_and(|deadline|model_runtime_kit::now_millis()>=deadline) {
                        return Err(FactExtractionError::TimedOut("native shape-group deadline exhausted".into()));
                    } Ok(())
                };
                check()?;
                let mut accepted=Vec::new();let mut rejected=Vec::new();let mut absent=BTreeSet::new();
                for group in crate::specialized_fact_templates::for_shape(request,shape.id)? {
                    check()?;
                    let prompt=Self::render(&group)?;let raw=(self.generate)(&prompt,&request.work_budget)?;
                    crate::tiny_fact_template_adapter::native_diagnostic(&group,&raw);check()?;
                    let predicates=crate::specialized_fact_templates::authorized_predicates(&group)?;
                    let (facts,errors,missing)=Self::parse(&raw,&predicates,
                        request.work_budget.maximum_facts.saturating_sub(parsed.len()+accepted.len()),&group)?;
                    accepted.extend(facts);rejected.extend(errors);absent.extend(missing);
                }
                Ok((accepted,rejected,absent))
            })();
            match attempt {
                Ok((accepted,rejected,absent))=>{parsed.extend(accepted);parse_rejections.extend(rejected);if absent.is_empty(){completed.push(shape.id.to_owned());}missing.extend(absent);}
                Err(error)=>{
                    if completed.is_empty() {return Err(error);}
                    parse_rejections.push(format!("group_failure:{}:{}",shape.id,error.code()));
                    interruption=Some(error.to_string());break;
                }
            }
        }
        let candidates = parsed.iter().map(|(candidate,_)|candidate.clone()).collect::<Vec<_>>();
        let mut response = FactExtractionResponse { source_digest: request.request.source_digest.clone(),
            provider_id: self.spec.provider_id.clone(), model_id: self.spec.model_id.clone(),
            model_version: self.spec.model_version.clone(), schema_version: self.spec.schema_version.clone(), candidates };
        let source=&request.request.source_text;
        let local_request=FactExtractionRequest { source_id:request.request.source_id.clone(),
            source_digest:request.request.source_digest.clone(),source_text:source.clone(),
            eligible_source_spans:vec![fact_extraction_kit::FactSourceSpan {start:0,end:source.chars().count(),
                start_utf8_byte:0,end_utf8_byte:source.len()}],maximum_facts:request.request.maximum_facts };
        let grounding = FactGroundingValidator::validate(&response, &local_request, source, &self.spec);
        let key = |subject:&str,predicate:&str,object:&str,evidence:&str| [subject,predicate,object,evidence].iter()
            .map(|s|s.split_whitespace().collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("\0");
        let canonical = parsed.iter().map(|(candidate,value)|(key(&candidate.subject,&candidate.predicate,&candidate.object,&candidate.evidence_quote),value.clone())).collect::<BTreeMap<_,_>>();
        let mut shaped = Vec::new();
        for item in grounding.accepted {
            let k=key(&item.subject,&item.predicate,&item.object,&item.evidence_quote);
            let Some(value)=canonical.get(&k) else { continue; };
            shaped.push(ShapedFactCandidate { candidate: FactCandidate { subject:item.subject,predicate:item.predicate,object:item.object,
                evidence_quote:item.evidence_quote,confidence:item.confidence,assertion_kind:item.assertion_kind,search_aliases:item.search_aliases,source_attribution_proof:item.source_attribution_proof },
                canonical_value:value.clone(), judge_source: fact_extraction_kit::FactJudgeSource::Local });
        }
        // The typed response contains exactly its validated canonical survivors.
        // Rejected raw rows remain diagnostic data and must not invalidate good siblings.
        response.candidates=shaped.iter().map(|item|item.candidate.clone()).collect();
        let mut rejected_reasons=parse_rejections;
        rejected_reasons.extend(grounding.rejected.iter().map(|r|format!("{r:?}")));
        if interruption.is_none()&&!missing.is_empty(){interruption=Some(format!("model omitted required relations: {}",missing.iter().cloned().collect::<Vec<_>>().join(", ")));}
        let outcome=if interruption.is_some() {ShapedFactOutcome::Partial} else if shaped.is_empty() { if rejected_reasons.is_empty() {ShapedFactOutcome::CompleteEmpty} else {ShapedFactOutcome::Rejected} }
            else {ShapedFactOutcome::CompleteWithResults};
        let coverage=completed.iter().map(|id|(id.clone(),request.request.eligible_source_spans.clone())).collect::<BTreeMap<_,_>>();
        let unattempted=shape_ids.iter().filter(|id|!completed.contains(id)).cloned().collect();
        Ok(ShapedFactResult { response, canonical_candidates:shaped,
            coverage:FactShapeCoverage { requested_shape_ids:shape_ids, covered_spans_by_shape:coverage,
                unsupported_shape_ids:Vec::new(),unattempted_shape_ids:unattempted,complete:interruption.is_none() },
            rejected_reasons,outcome,stop_reason:interruption })
    }
}
