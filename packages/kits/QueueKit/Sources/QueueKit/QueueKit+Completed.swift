// QueueKit+Completed.swift
//
// The completed-job listing and the done-job purge.

import Foundation

extension QueueKit {
    public func completed(
        streamID: StreamID? = nil
    ) async throws -> [Job] {
        try await backend.completed(streamID: streamID)
    }

    /// Remove at most `limit` done jobs of `stream` submitted before `cutoff`,
    /// oldest submit HLC first, so the host can bound retained receipts.
    /// Delegates to the mounted backend; pending and in-flight jobs stay.
    public func purgeCompleted(stream: StreamID, submittedBefore cutoff: Date, limit: Int) async throws -> Int {
        try await backend.purgeCompleted(stream: stream, submittedBefore: cutoff, limit: limit)
    }
}
