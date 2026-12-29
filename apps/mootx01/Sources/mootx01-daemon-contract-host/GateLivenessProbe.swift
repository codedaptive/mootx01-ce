import AriaMCP
import Foundation
import MootDaemonProvider
import Synchronization
import ServingLib

enum GateLivenessProbe {
    static func run(marker: URL) async -> Never {
        let gate = ConcurrencyGate(maxConcurrent: 1, maxQueued: 0)
        let clock = SteppedClock()
        _ = await ResidentLivenessExit.withInstaller({ reporter in
            gate.installLivenessMonitor(GateLivenessMonitor(
                bound: .seconds(900), clock: clock, report: reporter))
        }) {
            ResidentLivenessExit.install(.init(
                host: "mootx01-daemon-contract-host gate-liveness probe", markers: [marker]))
        }
        _ = gate.tryEnqueue()
        _ = gate.tryEnqueue()
        clock.instant.withLock { $0 = $0.advanced(by: .seconds(930)) }
        _ = gate.tryEnqueue()
        while true { sleep(60) }
    }
}

private final class SteppedClock: ServingClock {
    let instant = Mutex(ContinuousClock.now)

    func now() -> ContinuousClock.Instant {
        instant.withLock { $0 }
    }
}
