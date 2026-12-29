//! `TypedFactProgress::append`: folds one checked chunk result into the checkpoint.

use fact_extraction_kit::FactExtractorModelSpec;
use std::collections::BTreeMap;

use crate::derivations::{SourceByteRange};
use super::fact_rejection_code::fact_rejection_code;
use super::{FactDerivationAdapter, TypedFactCandidate, TypedFactProgress};

impl TypedFactProgress {
    pub fn append(&mut self,result: &fact_extraction_kit::ShapedFactResult,excluded_shape_ids: &[String],qualification_work_key: Option<&str>,
        request: &fact_extraction_kit::FactExtractionRequest,chunk: &fact_extraction_kit::FactSourceChunk,spec: &FactExtractorModelSpec,
        library: Option<&fact_extraction_kit::FactTemplateLibrary>,expected_shape_ids:&[String])
        -> Result<(),fact_extraction_kit::FactExtractionError> {
        use fact_extraction_kit::{FactShapeCatalog,ShapedFactOutcome,FactGroundingValidator,FactExtractionError as Error};
        use std::collections::BTreeSet;
        if !result.rejected_reasons.is_empty() {
            let counts=self.rejection_reason_counts.get_or_insert_with(BTreeMap::new);
            for reason in &result.rejected_reasons {
                let count=counts.entry(fact_rejection_code(reason).into()).or_default();
                *count=(*count).clamp(0,1_000_000).saturating_add(1).min(1_000_000);
            }
        }
        let catalog: BTreeSet<String> = FactShapeCatalog::SHAPES.iter().map(|s|s.id.into()).collect();
        let expected:BTreeSet<String>=expected_shape_ids.iter().cloned().collect();
        if expected.is_empty() || !expected.is_subset(&catalog) || expected.len()!=expected_shape_ids.len()
            || ((!self.covered_ranges.is_empty() || !self.partial_ranges_by_shape.is_empty()) && self.coverage().requested_shape_ids.iter().cloned().collect::<BTreeSet<_>>()!=expected) {
            return Err(Error::InvalidRequest("typed provider shape scope changed or is invalid".into()));
        }
        let partial = result.outcome == ShapedFactOutcome::Partial;
        let requested: BTreeSet<_> = result.coverage.requested_shape_ids.iter().cloned().collect();
        let unattempted: BTreeSet<_> = result.coverage.unattempted_shape_ids.iter().cloned().collect();
        let extracted: BTreeSet<_> = if partial {
            result.coverage.covered_spans_by_shape.keys().cloned().collect()
        } else { requested.clone() };
        let excluded: BTreeSet<_> = excluded_shape_ids.iter().cloned().collect();
        if !matches!(result.outcome,ShapedFactOutcome::CompleteWithResults|ShapedFactOutcome::CompleteEmpty|ShapedFactOutcome::Partial|ShapedFactOutcome::Rejected)
            || (result.outcome==ShapedFactOutcome::CompleteEmpty && !result.rejected_reasons.is_empty())
            || (result.outcome==ShapedFactOutcome::Rejected && result.rejected_reasons.is_empty())
            || result.coverage.complete == partial
            || !result.coverage.unsupported_shape_ids.is_empty()
            || (!partial && !unattempted.is_empty())
            || (partial && (unattempted.is_empty() || !extracted.is_disjoint(&unattempted)
                || extracted.union(&unattempted).cloned().collect::<BTreeSet<_>>() != requested))
            || requested.len()!=result.coverage.requested_shape_ids.len() || !requested.is_disjoint(&excluded)
            || requested.union(&excluded).cloned().collect::<BTreeSet<_>>()!=expected
            || (!excluded.is_empty() && qualification_work_key.is_none())
            || result.canonical_candidates.iter().map(|c|&c.candidate).collect::<Vec<_>>()!=result.response.candidates.iter().collect::<Vec<_>>()
            || (!partial && (matches!(result.outcome,ShapedFactOutcome::CompleteEmpty|ShapedFactOutcome::Rejected)!=result.canonical_candidates.is_empty())) {
            let mut counts = std::collections::BTreeMap::<String, usize>::new();
            for reason in &result.rejected_reasons {
                *counts.entry(reason.chars().take(96).collect()).or_default() += 1;
            }
            let reasons = counts.iter().take(8).map(|(reason, count)| format!("{reason}={count}")).collect::<Vec<_>>().join(",");
            let outcome = match result.outcome {
                ShapedFactOutcome::CompleteWithResults => "completeWithResults", ShapedFactOutcome::CompleteEmpty => "completeEmpty",
                ShapedFactOutcome::Partial => "partial", ShapedFactOutcome::Rejected => "rejected", ShapedFactOutcome::Unsupported => "unsupported",
            };
            return Err(Error::InvalidRequest(format!("typed extraction has rejected, partial or unsupported work; outcome={outcome}; accepted={}; rejected={}; reasons=[{reasons}]", result.canonical_candidates.len(), result.rejected_reasons.len())));
        }
        for id in &extracted {
            if !typed_chunk_covered(result.coverage.covered_spans_by_shape.get(id).map(Vec::as_slice).unwrap_or(&[]),chunk) {
                return Err(Error::InvalidRequest("typed extraction did not cover requested shape".into()));
            }
        }
        let grounded_candidates = if result.canonical_candidates.iter().any(|c|c.canonical_value.template_payload.is_some()) {
            let mut accepted=Vec::new();
            for item in &result.canonical_candidates {
                let mut response=result.response.clone(); response.candidates=vec![item.candidate.clone()];
                let grounded=FactGroundingValidator::validate_chunk(&response,request,chunk,spec);
                if !grounded.rejected.is_empty() || grounded.accepted.len()!=1 {
                    return Err(Error::InvalidRequest("typed extraction failed source grounding".into()));
                }
                accepted.extend(grounded.accepted);
            }
            accepted
        } else {
            let grounded=FactGroundingValidator::validate_chunk(&result.response,request,chunk,spec);
            if !grounded.rejected.is_empty() || grounded.accepted.len()!=result.canonical_candidates.len() {
                return Err(Error::InvalidRequest("typed extraction failed source grounding".into()));
            }
            grounded.accepted
        };
        let mut additions=Vec::new();
        for (candidate,shaped) in grounded_candidates.into_iter().zip(&result.canonical_candidates) {
            let value=&shaped.canonical_value;
            if !requested.contains(&value.shape_id) || !FactDerivationAdapter::validates_canonical(&shaped.candidate,value,&chunk.text,library) {
                return Err(Error::InvalidRequest("typed canonical normalization rejected a candidate".into()));
            }
            if !self.candidates.iter().any(|old| old.candidate.subject==candidate.subject && old.candidate.predicate==candidate.predicate
                && old.candidate.object==candidate.object && old.candidate.evidence_quote==candidate.evidence_quote
                && old.candidate.evidence_span==candidate.evidence_span && old.canonical_value==*value) {
                additions.push(TypedFactCandidate { candidate,canonical_value:value.clone(),judge_source:shaped.judge_source });
            }
        }
        self.covered_shape_ids=if expected==catalog {None}else{Some(expected.into_iter().collect())};
        self.candidates.extend(additions);
        if partial {
            for id in &extracted {
                let ranges = self.partial_ranges_by_shape.entry(id.clone()).or_default();
                let range = SourceByteRange::new(chunk.span.start_utf8_byte as i64,chunk.span.end_utf8_byte as i64);
                if !ranges.contains(&range) { ranges.push(range); }
            }
        } else {
            self.covered_ranges.push(SourceByteRange::new(chunk.span.start_utf8_byte as i64,chunk.span.end_utf8_byte as i64));
        }
        if !excluded.is_empty() { if let Some(key)=qualification_work_key {
            for shape in &excluded {
                let ranges=self.partial_ranges_by_shape.entry(shape.clone()).or_default();
                let range=SourceByteRange::new(chunk.span.start_utf8_byte as i64,chunk.span.end_utf8_byte as i64);
                if !ranges.contains(&range) {ranges.push(range);}
            }
            let ranges=self.qualified_exclusion_ranges.entry(key.into()).or_default();
            let range=SourceByteRange::new(chunk.span.start_utf8_byte as i64,chunk.span.end_utf8_byte as i64);
            if !ranges.contains(&range) {ranges.push(range);}
            let previous=self.qualified_excluded_shapes.entry(key.into()).or_default();
            let union:std::collections::BTreeSet<_>=previous.iter().cloned().chain(excluded).collect();
            *previous=union.into_iter().collect();
        } }
        Ok(())
    }
}
fn typed_chunk_covered(spans:&[fact_extraction_kit::FactSourceSpan],chunk:&fact_extraction_kit::FactSourceChunk)->bool {
    let mut offsets:Vec<usize>=chunk.text.char_indices().map(|(i,_)|i).collect(); offsets.push(chunk.text.len());
    let mut ranges=Vec::new();
    for span in spans {
        let Some(start)=span.start.checked_sub(chunk.span.start) else { return false; };
        let Some(end)=span.end.checked_sub(chunk.span.start) else { return false; };
        if start>end || end>=offsets.len() || span.start_utf8_byte!=chunk.span.start_utf8_byte+offsets[start]
            || span.end_utf8_byte!=chunk.span.start_utf8_byte+offsets[end] { return false; }
        ranges.push((span.start_utf8_byte,span.end_utf8_byte));
    }
    ranges.sort(); let mut through=chunk.span.start_utf8_byte;
    for (start,end) in ranges { if start>through { return false; } through=through.max(end); }
    through==chunk.span.end_utf8_byte
}
