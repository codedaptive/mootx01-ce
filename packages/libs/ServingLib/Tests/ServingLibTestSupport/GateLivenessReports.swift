import Synchronization
import ServingLib

package final class GateLivenessReports: Sendable {
    private let values = Mutex<[GateLivenessFailure]>([])

    package init() {}

    package func append(_ failure: GateLivenessFailure) {
        values.withLock { $0.append(failure) }
    }

    package func snapshot() -> [GateLivenessFailure] {
        values.withLock { $0 }
    }
}
