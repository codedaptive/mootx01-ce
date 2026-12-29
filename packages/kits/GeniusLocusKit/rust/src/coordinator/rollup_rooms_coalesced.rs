//! `rollup_rooms_coalesced`: The encode rider's room rollup, coalesced across a burst of drain
//! batches: a batch adds its containers (each with its latest `filed_at`; the latest batch's value
//! wins) to the pending set, and the batch that leaves nothing pending on the encode stream rolls
//! them all up, each room and wing once.

pub(crate) const ROOM_ROLLUP_PENDING_META_KEY: &str = "merkle_rollup_pending";

/// The encode rider's room rollup, coalesced across a burst of drain batches: a batch adds its
/// containers (each with its latest `filed_at`; the latest batch's value wins) to the pending set,
/// and the batch that leaves nothing pending on the encode stream rolls them all up, each room and
/// wing once. A room root hashes every live drawer in the room, so rolling a growing room up after
/// every batch cost the room's size per batch, quadratic over an import. The roots are the full
/// recompute's; only the time they land moves, to the burst's last batch, still inside
/// drain-completion accounting. A failed rollup stays pending for the next batch; a failed
/// containers read is logged and adds nothing to pending.
pub(crate) fn rollup_rooms_coalesced(
    estate: &locus_kit::estate::Estate,
    drawer_ids: &[String],
    corpus: &corpus_kit::CorpusContentEngine,
    watch: &super::RoomRollupWatch,
) {
    let batch = match estate.rollup_containers_for_drawers(drawer_ids) {
        Ok(batch) => batch,
        Err(error) => {
            eprintln!("[glk] room rollup containers read failed: {error:?}");
            return;
        }
    };
    let mut guard = watch.pending.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let was_pending = guard.is_some();
    let mut containers = guard.take().unwrap_or_default();
    containers.extend(batch);
    if matches!(corpus.ingest_queue_depth(), Ok((queued, _)) if queued > 0) {
        if !was_pending { let _ = estate.set_meta(ROOM_ROLLUP_PENDING_META_KEY, "1"); }
        *guard = Some(containers);
        return;
    }
    match estate.rollup_containers(&containers) {
        Ok(()) => {
            watch.rollups_landed.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            if was_pending && !watch.root_rebuild_owed.load(std::sync::atomic::Ordering::SeqCst) {
                let _ = estate.set_meta(ROOM_ROLLUP_PENDING_META_KEY, "0");
            }
        }
        Err(error) => {
            eprintln!("[glk] coalesced room rollup failed: {error:?}");
            *guard = Some(containers);
        }
    }
}
