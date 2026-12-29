// index_content.rs: `CorpusContentEngine` `index_content`, the structural index entries, the batch phase timings and `set_reembed_chunk_size`.

use super::*;

impl CorpusContentEngine {
    /// Index (or re-index) the CURRENT record for `id`. Returns true when
    /// live content was indexed; false when the ID no longer resolves
    /// (derived state cleared).
    pub fn index_content(&self, id: &str, now_millis: i64) -> CorpusKitResult<bool> {
        Self::validate(id)?;
        match self.source.record(id)? {
            Some(record) => {
                self.index_record(&record, None, false, now_millis, SlotScope::All)?;
                // Post-ingest settle (direct path): only when the queue is
                // fully idle — see settle_young_basis_if_grown.
                self.settle_young_basis_if_grown(now_millis, true)?;
                Ok(true)
            }
            None => {
                self.clear_derived_state(id, now_millis)?;
                Ok(false)
            }
        }
    }

    /// STRUCTURAL index for the migration's rebuild phase: BM25 postings,
    /// checkpoint, and STATELESS-slot vectors + coverage only. Trainable
    /// slots are deferred to `train_trainable_slots` + the coverage
    /// backfill so the rebuild never triggers training and never
    /// double-writes.
    pub fn index_content_structural(&self, id: &str, now_millis: i64) -> CorpusKitResult<bool> {
        Self::validate(id)?;
        match self.source.record(id)? {
            Some(record) => {
                self.index_record(&record, None, false, now_millis, SlotScope::StatelessOnly)?;
                Ok(true)
            }
            None => {
                self.clear_derived_state(id, now_millis)?;
                Ok(false)
            }
        }
    }

    /// Migration rebuild kernel: resolve a bounded batch, run pure
    /// tokenization/stateless embedding on the proven bounded worker shape,
    /// then publish every durable row through one deterministic serial writer.
    /// Checkpoints advance only after the batch's BM25, vectors, and coverage
    /// are durable. Provider math is the same `embed_pair` call used by normal
    /// ingestion; only scheduling changes.
    pub fn index_content_structural_batch(
        &self,
        ids: &[String],
        now_millis: i64,
    ) -> CorpusKitResult<usize> {
        if ids.is_empty() {
            return Ok(0);
        }
        if self.configuration.mode() != CorpusOperatingMode::Attached
            || !matches!(
                self.configuration.index_unit(),
                CorpusIndexUnitPolicy::WholeContent
            )
        {
            return Err(CorpusKitError::InvalidConfiguration(
                "structural batch rebuild is available only to attached whole-content engines"
                    .into(),
            ));
        }
        self.index_whole_content_batch(ids, now_millis, SlotScope::StatelessOnly, false, None)
    }

    /// Cumulative (embed, write) time of whole-content batches: the parallel
    /// embed phase, then BM25 + vector + coverage + checkpoint writes. The
    /// re-embed bench differences two readings to split a pass.
    pub fn batch_phase_timings(&self) -> (std::time::Duration, std::time::Duration) {
        (
            std::time::Duration::from_nanos(self.batch_embed_nanos.load(Ordering::Relaxed)),
            std::time::Duration::from_nanos(self.batch_write_nanos.load(Ordering::Relaxed)),
        )
    }

    /// Override the re-embed chunk size (records embedded at once). Test seam:
    /// tests shrink it to exercise chunk boundaries on a small estate;
    /// production keeps `DEFAULT_REEMBED_CHUNK_SIZE`.
    pub fn set_reembed_chunk_size(&self, size: usize) {
        self.reembed_chunk_size.store(size.max(1), Ordering::Relaxed);
    }
}
