import Foundation
import QueueKit

internal extension GeniusLocusKit {
    /// The pending job count on `handle`'s `recall-trace` stream; 0 when
    /// the queue is not mounted or the count cannot be read (logged).
    ///
    /// - Parameter handle: The estate whose queue to count.
    func pendingRecallTraceJobs(_ handle: EstateHandle) async -> Int {
        guard let queue = dreamingQueues[handle] else { return 0 }
        do {
            return try await queue.pendingCount(stream: StreamID(rawValue: RecallTraceJob.streamID))
        } catch {
            GLKLog.kit.error(
                "RecallTraceWriter: pending count failed (estate \(handle.estateUUID, privacy: .public)): \(error, privacy: .public)")
            return 0
        }
    }
}
