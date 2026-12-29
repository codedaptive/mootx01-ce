// OlderThanPurgeFault: the error a scripted older-than purge query or delete throws, for CloudKitOlderThanPurgeAtomicityTests.

/// The error a scripted purge query or delete throws. It is the test's own
/// error, so a test can tell the injected fault from any other failure.
struct OlderThanPurgeFault: Error, Equatable, Sendable {
    enum Operation: Sendable { case query, delete }
    let operation: Operation
}
