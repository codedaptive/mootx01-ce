// scoped_lsa/scoped_lsa_build.rs — the EstateCoordinator wing LSA reads and builds: the
// wing list, the cohort, its revision, the build and the maintenance pass.

use crate::{EstateCoordinator, EstateHandle};
use crate::signal_read::{signal_underlying, SignalReadError};
use corpus_kit::content::content_digest;
use corpus_kit_providers::scoped_lsa::{ScopedBuildReport, ScopedBuildRequest, ScopedLsaDocument, ScopedLsaIndex};
use corpus_kit_providers::wing_lexicon_store::WingLexiconDocument;
use persistence_kit::{Column, StoragePredicate, TypedValue};

impl EstateCoordinator {
    pub(crate) fn scoped_lsa_wings(&self, handle: &EstateHandle) -> Result<Vec<(String, String)>, SignalReadError> {
        let storage = self.inventory_snapshot_storage(handle)
            .map_err(signal_underlying)?;
        let rows = storage.row_store().query("nodes", Some(&StoragePredicate::And(vec![
            StoragePredicate::Eq(Column::new("nodes", "depth"), TypedValue::Int(1)),
            StoragePredicate::IsNull(Column::new("nodes", "tombstoned_hlc")),
        ])), &[], None, None).map_err(|e| SignalReadError::Underlying(e.to_string()))?;
        let mut out = Vec::new();
        for row in rows {
            let id = match row.get("id") {
                Some(TypedValue::Uuid(value)) => value.to_string().to_lowercase(),
                Some(TypedValue::Text(value)) => value.to_lowercase(),
                _ => continue,
            };
            if let Some(TypedValue::Text(name)) = row.get("display_name") {
                out.push((id, name.clone()));
            }
        }
        out.sort_by(|a, b| a.0.cmp(&b.0));
        Ok(out)
    }

    /// The wing's LSA cohort is the admitted wing cohort the lexicon reads:
    /// one node read for the wing and one indexed `drawers_in_wing` query,
    /// never a page walk of every active drawer in the estate per wing. The
    /// eligibility rule (state 0-3, sensitivity Normal or Elevated, not
    /// tombstoned) and the id order match the lexicon cohort, so the membership
    /// revision and every stored generation stay valid.
    pub(super) fn scoped_lsa_cohort(&self, handle: &EstateHandle, wing_id: &str,
                         max_documents: usize) -> Result<Vec<ScopedLsaDocument>, SignalReadError> {
        Ok(Self::scoped_lsa_documents(&self.wing_lexicon_cohort(handle, &wing_id.to_lowercase(), max_documents)?))
    }

    pub(super) fn scoped_lsa_documents(cohort: &[WingLexiconDocument]) -> Vec<ScopedLsaDocument> {
        cohort.iter().map(|document| ScopedLsaDocument { id: document.id.clone(),
            revision: document.revision, digest: document.digest.clone(), text: document.text.clone() }).collect()
    }

    fn scoped_lsa_revision(cohort: &[ScopedLsaDocument], wing_id: &str) -> String {
        let identities = cohort.iter().map(|row| format!("{}:{}:{}", row.id, row.revision, row.digest))
            .collect::<Vec<_>>().join("\n");
        content_digest(&format!("{wing_id}\n{identities}"))
    }

    pub fn rebuild_wing_lsa(&self, handle: &EstateHandle, wing_id: &str,
                            now_millis: i64, max_documents: usize) -> Result<ScopedBuildReport, SignalReadError> {
        let cohort = self.scoped_lsa_cohort(handle, wing_id, max_documents)?;
        self.rebuild_wing_lsa_from(handle, wing_id, cohort, now_millis, max_documents)
    }

    /// Build from a cohort the caller has just read, so the import tail's one
    /// wing read serves the touched-wing check, the LSA build and the lexicon
    /// guard. `still_current` re-reads the wing (indexed) before publishing.
    pub(super) fn rebuild_wing_lsa_from(&self, handle: &EstateHandle, wing_id: &str, cohort: Vec<ScopedLsaDocument>,
                             now_millis: i64, max_documents: usize) -> Result<ScopedBuildReport, SignalReadError> {
        let corpus = self.corpus_for(handle).ok_or_else(|| SignalReadError::Underlying("no corpus".into()))?;
        let (storage, vectors, _) = corpus.scoped_lsa_resources();
        let revision = Self::scoped_lsa_revision(&cohort, wing_id);
        self.mark_container_centroids_dirty(handle, now_millis)?;
        ScopedLsaIndex::new(storage, vectors).build_wing_lsa(&ScopedBuildRequest {
            wing_id: wing_id.to_string(), membership_revision: revision.clone(),
            max_documents, now_millis,
        }, &cohort, || {
            let current = self.scoped_lsa_cohort(handle, wing_id, max_documents)
                .map_err(|e| e.to_string())?;
            Ok(Self::scoped_lsa_revision(&current, wing_id) == revision)
        }).map_err(SignalReadError::Underlying)
    }

    pub fn maintain_scoped_lsa(&self, handle: &EstateHandle, now_millis: i64) -> Result<bool, SignalReadError> {
        let Some(corpus) = self.corpus_for(handle) else { return Ok(true); };
        let (storage, vectors, _) = corpus.scoped_lsa_resources();
        let index = ScopedLsaIndex::new(storage, vectors);
        let mut completed = true;
        for (wing, _) in self.scoped_lsa_wings(handle)? {
            let cohort = self.scoped_lsa_cohort(handle, &wing, 10_000_000)?;
            if index.needs_rebuild(&wing, &cohort, 0.10).map_err(SignalReadError::Underlying)? {
                completed = self.rebuild_wing_lsa(handle, &wing, now_millis, 10_000_000)?.completed && completed;
            }
        }
        if completed { index.reclaim_estate_lsa().map_err(SignalReadError::Underlying)?; }
        Ok(completed)
    }
}
