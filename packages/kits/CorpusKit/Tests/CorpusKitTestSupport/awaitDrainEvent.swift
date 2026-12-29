// The watchdog around a Corpus drain test's wait for a completion event, shared by the
// unit and integration drain suites.
import Foundation

/// Bound a missing completion event, not the interval between progress ticks.
public func awaitDrainEvent<T: Sendable>(
    _ operation: @escaping @Sendable () async throws -> T
) async throws -> T {
    try await withThrowingTaskGroup(of: T.self) { group in
        group.addTask { try await operation() }
        group.addTask {
            try await Task.sleep(for: .seconds(120))
            throw DrainEventWaitError.watchdogExpired
        }
        defer { group.cancelAll() }
        guard let result = try await group.next() else {
            throw DrainEventWaitError.eventStreamEnded
        }
        return result
    }
}
