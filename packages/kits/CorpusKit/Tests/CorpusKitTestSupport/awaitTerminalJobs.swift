// The wait for a count of finished jobs on one queue stream, shared by the unit and
// integration drain suites.
import Foundation
import PersistenceKit
import QueueKit

/// Terminal row notifications are delivered after commit on SQLite and InMemory.
/// Count distinct jobs so at-least-once delivery cannot complete a batch early.
public func awaitTerminalJobs(
    _ events: AsyncStream<TableChange>, count: Int = 1,
    stream: StreamID
) async throws {
    try await awaitDrainEvent {
        var completed = Set<String>()
        for await event in events {
            guard event.values?["status"] == .text("done"),
                  event.values?["stream_id"] == .text(stream.rawValue),
                  case let .text(id)? = event.values?["id"] else { continue }
            completed.insert(id)
            if completed.count >= count { return }
        }
        try Task.checkCancellation()
        throw DrainEventWaitError.eventStreamEnded
    }
}
