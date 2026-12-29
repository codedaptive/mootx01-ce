import CorpusKitTestSupport
import Testing

func withSharedLockRunLimit(
    _ limit: Duration,
    sourceLocation: SourceLocation = #_sourceLocation,
    _ body: @escaping @Sendable () async throws -> Void
) async throws {
    try await GlobalTestLock.shared.withSharedLock {
        try await withThrowingTaskGroup(of: Bool.self) { group in
            group.addTask {
                try await body()
                return true
            }
            group.addTask {
                try await Task.sleep(for: limit)
                return false
            }
            // cancelAll cancels the child that lost the race; after an in-time body that is the timer, whose
            // Task.sleep then throws CancellationError. Nothing calls next() again, and a throwing group whose
            // closure returns normally discards the errors of children it never observes (SE-0304), so an
            // in-time body does not throw.
            defer { group.cancelAll() }
            if try await group.next() == false {
                Issue.record("the test body ran past its \(limit) limit", sourceLocation: sourceLocation)
            }
        }
    }
}
