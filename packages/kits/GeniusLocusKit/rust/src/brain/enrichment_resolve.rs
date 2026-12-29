//! Q-ID-completion acceptance path (cookbook §2.5): the Rust twin of the Swift
//! `GeniusLocusKit.resolveEnrichmentProposal` (Brain/GeniusLocusKit+resolveEnrichmentProposal.swift).

use crate::coordinator::{remap, EstateCoordinator, VerbDispatchError};
use crate::handle::EstateHandle;
use crate::verbs::lexicon::VerbError;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::provenance::EnrichmentStatus;

impl EstateCoordinator {
    /// Resolve the handle, read the drawer, write the supplied primary Q-ID into
    /// its lattice anchor, then unconditionally set provenance bits 36-41 to
    /// `qidCompleted`. Preserve the UDC code, facets, secondary Q-IDs, and every
    /// other provenance bit from the read.
    ///
    /// `now` is required, in epoch milliseconds, and is used for both audited
    /// writes without reading a clock. The writes are not one transaction: if
    /// the provenance write fails, the anchor stays written.
    ///
    /// Callers are tests only: R-227 grants a written exception to R-151 item 5
    /// for this method alone. The calling route is specified for 1.2.
    ///
    /// # Errors
    ///
    /// A stale handle returns `VerbDispatchError::EstateNotOpen`; a quiesced or
    /// draining estate returns `VerbDispatchError::EstateQuiesced`. An absent
    /// drawer or unavailable drawer store returns `VerbDispatchError::Verb`
    /// carrying `UnderlyingEstateFailure` before either write.
    pub fn resolve_enrichment_proposal(
        &self,
        handle: &EstateHandle,
        row_id: &str,
        wikidata_qid: &str,
        changed_by: &str,
        now: i64,
    ) -> Result<(), VerbDispatchError> {
        let estate = self.estate_for_verb(handle)?;
        let verb = "resolveEnrichmentProposal";
        let estate_id = uuid::Uuid::from_bytes(handle.estate_uuid).to_string();
        let drawer = estate
            .get_drawer(row_id)
            .map_err(|e| -> VerbDispatchError { remap(verb, &estate_id, e).into() })?
            .ok_or_else(|| {
                VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
                    verb: verb.to_string(),
                    reason: format!("resolve_enrichment_proposal: drawer not found: {row_id}"),
                })
            })?;
        let store = self.recall_stores.get(handle).ok_or_else(|| {
            VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
                verb: verb.to_string(),
                reason: "resolve_enrichment_proposal: drawer store unavailable for open estate"
                    .to_string(),
            })
        })?;
        self.bump_recall_generation(handle);
        store
            .reanchor_gated(
                row_id,
                None,
                None,
                Some(LatticeAnchor {
                    udc_code: drawer.udc_code,
                    udc_facets: drawer.udc_facets,
                    wikidata_qid: Some(wikidata_qid.to_string()),
                    wikidata_qids_secondary: drawer.wikidata_qids_secondary,
                }),
                changed_by,
                Some("anchor Q-ID resolved via enrichment-proposal acceptance"),
                now,
            )
            .map_err(|e| -> VerbDispatchError { remap(verb, &estate_id, e).into() })?;
        let new_provenance = (drawer.provenance & !(0x3F_i64 << 36))
            | (EnrichmentStatus::QidCompleted.raw_value() << 36);
        store
            .mutate_provenance(
                row_id,
                new_provenance,
                changed_by,
                Some("enrichment proposal accepted: Q-ID resolved"),
                now,
            )
            .map_err(|e| remap(verb, &estate_id, e).into())
    }
}
