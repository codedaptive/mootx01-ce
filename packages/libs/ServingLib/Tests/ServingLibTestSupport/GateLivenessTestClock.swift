import Synchronization
import ServingLib

package final class GateLivenessTestClock: ServingClock {
    private let instant = Mutex(ContinuousClock.now)

    package init() {}

    package func now() -> ContinuousClock.Instant {
        instant.withLock { $0 }
    }

    package func set(_ value: ContinuousClock.Instant) {
        instant.withLock { $0 = value }
    }

    package func advance(by duration: Duration) {
        instant.withLock { $0 = $0.advanced(by: duration) }
    }
}
