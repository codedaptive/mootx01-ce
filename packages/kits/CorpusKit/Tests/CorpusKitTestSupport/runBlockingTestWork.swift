import Dispatch

/// The queue for short blocking fixture I/O: SQLite opens, raw SQLite reads and lease
/// file writes. Concurrent, at the default QoS. No CPU-bound
/// fixture work runs here, so an open queues only behind other short I/O.
private let blockingTestWorkQueue = DispatchQueue(
    label: "corpuskit.tests.blocking-io", qos: .default, attributes: .concurrent)

/// Run short synchronous blocking I/O on the I/O queue, not a cooperative executor.
/// CPU-bound fixture work goes through `runCPUBoundTestWork` instead.
/// Assertions stay in the caller's test task; only its scratch scope crosses over.
public func runBlockingTestWork<T: Sendable>(
    _ work: @escaping @Sendable () throws -> T
) async throws -> T {
    try await runScoped(work, on: blockingTestWorkQueue)
}
