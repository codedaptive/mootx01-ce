// intake/sweep_reindex_missing.rs — the uncapped missing-job sweep, scoped or over
// every active drawer, that `plan_missing_drawers` and AriaMcpKit's reindex
// driver slice into passes. Over 150 lines: the sweep is one method that cannot
// be cut without a logic edit.
use std::sync::Arc;

use corpus_kit::{content_digest, ContentIndexJob, ContentIndexJobKind, CorpusContentEngine};
use locus_kit::drawer::Drawer;

use super::verb_fail::verb_fail;
use crate::coordinator::{EstateCoordinator, VerbDispatchError};
use crate::handle::EstateHandle;

impl EstateCoordinator {
    /// With `among: None`, walks active drawers once in bounded pages via
    /// `active_drawers_after`; with `Some`, looks up only the supplied IDs.
    /// Returns the complete missing-job list for that scope
    /// (uncapped, unlike `collect_reindex_jobs`, whose single-collect
    /// contract truncates at `reindex_max_jobs` and is exercised by
    /// `encode_intake_parity/reindex_cap.rs`).
    ///
    /// This determination runs once per invocation: `plan_missing_drawers`
    /// slices the returned list into `reindex_max_jobs()`-sized passes and
    /// AriaMcpKit's `run_reindex_missing_drawers` into `REINDEX_MAX_JOBS`-sized
    /// passes, so a large backfill does not rescan the table on every pass.
    ///
    /// A drawer is returned only when it has content, has no index state, and
    /// has no pending or claimed job on the encode stream
    /// (`live_encode_content_ids`): a drawer a live job already covers is not
    /// queued a second time. `among`, when given, limits the sweep to those
    /// drawer IDs (an import call passes the IDs it wrote or found present, so
    /// it never queues drawers that belong to another call) and looks them up
    /// directly: drawer rows by ID and index state by ID in chunked indexed
    /// reads, so the cost is the size of `among` and never the size of the
    /// estate. `None` walks every active drawer in the estate in bounded pages.
    ///
    /// Every job is paired with `write_instant_millis`, the enqueue write
    /// instant in epoch milliseconds used for its queue stamp. The drain
    /// resolves each drawer's filed date from the source record for vector filing.
    ///
    /// Returns `(corpus, jobs, indexed_count, scanned)` — `indexed_count` is
    /// the number of live indexed sources in the corpus, needed by the
    /// caller's `is_small_reindex_delta` classification; `scanned` is the
    /// number of drawer rows the sweep read.
    ///
    /// A handle not in the registry (closed, never opened, or mid-close with
    /// its Corpus still registered) returns `EstateNotOpen` before anything
    /// else; an open estate with no Corpus registered returns `None`.
    pub fn sweep_reindex_missing(
        &self,
        handle: &EstateHandle,
        among: Option<&std::collections::HashSet<String>>,
        write_instant_millis: i64,
    ) -> Result<Option<(Arc<CorpusContentEngine>, Vec<(ContentIndexJob, i64)>, usize, usize)>, VerbDispatchError> {
        // Registry first (spec B-2): `close` drops the Corpus after the
        // registry entry, so the Corpus lookup cannot stand in for it.
        // `estate_for` reads the registry alone, with no quiesce gate.
        if self.estate_for(handle).is_err() {
            return Err(VerbDispatchError::EstateNotOpen { estate_uuid: handle.estate_uuid });
        }
        let corpus = match self.corpus_for(handle) {
            Some(c) => c,
            None => return Ok(None),
        };

        // Drawers a pending or claimed job already covers: read once per sweep
        // (the job payload carries the drawer ID, so this decodes the live
        // frontier) and subtracted below so no drawer is queued twice.
        let live_ids = corpus.live_encode_content_ids().map_err(|e| {
            verb_fail("sweepReindexMissing", format!(
                "sweep_reindex_missing: live_encode_content_ids failed: {e}"
            ))
        })?;
        let mut already_queued = 0usize;
        let mut scanned = 0usize;
        let mut jobs: Vec<(ContentIndexJob, i64)> = Vec::new();

        // Judges one batch of active drawers against `indexed` (which must
        // cover every drawer in the batch) and the live frontier.
        let mut collect = |batch: Vec<Drawer>, indexed: &std::collections::HashSet<String>| {
            for drawer in batch {
                // Skip empty-content drawers (nothing to encode).
                if drawer.content.is_empty() {
                    continue;
                }
                // Skip drawers already in the Corpus (idempotent).
                if indexed.contains(&drawer.id) {
                    continue;
                }
                // Skip drawers a live job already covers.
                if live_ids.contains(&drawer.id) {
                    already_queued += 1;
                    continue;
                }
                // Change reference only (id/revision/digest): the drain resolves
                // current content by ID. G4: content_id = drawer.id so BM25/vector
                // hits hydrate back to the Drawer row. The tuple's instant stamps
                // the enqueue write, independently of the record's filed date.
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
        };

        // Rows per read: bounds how many full (content-hydrated) Drawer rows
        // any single storage-tier query materializes. Independent of
        // the per-pass limit (`REINDEX_MAX_JOBS` by default), which bounds how many jobs the CALLER enqueues per
        // pass.
        const SCAN_PAGE_SIZE: usize = 2_000;

        let indexed_count = if let Some(among) = among {
            // Scoped: look the given IDs up directly, drawer rows by ID and
            // index state by ID, both in chunked indexed reads, so the cost is
            // the size of `among` and never the size of the estate. Sorted so
            // the jobs follow the same id order as the unscoped walk.
            let mut ids: Vec<&String> = among.iter().collect();
            ids.sort();
            for slice in ids.chunks(SCAN_PAGE_SIZE) {
                let id_refs: Vec<&str> = slice.iter().map(|id| id.as_str()).collect();
                // `get_drawers` returns tombstoned rows; the unscoped walk
                // never sees them, so drop them here.
                let mut batch: Vec<Drawer> = self
                    .get_drawers(handle, &id_refs)?
                    .into_iter()
                    .filter(|d| d.tombstoned_at.is_none())
                    .collect();
                batch.sort_by(|a, b| a.id.cmp(&b.id));
                scanned += batch.len();
                let batch_ids: std::collections::HashSet<String> =
                    batch.iter().map(|d| d.id.clone()).collect();
                let indexed = corpus.indexed_source_ids_among(&batch_ids).map_err(|e| {
                    verb_fail("sweepReindexMissing", format!(
                        "sweep_reindex_missing: indexed_source_ids_among failed: {e}"
                    ))
                })?;
                collect(batch, &indexed);
            }
            corpus.count().map_err(|e| {
                verb_fail("sweepReindexMissing", format!("sweep_reindex_missing: count failed: {e}"))
            })?
        } else {
            // Unscoped: one indexed-IDs snapshot, not re-fetched per page: the
            // missing set is determined once, up front, against it.
            let indexed_ids = corpus.indexed_source_ids().map_err(|e| {
                verb_fail("sweepReindexMissing", format!(
                    "sweep_reindex_missing: indexed_source_ids failed: {e}"
                ))
            })?;
            let mut cursor: Option<String> = None;
            loop {
                // active_drawers_after already excludes tombstoned rows.
                let page = self.active_drawers_after(handle, cursor.as_deref(), SCAN_PAGE_SIZE)?;
                if page.is_empty() {
                    break;
                }
                let page_len = page.len();
                cursor = page.last().map(|d| d.id.clone());
                scanned += page_len;
                collect(page, &indexed_ids);
                if page_len < SCAN_PAGE_SIZE {
                    break; // partial page: table exhausted
                }
            }
            indexed_ids.len()
        };

        if already_queued > 0 {
            eprintln!(
                "[GLK/sweep_reindex_missing] {already_queued} unindexed drawer(s) skipped: a live encode job already covers them"
            );
        }
        Ok(Some((corpus, jobs, indexed_count, scanned)))
    }
}
