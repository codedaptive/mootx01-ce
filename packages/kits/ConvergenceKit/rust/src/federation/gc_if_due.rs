use super::*;

/// Run tombstone GC if the 24 h interval has elapsed since the last sweep.
///
/// Reads the last-GC timestamp from the GC sentinel row in `_fed_sync_meta`,
/// checks the `TOMBSTONE_GC_INTERVAL_MS` interval, runs `tombstone_compact`
/// if due, and updates the sentinel. A sentinel that cannot be read is
/// returned as an error and nothing is compacted. Errors inside the sweep are
/// ignored: a failed query or delete compacts less in that sweep, and the
/// sentinel is still written, so the next sweep waits a full interval. A
/// failed sentinel write leaves the old timestamp, so the next pull retries.
///
/// `now_ms` is injectable for testing; production callers pass `now_millis()`.
pub(super) fn gc_if_due(row_store: &Arc<dyn RowStore>, now_ms: i64) -> SyncResult<()> {
    let last_gc_ms = read_gc_sentinel_ms(row_store)?;
    if (now_ms - last_gc_ms) < TOMBSTONE_GC_INTERVAL_MS {
        return Ok(());
    }
    tombstone_compact(row_store, now_ms);
    write_gc_sentinel_ms(row_store, now_ms);
    Ok(())
}
