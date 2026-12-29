//! `run_reindex_missing_drawers`: the drawer pass of the reindex.
use crate::await_drain_retrying_timeout::await_drain_retrying_timeout;

use super::reindex_sweep_error::ReindexSweepError;
use super::reindex_windows::{REINDEX_STALL_WINDOW, SMALL_DELTA_DRAIN_WINDOW};
use super::wait_for_encode_idle::wait_for_encode_idle;

pub(super) fn run_reindex_missing_drawers(
    coord_arc: &std::sync::Arc<std::sync::Mutex<genius_locus_kit::coordinator::EstateCoordinator>>,
    handle: &genius_locus_kit::handle::EstateHandle,
    now: i64,
    retrain_tail: bool,
    first_enqueued: Option<std::sync::mpsc::Sender<()>>,
    drain_wait_budget: Option<std::time::Duration>,
) -> Result<usize, ReindexSweepError> {
    let (corpus, total, missing, indexed) = {
        let mut c = coord_arc
            .lock()
            .map_err(ReindexSweepError::lock_poisoned)?;
        let Some(corpus) = c.corpus_handle(handle) else {
            return c.enqueue_missing_drawers(handle, None, now).map(|report| report.enqueued).map_err(ReindexSweepError::from_verb);
        };
        let indexed = corpus
            .indexed_source_ids()
            .map_err(|e| ReindexSweepError::Failed(format!("reindex: indexed_source_ids failed: {e:?}")))?
            .len();
        let report = c
            .enqueue_missing_drawers(handle, None, now)
            .map_err(ReindexSweepError::from_verb)?;
        (corpus, report.enqueued, report.missing, indexed)
    };
    // A rival may queue the missing drawers after this sweep counted them; the
    // reindex still owes its tail and marker for what the sweep found (rows =
    // what it enqueued, which may be 0).
    if missing == 0 {
        eprintln!("[reindex] nothing to index — reindex tail skipped");
        return Ok(0);
    }
    if let Some(sender) = first_enqueued.as_ref() { let _ = sender.send(()); }
    wait_for_encode_idle(&corpus, REINDEX_STALL_WINDOW);
    let small_delta = genius_locus_kit::coordinator::EstateCoordinator::is_small_reindex_delta(missing, indexed);
    if small_delta {
        // Small delta: the encode drain embeds each enqueued chunk through the
        // LIVE basis. Await the barrier — it publishes the resident vector
        // index, the searchability contract — in waits with a 30 s
        // no-progress window, retrying each wait that ends in a drain timeout
        // (a long reindex can hold the drain's gate, CORPUSKIT_SPEC B-31; the
        // retry rule is § 6) until the queue drains or the estate closes; a
        // `Some` budget ends the retry with the last drain timeout once
        // spent; and skip the full retrain. New vocabulary enters the basis
        // at the next large import, explicit `moot_reindex`, or maintenance.
        let corpus_for_publish = {
            let c = coord_arc
                .lock()
                .map_err(ReindexSweepError::lock_poisoned)?;
            c.corpus_handle(handle)
        };
        if let Some(corpus) = corpus_for_publish {
            let start = std::time::Instant::now();
            await_drain_retrying_timeout(
                SMALL_DELTA_DRAIN_WINDOW,
                drain_wait_budget,
                || start.elapsed(),
                |window| corpus.await_ingest_drain_within(window),
                |e| eprintln!("[reindex] small-delta drain wait timed out ({e:?}); waiting again"),
            )
            .map_err(|e| ReindexSweepError::Failed(format!("small-delta ingest barrier failed: {e:?}")))?;
        }
        eprintln!(
            "[reindex] small delta ({total} drawers) embedded via the live basis — full retrain skipped (moot_reindex retrains on demand)"
        );
    } else if !retrain_tail {
        // An import tail: the basis is left to whoever asks (the resident's
        // queued retrain-basis duty, `mootx01 drain`, or `moot_reindex`).
        eprintln!(
            "[reindex] large delta ({total} drawers) encoded — basis retrain left to the caller (drain or moot_reindex)"
        );
    } else {
        let corpus_for_retrain = {
            let c = coord_arc
                .lock()
                .map_err(ReindexSweepError::lock_poisoned)?;
            c.corpus_handle(handle)
        };
        if let Some(corpus) = corpus_for_retrain {
            corpus
                .reindex(now)
                .map_err(|e| ReindexSweepError::Failed(format!("corpus basis retrain failed: {e:?}")))?;
            // Reclaim superseded vector generations immediately after the shadow
            // swap so pending-reclaim rows are cleared within the same user-
            // visible operation rather than deferred to the weekly REM-BETA cycle
            //
            // `corpus.reindex` calls publish_shadow_generation, which atomically
            // flips the serving generation and marks the old one 'pending-reclaim'.
            // Nothing else clears that state until the next REM-BETA run — which
            // can be up to 7 days away. Running reclaim here closes the window.
            //
            // Non-fatal: a reclaim failure leaves the rows for the next BETA pass.
            // The rows are invisible to all queries; correctness is unaffected.
            let vs_opt = {
                let c = coord_arc
                    .lock()
                    .map_err(ReindexSweepError::lock_poisoned)?;
                c.vector_store_for(handle)
            };
            if let Some(vs) = vs_opt {
                match vs.reclaim_superseded_generations(None) {
                    Ok(summary) => {
                        let total_reclaimed: usize = summary.values().sum();
                        if total_reclaimed > 0 {
                            eprintln!("[reindex] reclaimed {total_reclaimed} superseded vector row(s) across {} model(s)", summary.len());
                        }
                    }
                    Err(e) => {
                        eprintln!("[reindex] reclaim_superseded_generations non-fatal: {e:?}");
                    }
                }
            }
        }
    }
    // Brief re-lock for the deferred Merkle full-tree rollup, once, after the passes.
    {
        let mut c = coord_arc
            .lock()
            .map_err(ReindexSweepError::lock_poisoned)?;
        c.rollup_after_reindex(handle, now)
            .map_err(ReindexSweepError::from_verb)?;

        // Reindex-completion marker: the CYCLE tier-3 boundary, the chokepoint
        // every Rust reindex driver flows through. Estate-anchored like the
        // dream brackets; flag-gated with the encode-marker facility;
        // best-effort but logged.
        if c.encode_markers_on() {
            let session = format!("reindex-{now}-{total}");
            if let Err(e) = c.append_reindex_complete_marker(handle, total, &session, now) {
                eprintln!("[glk] reindexComplete marker failed: {e:?}");
            }
        }
    }
    Ok(total)
}
