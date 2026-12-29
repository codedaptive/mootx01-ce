//! CorpusKit's tombstone rule for every GLK read that takes item ids from the
//! shared `VectorStore` (CORPUSKIT_SPEC I-25, ruling R-71).
//!
//! CorpusKit's remove path tombstones the content in `corpus_index_state` and
//! deletes its vector rows, except in a representation family another
//! consumer claims: those rows stay until the last claim is released, and
//! CorpusKit's own recall verbs drop tombstoned ids. GLK queries the same store
//! directly, so every such read goes through this filter. It asks CorpusKit
//! which ids are tombstoned (`CorpusIndexStateStore::removed_content_ids`, one
//! batched read per pass) and drops them before any ranking or cut.
//!
//! A GLK item id names one of three things. A drawer id is the key CorpusKit's
//! index state uses for whole content (CorpusKit never indexes passages), so
//! only drawer ids can be tombstoned. A node id keys a container's centroid row,
//! and a fact id keys fact-scoped span rows; index state never names either, so
//! reads keyed by them are not filtered here. Filtered GLK reads are therefore
//! the ones whose ids are drawer ids: drawer span rows and drawer vectors read by
//! id or by scope, the lanes' drawer lists, and the drawer members of a container
//! cohort or representative set. A drawer reached through a container read is
//! filtered at cohort and representative selection, not at the centroid row.
//!
//! The index state is the estate Corpus's, registered when the estate opens
//! with a Corpus (`EstateCoordinator::register_corpus_index_state`). Without one
//! there is no CorpusKit tombstone to honour, and every read passes through
//! unchanged with no extra read.

use std::collections::HashSet;
use std::sync::Arc;

use corpus_kit::{CorpusIndexStateStore, CorpusKitError};
use engram_lib::Engram;
use synapsekit::engine::metric::DenseMetric;
use synapsekit::vector_store::{VectorMatch, VectorStore};

mod live_read_error;
mod tombstone_stage;

pub use live_read_error::LiveReadError;
pub(crate) use tombstone_stage::TOMBSTONE_STAGE;

/// The estate's tombstone filter. Cheap to clone: it holds the index state
/// behind an `Arc`.
#[derive(Clone, Default)]
pub struct LiveContentFilter {
    index_state: Option<Arc<CorpusIndexStateStore>>,
}

impl LiveContentFilter {
    /// The filter over `index_state`; `None` filters nothing.
    pub fn new(index_state: Option<Arc<CorpusIndexStateStore>>) -> Self {
        Self { index_state }
    }

    /// The members of `ids` CorpusKit has tombstoned. One batched read; an
    /// empty set, or no index state, reads nothing.
    pub fn removed_among(&self, ids: &HashSet<String>) -> Result<HashSet<String>, CorpusKitError> {
        match &self.index_state {
            Some(index_state) if !ids.is_empty() => index_state.removed_content_ids(ids),
            _ => Ok(HashSet::new()),
        }
    }

    /// `ids` without their tombstoned members, in their order. Probe samples
    /// (`recent_item_ids`) and pools read from the store pass through here.
    pub fn live_ids(&self, ids: Vec<String>) -> Result<Vec<String>, CorpusKitError> {
        let removed = self.removed_among(&ids.iter().cloned().collect())?;
        if removed.is_empty() {
            return Ok(ids);
        }
        Ok(ids.into_iter().filter(|id| !removed.contains(id)).collect())
    }

    /// A named scope without its tombstoned members, taken out before the
    /// scope's rows are read. A scoped read never widens: the scope is already
    /// the whole candidate set, as in CorpusKit's scoped float reads.
    pub fn live_scope(&self, scope: &HashSet<String>) -> Result<HashSet<String>, CorpusKitError> {
        let removed = self.removed_among(scope)?;
        Ok(scope.difference(&removed).cloned().collect())
    }

    /// The nearest `limit` live matches of `probe` under `model_id`, in the
    /// store's order (`VectorStore::find_nearest_with_metric`).
    ///
    /// Limit rule, as CorpusKit's recall: the store is read at `limit` first;
    /// when tombstoned rows leave fewer than `limit` live matches and the read
    /// came back full, `k` doubles and the store is read again. A short read
    /// means the lane is exhausted, so the widening ends there. Starting at
    /// `limit` keeps the read unchanged on an estate with no tombstones.
    pub fn nearest(
        &self,
        store: &VectorStore,
        probe: &Engram,
        model_id: &str,
        limit: usize,
        metric: DenseMetric,
    ) -> Result<Vec<VectorMatch>, LiveReadError> {
        if self.index_state.is_none() || limit == 0 {
            return store.find_nearest_with_metric(probe, model_id, limit, metric).map_err(LiveReadError::Vector);
        }
        let mut k = limit;
        loop {
            let matches = store.find_nearest_with_metric(probe, model_id, k, metric).map_err(LiveReadError::Vector)?;
            let ids: HashSet<String> = matches.iter().map(|m| m.item_id.clone()).collect();
            let removed = self.removed_among(&ids).map_err(LiveReadError::Tombstones)?;
            let full = matches.len() >= k;
            let mut live: Vec<VectorMatch> = if removed.is_empty() {
                matches
            } else {
                matches.into_iter().filter(|m| !removed.contains(&m.item_id)).collect()
            };
            // `k > usize::MAX / 2` stops the doubling before it overflows.
            if live.len() >= limit || !full || k > usize::MAX / 2 {
                live.truncate(limit);
                return Ok(live);
            }
            k *= 2;
        }
    }
}
