// intake/collect_reindex_jobs.rs — snapshots capped change references for active
// drawers missing from the corpus.
use std::sync::Arc;

use corpus_kit::{content_digest, ContentIndexJob, ContentIndexJobKind, CorpusContentEngine};

use super::verb_fail::verb_fail;
use crate::coordinator::{EstateCoordinator, VerbDispatchError};
use crate::handle::EstateHandle;

impl EstateCoordinator {
    /// Snapshot change references for active, nonempty drawers not yet present
    /// in the estate's Corpus (BM25/vector index), including row-only captures.
    /// Already-indexed and tombstoned drawers are skipped.
    ///
    /// Returns the Corpus handle plus `(ContentIndexJob, write_instant_millis)`
    /// tuples, or `None` when no Corpus is registered (e.g. a LocusOnly estate).
    /// `write_instant_millis` is the enqueue write instant in epoch milliseconds
    /// for every job's queue stamp. The drain resolves each drawer's filed date
    /// through the source record for vector filing, separately from this instant.
    ///
    /// The caller enqueues the jobs on the Corpus's own queue. Only tests call
    /// it (`encode_intake_parity`, the `reindex_max_jobs` seam test); the
    /// reindex and import paths use the uncapped `sweep_reindex_missing`.
    ///
    /// **Cap:** at most `reindex_max_jobs` jobs are collected per call
    /// (`REINDEX_MAX_JOBS`, 10,000, unless a test lowered it).
    /// When truncation occurs, a warning is logged with the total missing count.
    /// Callers that need to reindex more repeat the call after indexing each
    /// batch, so already-indexed drawers are skipped without an unbounded burst.
    pub fn collect_reindex_jobs(
        &mut self,
        handle: &EstateHandle,
        write_instant_millis: i64,
    ) -> Result<Option<(Arc<CorpusContentEngine>, Vec<(ContentIndexJob, i64)>)>, VerbDispatchError> {
        // Guard: only estates with a registered Corpus have a BM25/vector lane.
        let corpus = match self.corpus_for(handle) {
            Some(c) => c,
            None => return Ok(None),
        };

        // Snapshot which drawer IDs are already indexed so we enqueue only the
        // missing subset. indexed_source_ids() is a full-table scan on the chunks
        // table — acceptable for a maintenance/admin path, not a hot path.
        let indexed_ids = corpus
            .indexed_source_ids()
            .map_err(|e| verb_fail("collectReindexJobs", format!("collect_reindex_jobs: indexed_source_ids failed: {e}")))?;

        // Read all drawers (including tombstoned) so we can filter active ones.
        let all_drawers = self.all_drawers(handle)?;

        let mut jobs: Vec<(ContentIndexJob, i64)> = Vec::new();
        for drawer in all_drawers {
            // Skip tombstoned (intentionally removed) and empty-content drawers.
            if drawer.tombstoned_at.is_some() || drawer.content.is_empty() {
                continue;
            }
            // Hint drawers (AI_Charter_Hint room) are normal drawers — they
            // encode like any other content. Skip drawers already in the Corpus
            // (idempotent).
            if indexed_ids.contains(&drawer.id) {
                continue;
            }
            // The job is a Drawer CHANGE REFERENCE —
            // id/revision/digest — never the text. The drain worker resolves
            // CURRENT content by ID through the LocusKit-backed adapter at
            // work time. G4: content_id = drawer.id so BM25/vector hits
            // hydrate back to the Drawer row. The tuple's instant stamps the
            // enqueue write; the adapter supplies the filed date at drain time.
            jobs.push((
                ContentIndexJob {
                    kind: ContentIndexJobKind::Upsert,
                    content_id: drawer.id,
                    revision: 1,
                    digest: Some(content_digest(&drawer.content)),
                    cursor: None,
                },
                write_instant_millis,
            ));
        }

        // Cap the collected jobs to this coordinator's reindex_max_jobs to
        // prevent a single large estate from flooding the encode queue and
        // starving live captures. Log a warning when truncation occurs so the
        // HTTP handler knows to surface a "call again" advisory to the caller.
        // NOTE: reindex_max_jobs is the total ceiling; enqueue_change_batch's
        // internal chunk size is a separate per-fsync unit, NOT this cap.
        let max_jobs = self.reindex_max_jobs();
        let total_missing = jobs.len();
        if total_missing > max_jobs {
            eprintln!(
                "[GLK/reindexMissing] WARNING: truncated to reindex_max_jobs={}; {} unindexed drawers remain — repeat call to continue backfill for estate {:?}",
                max_jobs,
                total_missing,
                handle.estate_uuid,
            );
            jobs.truncate(max_jobs);
        }

        Ok(Some((corpus, jobs)))
    }
}
