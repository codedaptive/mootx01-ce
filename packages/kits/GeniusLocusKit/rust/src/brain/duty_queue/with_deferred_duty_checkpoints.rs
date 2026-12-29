// brain/duty_queue/with_deferred_duty_checkpoints.rs — runs a block with the
// estate and queue checkpoints deferred.

/// Run `block` with the checkpoints of the estate file and the queue file deferred to `wal_pages`
/// (`DUTY_CHECKPOINT_WAL_PAGES` in production; `Storage::with_deferred_checkpoints`). Covers every
/// connection a duty writes through: the estate storage carries LocusKit, the Corpus and its
/// shared VectorStore (one connection), and the duty queue and its checkpoint rows share the queue
/// storage. A bulk-write bracket opened inside (the retrain duty's re-embed) takes this bound. The
/// Corpus's BM25 postings are estate tables written through the estate storage, so the estate
/// bracket covers them. Brackets nest, so a span batch run inside a drain keeps the outer threshold. Other
/// connections keep reading both files throughout. The block always runs exactly once: if setting
/// a threshold fails, it runs without that bracket.
pub(crate) fn with_deferred_duty_checkpoints<T>(
    estate: Option<&dyn persistence_kit::Storage>,
    queue: Option<&queuekit::QueueCheckpointStore>,
    wal_pages: i64,
    block: impl FnOnce() -> T,
) -> T {
    let mut block = Some(block);
    let mut output = None;
    let mut in_estate = || {
        let Some(estate) = estate else { return block.take().map(|b| b()) };
        let mut inner = None;
        let _ = estate.with_deferred_checkpoints(wal_pages, &mut || {
            if let Some(b) = block.take() { inner = Some(b()); }
            Ok(())
        });
        inner.or_else(|| block.take().map(|b| b()))
    };
    if let Some(queue) = queue {
        if let Ok(result) = queue.with_deferred_checkpoints(wal_pages, &mut in_estate) { output = result; }
    }
    output.or_else(in_estate).expect("the duty block runs exactly once")
}
