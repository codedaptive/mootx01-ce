// OlderThanPurgeTime: fixed HLC times for CloudKitOlderThanPurgeAtomicityTests.

import ConvergenceKit
import SubstrateTypes

// MARK: - Fixture values

/// Fixed HLC times. The apply writes at `remote`; the local seed sits below it
/// and the pending outbox entry sits between the seed and the remote write.
enum OlderThanPurgeTime {
    static let seed: Int64 = 100
    static let outbox: Int64 = 200
    static let remote: Int64 = 500
    static let newer: Int64 = 900

    static func hlc(_ time: Int64) -> HLC {
        HLC(physicalTime: time, logicalCount: 0, nodeID: 1)
    }
}
