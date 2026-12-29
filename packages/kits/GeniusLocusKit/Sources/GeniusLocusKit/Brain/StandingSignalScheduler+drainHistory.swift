import Foundation
import MootProductIdentity
import OSLog
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import LocusKit

extension StandingSignalScheduler {
    /// Test/inspection accessor: ordered list of (signalID, classTag)
    /// pairs the drainer has applied since opening. Used by the
    /// serial-ordering test to assert two signals' emissions never
    /// interleave at job-grain.
    public func drainHistory() -> [(signalID: SignalID, classTag: String)] {
        drainOrderLog
    }
}
