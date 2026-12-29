import Synchronization

public final class GateLivenessMonitor: Sendable {
    public static let defaultBound: Duration = .seconds(900)

    public let bound: Duration

    private struct Stall {
        var start: ContinuousClock.Instant
        var reported: Bool
    }

    private let clock: any ServingClock
    private let report: @Sendable (GateLivenessFailure) -> Void
    private let stall = Mutex<Stall?>(nil)

    public init(
        bound: Duration = GateLivenessMonitor.defaultBound,
        clock: any ServingClock,
        report: @escaping @Sendable (GateLivenessFailure) -> Void
    ) {
        self.bound = bound
        self.clock = clock
        self.report = report
    }

    public func gateShed(maxConcurrent: Int, maxQueued: Int) {
        let instant = clock.now()
        let stalledFor: Duration? = stall.withLock { current in
            guard let open = current else {
                current = Stall(start: instant, reported: false)
                return nil
            }
            let elapsed = open.start.duration(to: instant)
            guard !open.reported, elapsed >= bound else { return nil }
            current?.reported = true
            return elapsed
        }
        guard let stalledFor else { return }
        report(GateLivenessFailure(
            bound: bound, stalledFor: stalledFor, maxConcurrent: maxConcurrent, maxQueued: maxQueued
        ))
    }

    public func gateAdmitted() {
        stall.withLock { $0 = nil }
    }

    public func requestCompleted() {
        stall.withLock { $0 = nil }
    }
}
