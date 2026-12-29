//! `DerivationStore::select`: the acceptance selection tiers, and the ranking helpers they use.

use std::collections::BTreeMap;
use persistence_kit::{RowStore, TypedValue};
use crate::derivations::*;
use super::helpers::{acceptance_id, blob, equals, integer, outcome_text, row, source_disposition, storage_error, text};

impl DerivationStore {
    pub(super) fn select(prepared: &PreparedDerivationAcceptance, current_source: &DerivationSourceSnapshot,
        row_store: &dyn RowStore, replacing: Option<&str>) -> Result<DerivationDisposition, DerivationStoreError> {
        let result = &prepared.result;
        if let Some(disposition) = source_disposition(result,current_source) { return Ok(disposition); }
        if read_result(&result.result_id,row_store)? != Some(result.clone()) { return Ok(DerivationDisposition::Invalid); }
        let work_digest = result.work_key.digest()?;
        let id = acceptance_id(&work_digest)?;
        if let Some(current) = row("derivation_acceptance",&id,row_store).map_err(storage_error)? {
            let (Some(rank),Some(selected)) = (integer(&current,"quality_rank"),text(&current,"result_id")) else {
                return Err(DerivationStoreError::Invalid("invalid acceptance pointer".into()));
            };
            if selected == result.result_id { return Ok(DerivationDisposition::Accepted); }
            // The pointer names the invalid result this one re-derives
            // (`commit_replacing_invalid`): no tier applies, this replaces it.
            let replaces_invalid = replacing == Some(selected);
            // A pointer whose result is gone (a discarded or retracted result
            // whose delete arrived by sync) selects nothing: this result
            // replaces it rather than being retained against a missing one.
            let previous_result = if replaces_invalid { None } else { read_result(selected,row_store)? };
            if let Some(previous) = previous_result.as_ref() {
                let previous_partial = previous.outcome == DerivationOutcome::Partial;
                let current_partial = result.outcome == DerivationOutcome::Partial;
                // Selection order: qualified rank, then complete over partial,
                // then this device's active recipe, then partial coverage, then
                // the lower result ID. With an active recipe set (the fact drain
                // and the receiver), a same-content replay of the same recipe is
                // retained before the partial and result-ID tiers. Without one
                // (lattice and qualification acceptance) the order is rank,
                // completeness, coverage, lower result ID.
                if rank > prepared.quality_rank {return Ok(DerivationDisposition::Retained);}
                if rank == prepared.quality_rank && !previous_partial && current_partial {return Ok(DerivationDisposition::Retained);}
                let standing = if rank == prepared.quality_rank {
                    active_recipe_standing(previous, result, prepared.active_provider_recipe_id.as_deref())
                } else { ActiveRecipeStanding::Neither };
                // The active-recipe tier sits below completeness in both
                // directions: a held partial result never keeps out an
                // equal-rank complete one.
                if standing == ActiveRecipeStanding::Selected && previous_partial == current_partial {return Ok(DerivationDisposition::Retained);}
                if standing == ActiveRecipeStanding::Challenger && previous_partial == current_partial {
                    // The active recipe's result replaces the other recipe's.
                } else if rank == prepared.quality_rank && prepared.active_provider_recipe_id.is_some() && is_replay(result, previous) {
                    // Same recipe and content: the acceptance pointer is not
                    // written, whichever result ID is lower.
                    return Ok(DerivationDisposition::Retained);
                } else if previous_partial && current_partial && rank == prepared.quality_rank {
                    // Stable ordering independent of receipt arrival: larger validated
                    // fact collections, then coverage, then the immutable digest.
                    let mut bytes=Vec::new();
                    let mut parts=row_store.query("derivation_result_parts",Some(&equals("derivation_result_parts","result_id",selected)),&[],None,None).map_err(storage_error)?;
                    parts.sort_by_key(|part|integer(part,"part_index").unwrap_or(-1));
                    for part in &parts {if text(part,"artifact_id")==Some("canonical-facts-v1") {
                        bytes.extend_from_slice(blob(part,"payload").ok_or_else(||DerivationStoreError::Invalid("missing accepted partial payload".into()))?);
                    }}
                    let current=prepared.artifacts.get("canonical-facts-v1").ok_or_else(||DerivationStoreError::Invalid("missing partial payload".into()))?;
                    if partial_fact_rank(result,current)? <= partial_fact_rank(previous,&bytes)? {
                        return Ok(DerivationDisposition::Retained);
                    }
                } else if rank == prepared.quality_rank && !previous_partial && !current_partial && selected < result.result_id.as_str() {
                    return Ok(DerivationDisposition::Retained);
                }
            }
        }
        row_store.upsert("derivation_acceptance",BTreeMap::from([
            ("id".into(),TypedValue::Text(id)), ("work_key_digest".into(),TypedValue::Text(work_digest)),
            ("result_id".into(),TypedValue::Text(result.result_id.clone())),
            ("result_digest".into(),TypedValue::Text(result.result_digest.clone())),
            ("source_revision_digest".into(),TypedValue::Text(result.work_key.source_revision.digest()?)),
            ("quality_rank".into(),TypedValue::Int(prepared.quality_rank)),
            ("outcome".into(),TypedValue::Text(outcome_text(result.outcome).into())),
        ]), &["id".into()]).map_err(storage_error)?;
        Ok(DerivationDisposition::Accepted)
    }
}

fn partial_fact_rank(result:&DerivationResult,bytes:&[u8])->Result<(usize,i64,String),DerivationStoreError> {
    let payload:serde_json::Value=serde_json::from_slice(bytes).map_err(|e|DerivationStoreError::Invalid(e.to_string()))?;
    let count=payload.get("facts").and_then(serde_json::Value::as_array)
        .ok_or_else(||DerivationStoreError::Invalid("invalid accepted partial facts".into()))?.len();
    let coverage=result.coverage.covered_ranges_by_shape.values().map(|ranges| {
        let mut sorted=ranges.clone();sorted.sort_by_key(|r|(r.start,r.end));
        let mut end=0;let mut total=0;
        for range in sorted {total+=(range.end-range.start.max(end)).max(0);end=end.max(range.end);}
        total
    }).sum();
    Ok((count,coverage,result.result_digest.clone()))
}

/// Which of two equal-rank results the active recipe favours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ActiveRecipeStanding { Selected, Challenger, Neither }

/// `Selected` / `Challenger` when exactly that result's `provider_recipe_id`
/// is `active`; `Neither` when there is no active recipe or both or neither
/// result is the active recipe's.
fn active_recipe_standing(selected: &DerivationResult, challenger: &DerivationResult, active: Option<&str>) -> ActiveRecipeStanding {
    let Some(active) = active else { return ActiveRecipeStanding::Neither };
    match (selected.provider_recipe_id == active, challenger.provider_recipe_id == active) {
        (true, false) => ActiveRecipeStanding::Selected,
        (false, true) => ActiveRecipeStanding::Challenger,
        _ => ActiveRecipeStanding::Neither,
    }
}

/// A replay: the same package, recipe, quality profile, outcome, coverage and
/// artifact references (with their digests). Only the producer device and
/// `created_at`, and so the result ID, may differ.
fn is_replay(challenger: &DerivationResult, selected: &DerivationResult) -> bool {
    challenger.package_id == selected.package_id && challenger.provider_recipe_id == selected.provider_recipe_id
        && challenger.quality_profile_id == selected.quality_profile_id && challenger.outcome == selected.outcome
        && challenger.coverage == selected.coverage && challenger.artifact_refs == selected.artifact_refs
}
