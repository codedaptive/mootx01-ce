//! `DerivationStore::prepare`: checks a staged result against its source and policy and
//! assembles its artifacts.

use std::collections::BTreeMap;
use crate::derivations::*;
use super::helpers::{blob, equals, integer, source_disposition, storage_error, text};

impl DerivationStore {
    pub fn prepare(&self, result_id: &str, source: Option<&DerivationSourceSnapshot>,
        policy: &DerivationAcceptancePolicy,
        validate_artifacts: Option<&DerivationArtifactValidator<'_>>) -> Result<DerivationPreparation, DerivationStoreError> {
        let Some(result) = self.result(result_id)? else { return Ok(preparation(DerivationDisposition::Waiting, "missing_result")); };
        let Some(source) = source else { return Ok(preparation(DerivationDisposition::Waiting, "missing_source")); };
        if let Some(disposition) = source_disposition(&result, source) { return Ok(preparation(disposition, "source_not_current")); }
        let work = &result.work_key;
        let Some(&rank) = policy.quality_ranks.get(&result.quality_profile_id) else {
            return Ok(preparation(DerivationDisposition::Refused, "unqualified_policy"));
        };
        if work.task_id != policy.task_id || work.semantic_recipe_id != policy.semantic_recipe_id
            || work.catalog_id != policy.catalog_id || work.target_policy_revision != policy.target_policy_revision {
            return Ok(preparation(DerivationDisposition::Refused, "unqualified_policy"));
        }
        let scoped_negative = result.outcome == DerivationOutcome::FilteredNegative
            && work.task_id == "fact-qualification"
            && work.semantic_recipe_id == "shape-classifier-v1"
            && work.catalog_id == fact_extraction_kit::FactShapeCatalog::CATALOG_ID
            && result.artifact_refs.is_empty()
            && result.coverage.qualification_scope(source.text.len()).is_some();
        let template_selection = work.task_id == "fact-qualification"
            && work.semantic_recipe_id == "shape-classifier-v1"
            && work.catalog_id == fact_extraction_kit::FactShapeCatalog::CATALOG_ID
            && result.outcome == DerivationOutcome::CompleteEmpty && result.artifact_refs.is_empty()
            && result.coverage.template_selection_scope(source.text.len()).is_some();
        let scoped_reason=result.coverage.reason.as_deref().is_some_and(|r|r.starts_with("template-selection-v1:"));
        if scoped_reason && !template_selection {return Ok(preparation(DerivationDisposition::Invalid,"invalid_template_selection"));}
        if !(template_selection || scoped_negative || result.coverage.validates(source.text.len(), result.outcome))
            || result.artifact_refs.iter().any(|r| r.artifact_id.is_empty() || r.kind.is_empty()
                || r.contract_version <= 0 || r.byte_count < 0 || r.part_count <= 0 || !is_digest(&r.digest)) {
            return Ok(preparation(DerivationDisposition::Invalid, "invalid_coverage_or_artifact"));
        }
        let qualified_negative = scoped_negative || result.outcome == DerivationOutcome::FilteredNegative
            && work.task_id == "fact-qualification"
            && work.catalog_id == fact_extraction_kit::FactShapeCatalog::CATALOG_ID
            && result.artifact_refs.is_empty() && result.coverage.complete
            && result.coverage.omitted_ranges.is_empty()
            && result.coverage.requested_shape_ids.iter().map(String::as_str).collect::<std::collections::BTreeSet<_>>()
                == fact_extraction_kit::FactShapeCatalog::SHAPES.iter().map(|shape| shape.id).collect();
        let partial_facts = result.outcome == DerivationOutcome::Partial && work.task_id == "fact-extraction"
            && work.semantic_recipe_id == super::super::FactDerivationAdapter::TYPED_SEMANTIC_RECIPE_ID
            && result.artifact_refs.len() == 1 && result.artifact_refs[0].kind == "kg-canonical-facts.v1";
        if !matches!(result.outcome, DerivationOutcome::CompleteWithResults | DerivationOutcome::CompleteEmpty) && !qualified_negative && !partial_facts {
            return Ok(preparation(DerivationDisposition::Retained, "incomplete_attempt"));
        }
        if !qualified_negative && (result.outcome == DerivationOutcome::CompleteEmpty) != result.artifact_refs.is_empty() {
            return Ok(preparation(DerivationDisposition::Invalid, "outcome_artifact_mismatch"));
        }
        let rows = self.storage.row_store().query("derivation_result_parts", Some(&equals("derivation_result_parts", "result_id", result_id)), &[], None, None).map_err(storage_error)?;
        let refs: BTreeMap<_,_> = result.artifact_refs.iter().map(|r| (&r.artifact_id,r)).collect();
        if rows.iter().any(|row| {
            let Some(reference) = text(row,"artifact_id").and_then(|id| refs.get(&id.to_owned())) else { return true; };
            !matches!(integer(row,"part_index"),Some(index) if index >= 0 && index < reference.part_count)
        }) { return Ok(preparation(DerivationDisposition::Invalid, "unexpected_part")); }
        let mut artifacts = BTreeMap::new();
        for reference in &result.artifact_refs {
            let mut matching: Vec<_> = rows.iter().filter(|row| text(row,"artifact_id") == Some(reference.artifact_id.as_str())).collect();
            matching.sort_by_key(|row| integer(row,"part_index").unwrap_or(-1));
            if matching.len() != reference.part_count as usize { return Ok(preparation(DerivationDisposition::Waiting, "missing_parts")); }
            let mut bytes = Vec::new();
            for (index,row) in matching.iter().enumerate() {
                let Some(payload) = blob(row,"payload") else { return Ok(preparation(DerivationDisposition::Invalid, "invalid_part")); };
                if integer(row,"part_index") != Some(index as i64) || text(row,"digest") != Some(DerivationIdentity::raw_digest(payload).as_str()) {
                    return Ok(preparation(DerivationDisposition::Invalid, "invalid_part"));
                }
                bytes.extend_from_slice(payload);
            }
            if bytes.len() as i64 != reference.byte_count || DerivationIdentity::raw_digest(&bytes) != reference.digest {
                return Ok(preparation(DerivationDisposition::Invalid, "artifact_digest_mismatch"));
            }
            artifacts.insert(reference.artifact_id.clone(), bytes);
        }
        if !artifacts.is_empty() && !matches!(validate_artifacts, Some(validate) if validate(&result,&artifacts,source)?) {
            return Ok(preparation(DerivationDisposition::Invalid, "artifact_contract_rejected"));
        }
        Ok(DerivationPreparation { disposition: DerivationDisposition::Ready, reason: None,
            prepared: Some(PreparedDerivationAcceptance { result, artifacts, quality_rank: rank,
                active_provider_recipe_id: policy.active_provider_recipe_id.clone() }) })
    }
}

fn preparation(disposition: DerivationDisposition, reason: &str) -> DerivationPreparation {
    DerivationPreparation { disposition, reason: Some(reason.into()), prepared: None }
}
fn is_digest(value: &str) -> bool { value.len()==64 && value.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) }
