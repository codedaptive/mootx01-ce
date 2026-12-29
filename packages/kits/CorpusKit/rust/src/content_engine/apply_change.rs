// apply_change.rs: `CorpusContentEngine` `apply_change`, `process_job`, `preread_index_states` and the test-only read and commit counters.

use super::*;

impl CorpusContentEngine {
    /// Apply one change. The stale gate: an upsert whose (revision,
    /// digest) mismatches the CURRENT record returns `StaleRevision` and
    /// advances NOTHING.
    pub fn apply_change(
        &self,
        change: &CorpusContentChange,
        cursor: Option<&str>,
        now_millis: i64,
    ) -> CorpusKitResult<()> {
        Self::validate(change.id())?;
        match change {
            CorpusContentChange::Upsert {
                id,
                revision,
                digest,
            } => {
                let Some(record) = self.source.record(id)? else {
                    return Err(CorpusKitError::StaleRevision(format!(
                        "upsert for {id} rev {revision}: the ID no longer resolves — \
                         the remove change will clear it"
                    )));
                };
                if record.revision != *revision || record.digest != *digest {
                    return Err(CorpusKitError::StaleRevision(format!(
                        "upsert for {id} rev {revision} does not match the current record \
                         rev {} — stale job rejected without checkpoint advance",
                        record.revision
                    )));
                }
                self.index_record(&record, cursor, false, now_millis, SlotScope::All)?;
                // Post-ingest settle (direct path): the queue-idle guard makes
                // this a no-op when apply_change runs as a per-job drain entry
                // (the batch is in-flight) — see settle_young_basis_if_grown.
                self.settle_young_basis_if_grown(now_millis, true)?;
            }
            CorpusContentChange::Remove { id, .. } => {
                self.clear_derived_state(id, now_millis)?;
            }
        }
        if let Some(cursor) = cursor {
            self.advance_feed_cursor(cursor, now_millis)?;
        }
        Ok(())
    }

    /// Process one queue job payload — the drain-worker entry point.
    pub fn process_job(&self, job: &ContentIndexJob, now_millis: i64) -> CorpusKitResult<()> {
        match job.kind {
            ContentIndexJobKind::Upsert => {
                let Some(digest) = &job.digest else {
                    return Err(CorpusKitError::InvalidConfiguration(format!(
                        "upsert job for {} carries no digest",
                        job.content_id
                    )));
                };
                self.apply_change(
                    &CorpusContentChange::Upsert {
                        id: job.content_id.clone(),
                        revision: job.revision,
                        digest: digest.clone(),
                    },
                    job.cursor.as_deref(),
                    now_millis,
                )
            }
            ContentIndexJobKind::Remove => self.apply_change(
                &CorpusContentChange::Remove {
                    id: job.content_id.clone(),
                    revision: job.revision,
                },
                job.cursor.as_deref(),
                now_millis,
            ),
        }
    }

    /// Read the checkpoints of `ids` in one batched indexed read and park them
    /// on `parked`, recording an absent checkpoint as `None` so the per-record
    /// gate does not query for it either.
    pub(crate) fn preread_index_states(
        &self,
        parked: &mut DrainWrites,
        ids: &[String],
    ) -> CorpusKitResult<()> {
        let mut known = self.index_state.states_for(ids)?;
        for id in ids {
            parked.index_states.insert(id.clone(), known.remove(id));
        }
        Ok(())
    }

    /// Checkpoint-read statements the index-state store has issued (test seam:
    /// a drained batch reads its checkpoints in one batched statement).
    #[cfg(test)]
    pub(crate) fn index_state_read_statements(&self) -> u64 {
        self.index_state.state_read_statements()
    }

    /// Durable commits the keyword store has issued (test seam).
    #[cfg(test)]
    pub(crate) fn keyword_durable_commits(&self) -> u64 {
        self.inverted_index.durable_commit_count()
    }
}
