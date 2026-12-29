import Foundation
import SubstrateTypes
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import QueueKit

public extension GeniusLocusKit {
    /// Number of estates with an active scheduler. Diagnostic
    /// accessor; production callers use `signalStatus(in:)` for
    /// per-estate detail.
    var openSchedulerCount: Int { schedulers.count }
}
