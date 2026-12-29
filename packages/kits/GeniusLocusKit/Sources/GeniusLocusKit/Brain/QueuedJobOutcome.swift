import Foundation

/// What a recall-side enqueue did with its job on the per-estate queue
/// (`enqueueDreamingItem`, `enqueueRecallTraceJob`).
///
/// The recall reads only the trace job's outcome: `.failed` there is the
/// `recall.trace_write_failed` degraded stage. A dreaming item's outcome is
/// logged inside its enqueue and otherwise ignored.
enum QueuedJobOutcome: Equatable, Sendable {
    /// The job is on the queue.
    case queued
    /// Nothing qualified for a job (no surfaced hit, or fewer than two
    /// distinct drawer ids for a dreaming item): no job, no failure.
    case skipped
    /// A job was due and is not on the queue: the mount, the HLC stamp, the
    /// payload encoding or the send failed, or the estate closed meanwhile.
    case failed
}
