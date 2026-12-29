// blocked_content.rs: the engine's memory of content whose queue job was
// replied `Blocked`: recording a block, the owed count and the refused map the
// drain status reports, and the read that drops the entries whose index work
// is done.
//
// Tests: the content_engine_queue/tests/busy_store.rs unit tests
// a_blocked_record_stops_being_owed_once_it_is_indexed,
// a_permanent_refusal_blocks_on_the_first_attempt_and_is_recorded and
// a_refused_record_leaves_the_refused_map_once_it_is_indexed.

use super::*;

impl CorpusContentEngine {
    /// Remember that the queue job for `content_id` was replied `Blocked`.
    /// Called by the drain when a job's retry budget is spent on a non-busy
    /// failure (`refusal` None), or when it met a permanent refusal and was
    /// blocked at once (`refusal` Some); see `ingest_blocked_owed` and
    /// `ingest_refused_content`.
    pub(crate) fn note_blocked_content(
        &self,
        content_id: &str,
        kind: ContentIndexJobKind,
        refusal: Option<CorpusKitError>,
    ) {
        if let Ok(mut blocked) = self.blocked_content.lock() {
            blocked.insert(content_id.to_string(), (kind, refusal));
        }
    }

    /// How many content records the drain gave up on (replied `Blocked`) and
    /// that still lack the index work the job owed.
    ///
    /// A `Blocked` reply is terminal: the job leaves both queue frontiers, so
    /// `ingest_queue_depth` reads zero while the record has no index state.
    /// This is the count the queue cannot give. It reads the durable index
    /// state, so it heals itself: a record is no longer owed once an upsert is
    /// indexed at the source's current (revision, digest) — a later change, GLK's
    /// reindex sweep, anything — or once the content no longer exists; a
    /// blocked remove is owed until the index state shows the row removed.
    /// Healed entries are dropped from the memory as they are found.
    ///
    /// The memory lives as long as the engine: after a restart the set starts
    /// empty and the owed records are found by GLK's reindex sweep (`sweep_reindex_missing`) instead,
    /// which queues only records with no index state and no pending or claimed job.
    pub fn ingest_blocked_owed(&self) -> CorpusKitResult<usize> {
        Ok(self.settle_blocked_content()?.len())
    }

    /// The content records whose queue job was blocked by a permanent refusal and that still
    /// owe their index work, by content id, each with the structured refusal (today only
    /// `CounterExhausted`). Such a job is replied `Blocked` on its first attempt and never
    /// retried. Healing is as for `ingest_blocked_owed`: a record leaves the map once its index
    /// work is done, and the map starts empty after a restart.
    pub fn ingest_refused_content(&self) -> CorpusKitResult<BTreeMap<String, CorpusKitError>> {
        Ok(self
            .settle_blocked_content()?
            .into_iter()
            .filter_map(|(id, refusal)| refusal.map(|error| (id, error)))
            .collect())
    }

    /// Drop the blocked entries that no longer owe index work and return the ones that do, as
    /// (content id, refusal) pairs.
    fn settle_blocked_content(&self) -> CorpusKitResult<Vec<(String, Option<CorpusKitError>)>> {
        let entries: Vec<(String, ContentIndexJobKind, Option<CorpusKitError>)> = match self.blocked_content.lock() {
            Ok(blocked) => blocked
                .iter()
                .map(|(id, (kind, refusal))| (id.clone(), *kind, refusal.clone()))
                .collect(),
            Err(_) => {
                return Err(CorpusKitError::StoreUnavailable(
                    "blocked-content lock poisoned".into(),
                ))
            }
        };
        let mut owed: Vec<(String, Option<CorpusKitError>)> = Vec::new();
        let mut healed: Vec<String> = Vec::new();
        for (id, kind, refusal) in entries {
            let state = self.index_state.state(&id)?;
            let is_owed = match kind {
                ContentIndexJobKind::Upsert => match self.source.record(&id)? {
                    // The content is gone: nothing is owed for it.
                    None => false,
                    Some(record) => !matches!(
                        &state,
                        Some(s) if !s.is_removed()
                            && s.revision == record.revision
                            && s.digest == record.digest
                    ),
                },
                ContentIndexJobKind::Remove => {
                    matches!(&state, Some(s) if !s.is_removed())
                }
            };
            if is_owed {
                owed.push((id, refusal));
            } else {
                healed.push(id);
            }
        }
        if !healed.is_empty() {
            if let Ok(mut blocked) = self.blocked_content.lock() {
                for id in healed {
                    blocked.remove(&id);
                }
            }
        }
        Ok(owed)
    }
}
