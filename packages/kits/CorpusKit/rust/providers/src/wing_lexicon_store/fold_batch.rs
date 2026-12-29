//! `WingLexiconStore::fold_batch`.

use corpus_kit::corpus_provider_counts_store::PersistedCountsReference;
use persistence_kit::IsolationLevel;
use std::collections::BTreeSet;

use super::support::{storage_error, timestamp_millis, transaction_error, VERSION};
use super::{WingLexiconBuildReport, WingLexiconDocument, WingLexiconError, WingLexiconStore};

impl WingLexiconStore {
    pub fn fold_batch(&self, wing_id: &str, membership_revision: &str, docs: &[WingLexiconDocument],
                      now_secs: i64, max_documents: usize) -> Result<WingLexiconBuildReport, WingLexiconError> {
        let model_id = Self::model_id(wing_id)?;
        let now_millis = timestamp_millis(now_secs)?;
        if membership_revision.is_empty() || max_documents == 0 || docs.len() > max_documents
            || docs.iter().any(|d| !Self::admitted(d))
            || docs.iter().map(|d| &d.id).collect::<BTreeSet<_>>().len() != docs.len() { return Err(WingLexiconError::InvalidCohort); }
        let (mut state, row) = self.current(&model_id)?;
        let old = state.generation.clone();
        let ids: Vec<&str> = docs.iter().map(|d| d.id.as_str()).collect();
        let prior = self.counts.references_for(&model_id, VERSION, &ids).map_err(storage_error)?;
        let mut novel = Vec::new();
        let mut reason = if matches!(state.reason.as_deref(), Some("revisedSource" | "workLimit")) {
            state.reason.clone()
        } else { None };
        for doc in docs {
            if let Some(existing) = prior.get(&doc.id) {
                if existing.revision == doc.revision && existing.digest == doc.digest { continue; }
                reason = Some("revisedSource".to_string()); break;
            }
            novel.push(doc);
        }
        if state.reason.as_deref() == Some("workLimit") {reason = state.reason.clone();}
        if reason.is_none() && !state.membership_revision.is_empty() && state.membership_revision != membership_revision {
            reason = Some("changedCohort".into());
        }
        if reason.is_none() { Self::add_pairs(&novel.iter().map(|d| (*d).clone()).collect::<Vec<_>>(), &mut state.pairs)?; }
        let folded = if reason.is_none() { novel } else { Vec::new() };
        let covered = row.as_ref().map_or(0, |r| r.document_count) + folded.len();
        if !folded.is_empty() || reason.is_some() {
            state.dirty = true; state.reason = reason.or(Some("newSources".into()));
            state.membership_revision = membership_revision.into();
            let mut block = |tx: &dyn persistence_kit::StorageTransaction| {
                let rows = tx.row_store();
                self.save(&state, &model_id, covered, now_millis, &rows).map_err(transaction_error)?;
                for doc in &folded {
                    self.counts.upsert_reference_into(&PersistedCountsReference {
                        model_id: model_id.clone(), model_version: VERSION.into(), content_id: doc.id.clone(),
                        revision: doc.revision, digest: doc.digest.clone(), updated_at_millis: now_millis,
                        flags: 0, growth_term_digests: vec![],
                    }, &rows).map_err(transaction_error)?;
                }
                Ok(())
            };
            self.storage.transaction(IsolationLevel::Serializable, &mut block).map_err(storage_error)?;
        }
        Ok(WingLexiconBuildReport { wing_id: wing_id.into(), old_generation: old, new_generation: None,
            covered, completed: folded.is_empty() && !state.dirty, reason: state.reason.clone() })
    }
}
