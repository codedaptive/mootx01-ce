import Foundation

/// Prefers dedicated threads for an async test body's synchronous stretches instead of holding
/// cooperative-pool threads. The caller's task and Swift Testing's task-local context survive
/// suspension, so expectations stay attributed to the running test.
public func offPool<T: Sendable>(_ body: @Sendable () async throws -> T) async throws -> T {
    try await withTaskExecutorPreference(offPoolExecutor) {
        try await body()
    }
}
