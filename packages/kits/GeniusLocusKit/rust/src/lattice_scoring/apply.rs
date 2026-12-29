// lattice_scoring/apply.rs — EstateCoordinator::apply_lattice_scores, the actor-attributed
// filing apply.

use super::derivation_checks::equals;
use super::{LatticeApplyDisposition, LatticeApplyRequest, LatticeApplyResult};
use crate::{EstateCoordinator, EstateHandle};
use crate::lattice_suggestion_adapter::{LatticeScorePolicy, LatticeSuggestionAdapter as A};
use lattice_lib::lattice_scoring::LatticeLabelCatalog;
use persistence_kit::TypedValue;

impl EstateCoordinator {

    /// Explicit actor-attributed apply. The Locus writer checks both the
    /// current source revision and selected derivation result under its serializable
    /// audited update transaction. Review alone never mutates the source.
    pub fn apply_lattice_scores(&self, handle: &EstateHandle, requests: &[LatticeApplyRequest],
        catalog: &LatticeLabelCatalog, policy: &LatticeScorePolicy,
        actor_id: &str, now_millis: i64) -> Result<Vec<LatticeApplyResult>, String> {
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        if actor_id.trim().is_empty() { return Err("missing authenticated filing actor".into()); }
        let estate = self.estate_for(handle).map_err(|e|e.to_string())?;
        let estate_id = uuid::Uuid::from_bytes(handle.estate_uuid).to_string();
        let mut output = Vec::new();
        for request in requests {
            let suggestion = self.review_lattice_scores(handle, std::slice::from_ref(&request.source_id), catalog, policy)?
                .into_iter().next();
            let Some(suggestion) = suggestion.filter(|value| value.result_id == request.result_id
                && value.source_revision_digest == request.expected_source_revision_digest) else {
                output.push(LatticeApplyResult { request: request.clone(), disposition: LatticeApplyDisposition::Stale });
                continue;
            };
            let Some(source) = estate.get_drawer(&request.source_id).map_err(|e|e.to_string())? else {
                output.push(LatticeApplyResult { request: request.clone(), disposition: LatticeApplyDisposition::Stale });
                continue;
            };
            let anchor = locus_kit::estate_types::LatticeAnchor::new(&suggestion.suggested_code,
                source.udc_facets, source.wikidata_qid, source.wikidata_qids_secondary);
            let work_digest = suggestion.work_key_digest.clone();
            let selected = suggestion.result_id.clone();
            let expected = suggestion.source_revision_digest.clone();
            let reason = format!("accepted FDC suggestion {selected} applied");
            let validation = |row: &persistence_kit::StorageRow, rows: &dyn persistence_kit::RowStore| {
                let current = A::snapshot(&estate_id, &request.source_id, row);
                if !current.as_ref().is_some_and(|source| source.eligible
                    && source.revision.digest().ok().as_deref() == Some(expected.as_str())) {
                    return Ok(false);
                }
                let pointer = rows.query("derivation_acceptance",
                    Some(&equals("derivation_acceptance", "work_key_digest", &work_digest)),
                    &[], Some(1), None)?.into_iter().next();
                Ok(matches!(pointer.as_ref().and_then(|row|row.get("result_id")),
                    Some(TypedValue::Text(result_id)) if result_id == &selected))
            };
            let disposition = if estate.reanchor_anchor_if(&request.source_id, anchor,
                actor_id, &reason, now_millis, &validation).is_ok() {
                LatticeApplyDisposition::Applied
            } else { LatticeApplyDisposition::Stale };
            output.push(LatticeApplyResult { request: request.clone(), disposition });
        }
        Ok(output)
    }
}
