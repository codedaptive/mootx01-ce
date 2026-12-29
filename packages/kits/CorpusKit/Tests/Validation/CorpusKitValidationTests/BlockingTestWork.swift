import Dispatch

/// The queue for the OSLog store read: it blocks its thread, so it runs here
/// rather than on Swift's cooperative pool, where a blocked thread holds one of
/// the pool's few threads from every other task.
private let blockingTestWorkQueue = DispatchQueue(
    label: "corpuskit.validation-tests.blocking-io", qos: .default, attributes: .concurrent)

/// Runs blocking `work` on the blocking queue and resumes with its result.
func runBlockingTestWork<T: Sendable>(_ work: @escaping @Sendable () throws -> T) async throws -> T {
    try await withCheckedThrowingContinuation { continuation in
        blockingTestWorkQueue.async { continuation.resume(with: Result { try work() }) }
    }
}
