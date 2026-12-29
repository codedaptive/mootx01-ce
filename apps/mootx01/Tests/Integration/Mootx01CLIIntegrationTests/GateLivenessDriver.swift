#if os(macOS)
import AriaMCP
import Foundation
import Testing
import ServingLib

final class GateLivenessDriver: @unchecked Sendable {
    private let gate = ConcurrencyGate(maxConcurrent: 1, maxQueued: 0)
    private let lock = NSLock()
    private var instant = ContinuousClock.now

    var installer: @Sendable (@escaping @Sendable (GateLivenessFailure) -> Void) -> Bool {
        { reporter in
            self.gate.installLivenessMonitor(GateLivenessMonitor(
                bound: .seconds(900), clock: DriverClock(driver: self), report: reporter))
        }
    }

    func stall(for duration: Duration) {
        #expect(gate.tryEnqueue())
        #expect(!gate.tryEnqueue())
        lock.withLock { instant = instant.advanced(by: duration) }
        #expect(!gate.tryEnqueue())
    }

    private struct DriverClock: ServingClock {
        let driver: GateLivenessDriver

        func now() -> ContinuousClock.Instant {
            driver.lock.withLock { driver.instant }
        }
    }
}
#endif
