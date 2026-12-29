import Foundation
import LocusKit

internal extension GeniusLocusKit {
    /// Put one recall's reward-trace rows on the estate's queue as a single
    /// `recall-trace` job (`RecallTraceJob`), before the recall replies.
    ///
    /// The rows are queued exactly as built; the background writer
    /// (`writeQueuedRecallTraces`) and the readers' drain
    /// (`drainRecallTraces`) move them into `recall_trace`. Unlike the dreaming
    /// item there is no two-distinct-ids guard: a one-row recall queues its job.
    ///
    /// - Parameters:
    ///   - items: The trace rows, in hit order, each stamped `recalledAt` = `now`.
    ///   - handle: The estate the recall ran against.
    ///   - now: The recall's instant; the job carries it as `recalled_at_millis`.
    /// - Returns: `.skipped` for no rows, `.queued` when the job was sent,
    ///   `.failed` when it was due and is not on the queue (logged).
    func enqueueRecallTraceJob(items: [RecallTraceItem], handle: EstateHandle, now: Date) async -> QueuedJobOutcome {
        guard !items.isEmpty else { return .skipped }
        if let forced = _testRecallTraceEnqueueError {
            _testRecallTraceEnqueueError = nil
            GLKLog.kit.error("RecallQueue: recall-trace enqueue failed: \(forced, privacy: .public)")
            return .failed
        }
        return await sendRecallQueueJob(
            stream: RecallTraceJob.streamID, payload: RecallTraceJob(items: items, recalledAt: now),
            handle: handle, now: now)
    }
}
