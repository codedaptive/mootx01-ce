// MARK: - Storage failures

/// A failed estate read, filing or withdrawal inside the memory runner. The
/// runner answers it as an `isError` result carrying `reply` and logs
/// `underlying` to stderr, so the reply names no storage detail.
struct MemoryToolStorageFailure: Error {
    let reply: String
    let underlying: any Error
}
