import Dispatch

/// The queue for CPU-bound fixture work: the Zipf build and scans, the RI round trip,
/// the wing-lexicon bulk fixture and fixture load. At `.utility` QoS, and:
/// - serial, so this work takes at most one core however many tests submit it at once;
/// - separate from the I/O queue, so a short open never queues behind it;
/// - a Dispatch queue, off the cooperative pool, so it holds no cooperative thread.
private let cpuBoundTestWorkQueue = DispatchQueue(
    label: "corpuskit.tests.cpu-fixture", qos: .utility)

/// Run CPU-bound fixture work on the serial CPU queue, one job at a time, off the
/// cooperative pool. Assertions stay in the caller's test task; only its scratch
/// scope crosses over.
public func runCPUBoundTestWork<T: Sendable>(
    _ work: @escaping @Sendable () throws -> T
) async throws -> T {
    try await runScoped(work, on: cpuBoundTestWorkQueue)
}
