import Foundation

/// A long synchronous test body must not hold a cooperative-pool thread the rest of the suite needs.
/// Its job runs on its own thread in the same task, so Swift Testing's task-local context survives
/// and expectations stay attributed to the running test.
public func offPool<T: Sendable>(_ body: @escaping @Sendable () throws -> T) async throws -> T {
    try await withTaskExecutorPreference(offPoolExecutor) {
        try body()
    }
}
