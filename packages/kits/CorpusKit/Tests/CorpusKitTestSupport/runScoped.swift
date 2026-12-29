import Dispatch

/// Run `work` on `queue` under the caller's scratch scope and resume the caller
/// with its result. Shared by `runBlockingTestWork` and `runCPUBoundTestWork`.
func runScoped<T: Sendable>(
    _ work: @escaping @Sendable () throws -> T, on queue: DispatchQueue
) async throws -> T {
    let scratch = TestScratch.scope
    return try await withCheckedThrowingContinuation { continuation in
        queue.async {
            continuation.resume(with: TestScratch.$scope.withValue(scratch) {
                Result(catching: work)
            })
        }
    }
}
