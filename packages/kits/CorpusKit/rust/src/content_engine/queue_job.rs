// queue_job.rs: `CorpusContentEngine` `flush_drain_writes` and `prepare_queue_job`, the drain batch's preparation and its parked writes.

use super::*;

impl CorpusContentEngine {
    /// Write everything a drain batch parked, as one keyword transaction
    /// followed by one vector call and one coverage call. Returns the content
    /// IDs whose keyword postings failed: those records were left out of the
    /// keyword transaction (`InvertedIndexStore::index_batch`), the others
    /// committed together, and the failed records' vector and coverage rows
    /// are withheld so nothing
    /// claims coverage for a record the keyword index lacks. The parked
    /// writes are consumed either way.
    pub(crate) fn flush_drain_writes(
        &self,
        parked: &mut DrainWrites,
        now_millis: i64,
    ) -> CorpusKitResult<Vec<String>> {
        let keywords = std::mem::take(&mut parked.keywords);
        let mut rows = std::mem::take(&mut parked.rows);
        let mut covered = std::mem::take(&mut parked.covered);
        let mut failed: Vec<String> = Vec::new();
        if !keywords.is_empty() {
            let items: Vec<(&str, &[String])> = keywords
                .iter()
                .map(|(_, key, tokens)| (key.as_str(), tokens.as_slice()))
                .collect();
            let failed_keys = self
                .inverted_index
                .index_batch(&items)
                .map_err(|e| CorpusKitError::StoreUnavailable(format!("{e:?}")))?;
            for (content_id, key, _) in &keywords {
                if failed_keys.contains(key) && !failed.contains(content_id) {
                    eprintln!("CorpusKit: keyword index failed for {content_id}");
                    failed.push(content_id.clone());
                }
            }
        }
        if !failed.is_empty() {
            rows.retain(|row| !failed.contains(&row.item_id));
            covered.retain(|(content_id, _, _)| !failed.contains(content_id));
        }
        if !rows.is_empty() {
            self.vector_store
                .add_payloads(&rows)
                .map_err(|e| CorpusKitError::StoreUnavailable(format!("{e:?}")))?;
        }
        self.coverage_store.mark_covered(&covered, now_millis)?;
        Ok(failed)
    }

    /// Queue-only preparation seam. Derived vectors and coverage are written
    /// in their normal order, while the final content/cursor checkpoints are
    /// returned for an atomic batch commit with maintained provider counts.
    pub(crate) fn prepare_queue_job(
        &self,
        job: &ContentIndexJob,
        now_millis: i64,
        content_already_prepared: bool,
        prefetched_record: Option<CorpusContentRecord>,
        deferred: Option<&mut DrainWrites>,
    ) -> CorpusKitResult<(Vec<CorpusIndexState>, Option<(String, i64, String, String)>)> {
        if self.counts_reload_required.load(Ordering::Acquire) {
            self.reload_counts_from_storage()?;
            self.counts_reload_required.store(false, Ordering::Release);
        }
        Self::validate(&job.content_id)?;
        let mut checkpoints = Vec::with_capacity(2);
        let mut counts_update = None;
        match job.kind {
            ContentIndexJobKind::Upsert => {
                let Some(digest) = &job.digest else {
                    return Err(CorpusKitError::InvalidConfiguration(format!(
                        "upsert job for {} carries no digest",
                        job.content_id
                    )));
                };
                // Use the batch-prefetched record when provided; fall back to a
                // single source read only when called without pre-fetch context.
                let record_opt = match prefetched_record {
                    Some(r) => Some(r),
                    None => self.source.record(&job.content_id)?,
                };
                let Some(record) = record_opt else {
                    return Err(CorpusKitError::StaleRevision(format!(
                        "upsert for {} rev {}: the ID no longer resolves — the remove change will clear it",
                        job.content_id, job.revision
                    )));
                };
                if record.revision != job.revision || record.digest != *digest {
                    return Err(CorpusKitError::StaleRevision(format!(
                        "upsert for {} rev {} does not match the current record rev {} — stale job rejected without checkpoint advance",
                        job.content_id, job.revision, record.revision
                    )));
                }
                if !content_already_prepared {
                    if let Some(checkpoint) = self.prepare_index_record(
                        &record,
                        job.cursor.as_deref(),
                        false,
                        now_millis,
                        SlotScope::All,
                        deferred,
                        None,
                        false,
                    )? {
                        // Every newly prepared revision reaches the durable-
                        // reference admission authority at batch close. It
                        // distinguishes a new identity, an idempotent replay,
                        // and a changed digest whose novel vocabulary advances
                        // the governor anchor without incrementing documents.
                        counts_update = Some((
                            record.id.clone(),
                            record.revision,
                            record.digest.clone(),
                            record.text.clone(),
                        ));
                        checkpoints.push(checkpoint);
                    }
                }
            }
            ContentIndexJobKind::Remove => {
                // The remove rewrites this content's checkpoint, so any
                // pre-read state for it is stale from here on.
                if let Some(parked) = deferred {
                    parked.index_states.remove(&job.content_id);
                }
                self.clear_derived_state(&job.content_id, now_millis)?;
            }
        }
        if let Some(cursor) = &job.cursor {
            // Feed-cursor sentinel carries a zero bitmap: no lifecycle bits, no coverage,
            // no generation.
            checkpoints.push(CorpusIndexState {
                content_id: FEED_CURSOR_ROW_ID.to_string(),
                revision: 0,
                digest: String::new(),
                index_version: CONTENT_ENGINE_INDEX_VERSION,
                applied_cursor: Some(cursor.clone()),
                updated_at_millis: now_millis,
                operational_bitmap: 0,
            });
        }
        Ok((checkpoints, counts_update))
    }
}
