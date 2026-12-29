//! `DerivationStore` restore reads: the candidates to restore an acceptance from and the
//! dangling acceptance scan.

use persistence_kit::{Column, OrderClause, OrderDirection, StoragePredicate, TypedValue};
use crate::derivations::*;
use super::helpers::{blob, equals, outcome_text, storage_error, text};

/// Unranked rows read per page while collecting restore candidates.
const CANDIDATE_PAGE_SIZE: usize = 256;

impl DerivationStore {
    /// The candidates for restoring `work_key_digest`'s acceptance, at most
    /// `limit`: first the results this device's acceptance ranked (accepted or
    /// retained here), best stored rank first, then the lower result ID; then,
    /// while the limit allows, the publications it never ranked (rows staged
    /// before format 1.16 and rows it has not evaluated), lower result ID
    /// first. Only publications count toward the limit: the duty's attempt
    /// records (no artifact, coverage not complete) can never be accepted, so
    /// they are skipped however many there are. The ranked read runs its
    /// filter, order and limit in the storage query. The unranked read pages in
    /// result-ID order; the query drops the outcomes no acceptance takes
    /// (rejected, failed, unsupported), and only a partial row's envelope is
    /// decoded to tell an attempt record from a partial publication. Every
    /// candidate still goes through the full receiver acceptance.
    pub fn restore_candidates(&self, work_key_digest: &str, limit: usize) -> Result<Vec<String>, DerivationStoreError> {
        if limit == 0 { return Ok(vec![]); }
        let rows = self.storage.row_store();
        let work = equals("derivation_results", "work_key_digest", work_key_digest);
        let rank = Column::new("derivation_results", "quality_rank");
        let id = Column::new("derivation_results", "id");
        let mut candidates: Vec<String> = rows.query_projected("derivation_results", &["id"],
            Some(&StoragePredicate::And(vec![work.clone(), StoragePredicate::IsNotNull(rank.clone())])),
            &[OrderClause::new(rank.clone(), OrderDirection::Descending), OrderClause::new(id.clone(), OrderDirection::Ascending)],
            Some(limit), None).map_err(storage_error)?.iter().filter_map(|row| text(row, "id").map(str::to_owned)).collect();
        let acceptable: Vec<TypedValue> = [DerivationOutcome::CompleteWithResults, DerivationOutcome::CompleteEmpty,
            DerivationOutcome::FilteredNegative, DerivationOutcome::Partial].into_iter()
            .map(|outcome| TypedValue::Text(outcome_text(outcome).into())).collect();
        let mut after: Option<String> = None;
        while candidates.len() < limit {
            let mut predicate = vec![work.clone(), StoragePredicate::IsNull(rank.clone()),
                StoragePredicate::In(Column::new("derivation_results", "outcome"), acceptable.clone())];
            if let Some(after) = &after { predicate.push(StoragePredicate::Gt(id.clone(), TypedValue::Text(after.clone()))); }
            let page = rows.query_projected("derivation_results", &["id", "outcome", "envelope"],
                Some(&StoragePredicate::And(predicate)), &[OrderClause::new(id.clone(), OrderDirection::Ascending)],
                Some(CANDIDATE_PAGE_SIZE), None).map_err(storage_error)?;
            for row in &page {
                if candidates.len() >= limit { break; }
                let Some(result_id) = text(row, "id") else { continue };
                if text(row, "outcome") == Some(outcome_text(DerivationOutcome::Partial)) {
                    let publication = blob(row, "envelope")
                        .and_then(|bytes| super::super::received_json::from_slice::<DerivationResult>(bytes).ok())
                        .is_some_and(|envelope| !envelope.artifact_refs.is_empty() || envelope.coverage.complete);
                    if !publication { continue; }
                }
                candidates.push(result_id.to_owned());
            }
            let Some(last) = page.last().and_then(|row| text(row, "id")).filter(|_| page.len() == CANDIDATE_PAGE_SIZE) else { break };
            after = Some(last.to_owned());
        }
        Ok(candidates)
    }

    /// One page of acceptance pointers in pointer-ID order after `after_id`,
    /// with the work-key digest of each pointer whose result row is gone. The
    /// second value is the page's last pointer ID, None once the scan has
    /// passed the final pointer.
    pub fn dangling_acceptances(&self, after_id: Option<&str>, limit: usize)
        -> Result<(Vec<String>, Option<String>), DerivationStoreError> {
        let limit = limit.max(1);
        let rows = self.storage.row_store();
        let predicate = after_id.map(|id| StoragePredicate::Gt(Column::new("derivation_acceptance", "id"), TypedValue::Text(id.into())));
        let pointers = rows.query("derivation_acceptance", predicate.as_ref(),
            &[OrderClause::new(Column::new("derivation_acceptance", "id"), OrderDirection::Ascending)], Some(limit), None)
            .map_err(storage_error)?;
        let named: Vec<TypedValue> = pointers.iter().filter_map(|p| text(p, "result_id").map(|id| TypedValue::Text(id.into()))).collect();
        let present: std::collections::BTreeSet<String> = if named.is_empty() { Default::default() } else {
            rows.query("derivation_results", Some(&StoragePredicate::In(Column::new("derivation_results", "id"), named)), &[], None, None)
                .map_err(storage_error)?.iter().filter_map(|r| text(r, "id").map(str::to_owned)).collect()
        };
        let dangling = pointers.iter().filter_map(|p| {
            let result_id = text(p, "result_id")?;
            if present.contains(result_id) { None } else { text(p, "work_key_digest").map(str::to_owned) }
        }).collect();
        let last = if pointers.len() < limit { None } else { pointers.last().and_then(|p| text(p, "id")).map(str::to_owned) };
        Ok((dangling, last))
    }
}
