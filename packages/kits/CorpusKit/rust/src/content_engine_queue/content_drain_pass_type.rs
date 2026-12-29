// content_drain_pass_type.rs: `ContentDrainPass`, what one drain pass did. Named
// `_type` because `content_drain_pass.rs` holds the `content_drain_pass` function.

/// What one drain pass did, for the worker's pacing.
#[derive(Debug)]
pub(crate) struct ContentDrainPass {
    /// Jobs claimed from the queue this pass.
    pub(crate) claimed: usize,
    /// Of those, jobs returned to the pending frontier because the store was
    /// busy. Neither indexed nor replied; the next pass claims them again.
    pub(crate) deferred_busy: usize,
    pub(crate) settle_skipped_at: Option<i64>,
}
