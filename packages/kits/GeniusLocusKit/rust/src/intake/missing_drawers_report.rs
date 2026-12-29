/// What `enqueue_missing_drawers` found and queued.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MissingDrawersReport {
    /// Jobs the passes queued. Lower than `missing` when a concurrent sweep or
    /// the encode worker covered drawers between the sweep and a pass.
    pub enqueued: usize,
    /// Size of the missing set the sweep found: drawers with content, no index
    /// state and no live encode job at sweep time.
    pub missing: usize,
}
