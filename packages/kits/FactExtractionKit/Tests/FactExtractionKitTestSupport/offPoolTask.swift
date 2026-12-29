import Foundation

/// Starts a task that prefers dedicated threads so a blocking actor hold does not occupy a
/// cooperative-pool thread. The task inherits the caller's Swift Testing task-local context.
public func offPoolTask(_ body: @escaping @Sendable () async -> Void) -> Task<Void, Never> {
    Task(executorPreference: offPoolExecutor) {
        await body()
    }
}
