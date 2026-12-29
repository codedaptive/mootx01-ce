// content_backfill_fault_hook.rs: `ContentBackfillFaultHook`, the backfill crash-boundary test hook.

/// Backfill crash-boundary test hook: (phase, batch_index) where phase is
/// "afterVectors" or "afterCoverage"; an Err aborts the backfill there.
pub type ContentBackfillFaultHook = Box<dyn Fn(&str, usize) -> Result<(), String> + Send + Sync>;
