import Foundation
import CorpusKitTestSupport

final class Probe: Sendable {}

final class ProbeWatch: @unchecked Sendable {
    private let lock = NSLock()
    private weak var probe: Probe?

    var isAlive: Bool { lock.withLock { probe != nil } }

    func op(holding hold: Latch, started: Latch) -> @Sendable () async -> Int {
        let probe = Probe()
        lock.withLock { self.probe = probe }
        return {
            await started.open()
            await hold.wait()
            return withExtendedLifetime(probe) { 2 }
        }
    }
}
