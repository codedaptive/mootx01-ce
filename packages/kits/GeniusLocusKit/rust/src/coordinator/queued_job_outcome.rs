//! `QueuedJobOutcome`: what one enqueue onto the per-estate queue did.

/// What one enqueue onto the per-estate queue did.
///
/// `Queued`: the job is on its stream. `Skipped`: nothing qualified, so no job
/// was sent. `Failed`: a job qualified and was not sent; the enqueue logged why.
/// Twin of Swift `QueuedJobOutcome`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueuedJobOutcome {
    /// The job is on its stream.
    Queued,
    /// Nothing qualified; no job was sent.
    Skipped,
    /// A job qualified and was not sent.
    Failed,
}
