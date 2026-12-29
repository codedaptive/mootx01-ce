//! Enrichment-status retry write: the Rust twin of the Swift
//! `GeniusLocusKit.updateEnrichmentStatus` (Brain/GeniusLocusKit+updateEnrichmentStatus.swift).

use crate::coordinator::{remap, EstateCoordinator, VerbDispatchError};
use crate::handle::EstateHandle;
use crate::verbs::lexicon::VerbError;

impl EstateCoordinator {
    /// Write `new_provenance` to the drawer `row_id` as one audited
    /// provenance mutation by `changed_by`, with the reason
    /// `"maintenance: enrichment-status retry"`. `now` is epoch milliseconds
    /// and stamps the audit event. A quiesced or draining estate still
    /// accepts the write: it checks only that the handle is open.
    ///
    /// # Errors
    /// `VerbDispatchError::EstateNotOpen` for a stale handle;
    /// `VerbDispatchError::Verb` carrying `UnderlyingEstateFailure` when the
    /// estate has no drawer store; otherwise `VerbDispatchError::Verb`
    /// carrying the store error as `remap` maps it: `UnderlyingEstateFailure`
    /// for an absent drawer or a malformed `row_id`.
    pub fn update_enrichment_status(
        &self,
        handle: &EstateHandle,
        row_id: &str,
        new_provenance: i64,
        changed_by: &str,
        now: i64,
    ) -> Result<(), VerbDispatchError> {
        let verb = "updateEnrichmentStatus";
        self.estate_for(handle)
            .map_err(|_| VerbDispatchError::EstateNotOpen { estate_uuid: handle.estate_uuid })?;
        let store = self.recall_stores.get(handle).ok_or_else(|| {
            VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
                verb: verb.to_string(),
                reason: "update_enrichment_status: drawer store unavailable for open estate".to_string(),
            })
        })?;
        let estate_id = uuid::Uuid::from_bytes(handle.estate_uuid).to_string();
        store
            .mutate_provenance(row_id, new_provenance, changed_by, Some("maintenance: enrichment-status retry"), now)
            .map_err(|e| remap(verb, &estate_id, e).into())
    }
}
