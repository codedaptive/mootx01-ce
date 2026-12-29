//! `validate_qualification_exclusions`: the shared local and receiver qualification guard.

use crate::derivations::{DerivationOutcome, DerivationResult};
use persistence_kit::RowStore;
use std::collections::BTreeSet;
use super::fields::{eq, text};
use super::{DerivationReceiverPolicies, ReceiveError, QualificationProof};

/// Shared local/receiver guard: referenced exclusions must be durable decisions
/// for these exact source bytes, shapes and ranges before facts become accepted.
/// The reason is read through the shared grammar (`exclusion_reason`).
/// A cited digest with no acceptance pointer here (the receipt has not arrived,
/// or it sorts after this result and has not been scanned yet) is `Waiting`,
/// never `Refused`. So is a dangling pointer, whose result row is gone (the
/// receipt was accepted here and later discarded or retracted by sync), which
/// the dangling-pointer scan may restore. The acceptance cursor checks a
/// waiting result again on its next lap (`reconcile_derived_artifacts`). Any
/// check that fails on what is present refuses, and a refusal anywhere in the
/// reason wins over a missing receipt elsewhere in it. The local producer
/// (`FactDerivationAdapter`'s publish guard) publishes only on `Valid`. A
/// cited receipt whose stored row has no envelope, an envelope that does not
/// decode, or an identity or row digest that does not match is
/// `ReceiveError::Invalid` (`read_result`).
pub(crate) fn validate_qualification_exclusions(result:&DerivationResult,rows:&dyn RowStore,
    source_bytes:usize,policies:Option<&DerivationReceiverPolicies>)->Result<QualificationProof,ReceiveError> {
    use QualificationProof::{Refused,Valid,Waiting};
    let Some(reason)=&result.coverage.reason else { return Ok(Valid); };
    let Some(parsed)=crate::derivations::exclusion_reason::parse(reason) else { return Ok(Refused); };
    let (clauses,selections)=parsed.parts();
    let revision=result.work_key.source_revision.digest().map_err(|e|e.to_string())?;
    // The receipt accepted here for `digest`: `Ok(Some(Some(_)))`. No
    // pointer, or a dangling pointer whose result row is gone, is a receipt
    // not accepted yet: `Ok(Some(None))` (`derivation_acceptance` never
    // syncs: a pointer is written only when this device accepts a row it
    // holds). A pointer that names another source revision is refused
    // (`Ok(None)`): the digest covers the source revision, so it cannot be
    // this receipt.
    let accepted_for=|digest:&str|->Result<Option<Option<DerivationResult>>,ReceiveError> {
        let pointers=rows.query("derivation_acceptance",Some(&eq("derivation_acceptance","work_key_digest",digest)),
            &[],Some(1),None).map_err(|e|e.to_string())?;
        let Some(pointer)=pointers.first() else { return Ok(Some(None)); };
        if text(pointer,"source_revision_digest")!=Some(revision.as_str()) { return Ok(None); }
        let Some(id)=text(pointer,"result_id") else { return Ok(None); };
        // A missing or undecodable envelope, or one whose identity or digest does
        // not match its row, is invalid; no row is a receipt not accepted yet.
        Ok(Some(crate::derivations::read_result(id,rows)?))
    };
    let work_shapes:BTreeSet<_>=result.coverage.requested_shape_ids.iter().map(String::as_str).collect();
    // Set when a cited receipt is not accepted here yet; returned only once
    // every check on what is present has passed.
    let mut waits=false;
    for clause in clauses {
        // A scoped clause's ranges must lie in the source; a whole clause covers it.
        let required=match &clause.scope {
            Some(ranges) => {
                if ranges.iter().any(|r|r.end>source_bytes as i64) {return Ok(Refused)};
                ranges.clone()
            },
            None => vec![crate::derivations::SourceByteRange::new(0,source_bytes as i64)],
        };
        if !clause.shapes.iter().all(|shape|work_shapes.contains(shape.as_str())) { return Ok(Refused); }
        let accepted=match accepted_for(&clause.digest)? {
            Some(Some(receipt)) => receipt,
            Some(None) => { waits=true; continue; }
            None => return Ok(Refused),
        };
        if accepted.work_key.digest().map_err(|e|e.to_string())? != clause.digest
            || accepted.work_key.task_id!="fact-qualification" || accepted.outcome!=DerivationOutcome::FilteredNegative
            || accepted.work_key.source_revision!=result.work_key.source_revision
            || !accepted.artifact_refs.is_empty()
            || policies.is_some_and(|p|p.policy(&accepted).is_none()) { return Ok(Refused); }
        if clause.scope.is_some() {
            let Some(scope)=accepted.coverage.qualification_scope(source_bytes) else {return Ok(Refused)};
            if required!=vec![scope] {return Ok(Refused)};
        } else if !accepted.coverage.validates(source_bytes,accepted.outcome) {return Ok(Refused)};
        for shape in &clause.shapes {
            if !accepted.coverage.requested_shape_ids.iter().any(|s|s==shape)
                || accepted.coverage.covered_ranges_by_shape.get(shape)!=Some(&required) {return Ok(Refused)};
        }
    }
    for (digest,coverage) in selections {
        if coverage.template_selection_scope(source_bytes).is_none() {return Ok(Refused)};
        let receipt=match accepted_for(&digest)? {
            Some(Some(receipt)) => receipt,
            Some(None) => { waits=true; continue; }
            None => return Ok(Refused),
        };
        if receipt.work_key.digest().map_err(|e|e.to_string())?!=digest
            || receipt.work_key.source_revision!=result.work_key.source_revision
            || receipt.work_key.task_id!="fact-qualification"
            || receipt.work_key.semantic_recipe_id!="shape-classifier-v1"
            || receipt.work_key.catalog_id!=fact_extraction_kit::FactShapeCatalog::CATALOG_ID
            || receipt.outcome!=DerivationOutcome::CompleteEmpty || !receipt.artifact_refs.is_empty()
            || receipt.coverage!=coverage || policies.is_some_and(|p|p.policy(&receipt).is_none()) {return Ok(Refused)};
    }
    Ok(if waits { Waiting } else { Valid })
}
