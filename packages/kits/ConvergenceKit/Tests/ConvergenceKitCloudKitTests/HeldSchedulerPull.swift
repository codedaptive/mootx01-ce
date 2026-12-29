import Foundation

/// A scheduler pull that suspends until released and logs when it returns and when stopAndWait returns.
actor HeldSchedulerPull {
    private var continuation: CheckedContinuation<Void, Never>?
    private let reached: AsyncStream<Void>
    private let signal: AsyncStream<Void>.Continuation
    private(set) var events: [String] = []

    init() { (reached, signal) = AsyncStream.makeStream() }

    func pull() async {
        await withCheckedContinuation { continuation = $0; signal.yield() }
        events.append("pull returned")
    }

    func waitUntilReached() async { for await _ in reached { break } }
    func release() { continuation?.resume(); continuation = nil }
    func stopped() { events.append("stopAndWait returned") }
}
