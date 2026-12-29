import Foundation
import CorpusKitProviders
import LocusKit
import MootProductIdentity
import OSLog
import QueueKit
import SubstrateTypes

public struct DutyDrainReport: Sendable, Equatable {
    public let kind: DutyKind
    public let jobsRun: Int
    public let unitsPaid: Int
    public let remainingDebt: Int
    public var madeProgress: Bool = false
    public var refused: Int = 0
    public var skippedInadmissible: Int = 0
    public var leaseHeld: Bool = false
    public var retrainOutcome: DutyRetrainOutcome = .noRetrainRan
}
