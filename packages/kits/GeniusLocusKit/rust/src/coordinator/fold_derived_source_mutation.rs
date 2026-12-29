//! `EstateCoordinator::DERIVED_CENTROID_FOLD_ATTEMPTS`: Attempts the post-commit centroid fold
//! makes before it settles for the durable repair marker.
//! `EstateCoordinator::fold_derived_source_mutation`: Fold derived state only after a successful
//! canonical mutation.
//! `EstateCoordinator::fold_committed_source_centroids`: The centroid half of
//! `fold_derived_source_mutation`.

use super::*;

impl EstateCoordinator {
    /// Attempts the post-commit centroid fold makes before it settles for the durable repair
    /// marker. The fold re-reads every lane row it touches on each attempt, so a retry after a
    /// lost race is exact. A race is lost only while another fold (a span-encode drain folding a
    /// sibling drawer) commits between this fold's read and its commit; the sibling's commit is
    /// finished by the time the retry reads, so three attempts clear the observed contention
    /// without holding the verb behind a busy drain. The impatient capture's inline fold
    /// (`fold_impatient_capture_centroids`) makes the same number of attempts; its concurrent
    /// fold is the Corpus drain worker folding another capture.
    pub const DERIVED_CENTROID_FOLD_ATTEMPTS: usize = 3;

    /// Fold derived state only after a successful canonical mutation. Checkpoints retain old
    /// centroid ancestry; a refused move/state change leaves it untouched.
    ///
    /// By the time this runs the mutation has COMMITTED, so a lost centroid race and the SSC and
    /// corpus steps below are no reason to report it as failed (the errors listed last still are):
    /// - The centroid fold is an optimistic, fenced commit. A lost race
    ///   (`SignalReadError::CentroidCommitLost`) is retried `DERIVED_CENTROID_FOLD_ATTEMPTS`
    ///   times; if every attempt loses, the estate keeps the durable centroid repair marker (the
    ///   drawer is owed a fold, settled by the next rebuild) and this returns `Ok`. A marker write
    ///   that loses its swap to another dirty token leaves the estate owed just the same.
    /// - The SSC-fact write and the corpus re-index of a content change run whatever the
    ///   centroid outcome, so a centroid failure cannot leave a content change half-applied.
    /// Still returned: a wing-lexicon fold failure (before anything else runs), a corpus re-index
    /// failure, and a centroid failure that is not a lost race or a marker that meets `clean` on
    /// every attempt (both after the SSC facts and the corpus re-index have run).
    pub(crate) fn fold_derived_source_mutation(&self, handle: &EstateHandle,
        previous: Option<&Drawer>, current: Option<&Drawer>, now: i64) -> Result<(), VerbDispatchError> {
        let failure = |e: crate::signal_read::SignalReadError| VerbDispatchError::Verb(
            VerbError::UnderlyingEstateFailure { verb: "foldDerivedSourceMutation".into(), reason: e.to_string() });
        self.fold_wing_lexicon_mutation(handle, previous, current, now).map_err(failure)?;
        let Some(id) = current.or(previous).map(|d| d.id.clone()) else { return Ok(()); };
        let centroid = if self.vector_store_for(handle).is_some() {
            let content_unchanged = current.zip(previous).is_some_and(|(after, before)| after.content == before.content);
            self.fold_committed_source_centroids(handle, &id, content_unchanged, now)
        } else { Ok(()) };
        if let (Some(before), Some(after), Some(corpus)) = (previous, current, self.corpus_for(handle)) {
            if before.content != after.content {
                crate::intake::write_ssc_facts(self.estate_for_verb(handle)?, after, now);
                let job = corpus_kit::ContentIndexJob {
                    kind: corpus_kit::ContentIndexJobKind::Upsert, content_id: after.id.clone(),
                    revision: 1, digest: Some(corpus_kit::content_digest(&after.content)), cursor: None,
                };
                corpus.enqueue_change(&job, now).map_err(|e| VerbError::UnderlyingEstateFailure {
                    verb: "foldDerivedSourceMutation".into(), reason: e.to_string() })?;
            }
        }
        centroid.map_err(failure)
    }

    /// The centroid half of `fold_derived_source_mutation`. An unchanged content folds
    /// (replacing the retained old-ancestry addend atomically); a changed or removed content
    /// subtracts the source. Each failed attempt has already marked the estate's centroids dirty
    /// inside `update_lane_centroids`; after the last lost race the marker is written once more
    /// with `?`. `Ok` means the estate is owed a rebuild (the marker was written, or another dirty
    /// token already stands); a marker that fails is returned.
    pub(super) fn fold_committed_source_centroids(&self, handle: &EstateHandle, id: &str, content_unchanged: bool,
        now: i64) -> Result<(), crate::signal_read::SignalReadError> {
        let ids = [id.to_owned()];
        for attempt in 1..=Self::DERIVED_CENTROID_FOLD_ATTEMPTS {
            let result = if content_unchanged {
                self.fold_container_centroid_sources(handle, &ids, now)
            } else {
                self.remove_container_centroid_sources(handle, &ids, now)
            };
            match result {
                Err(crate::signal_read::SignalReadError::CentroidCommitLost) => {
                    // Lost the fenced commit to a concurrent fold. Retry, or leave the drawer
                    // owed a fold once the attempts run out.
                    if attempt == Self::DERIVED_CENTROID_FOLD_ATTEMPTS {
                        self.mark_container_centroids_dirty(handle, now)?;
                    }
                }
                other => return other,
            }
        }
        Ok(())
    }
}
