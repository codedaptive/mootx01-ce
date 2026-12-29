import Foundation
import CorpusKit
import FactExtractionKit

extension GeniusLocusKitError {
    public var description: String {
        switch self {
        case let .invalidManifest(key, detail):
            return "invalid manifest field '\(key)': \(detail)"
        case let .estateNotOpen(uuid):
            return "estate \(uuid) is not open in this kit"
        case let .sourceDrawerNotFound(drawerID):
            return "sourceDrawerID '\(drawerID)' names no drawer in this estate"
        case let .duplicateEstate(uuid):
            return "estate \(uuid) is already open"
        case let .underlyingEstateFailure(reason):
            return "underlying LocusKit.Estate failure: \(reason)"
        case let .invalidLatticeRegion(low, high):
            return "invalid lattice region: low \(low) > high \(high)"
        case let .schedulerSignalNotRegistered(id):
            return "signal \(id.rawValue) is not registered with the addressed estate's scheduler"
        case let .schedulerNotStarted(uuid):
            return "estate \(uuid) has no standing-signal scheduler — register a signal first"
        case let .branchNotTracked(id):
            return "branch \(id) is not tracked in this kit instance"
        case let .invalidPromotionTarget(id, expected, actual):
            return "branch \(id) cannot be promoted into estate \(actual): its parent estate is \(expected)"
        case let .branchNotActive(id, status):
            return "branch \(id) is \(status.rawValue), not active — terminal branches cannot be promoted or merged"
        case let .branchDisqualified(id, reason):
            return "branch \(id) is disqualified (\(reason)); promotion and merge are refused until it is discarded"
        case let .emptyDisqualificationReason(id):
            return "branch \(id) cannot be disqualified with an empty reason; state why it is disqualified"
        case let .activeBranchQuotaExceeded(active, maximum):
            return "active branch quota exceeded: \(active) active branches (maximum \(maximum)); discard or promote a branch before deriving another"
        case let .crossEstateReadRefused(source, requester, reason):
            return "cross-estate read of \(source) by \(requester) refused: \(reason)"
        case let .recallLaneUnavailable(lane):
            return "recall lane '\(lane.rawValue)' is not available in this version"
        case let .estateQuiesced(uuid):
            return "estate \(uuid) is quiesced and not accepting new work"
        case let .templateLibraryRefused(error):
            return "template library refused: \(error)"
        case let .factNotProvisional(factID):
            return "fact \(factID) is not provisional"
        case let .corpusModeViolation(mode, indexUnit):
            return "corpus engine in mode \(mode) with index unit \(indexUnit) refused: GeniusLocusKit registers only attached, wholeContent engines"
        case .counterExhausted:
            return "HLC counter exhausted: the clock cannot mint a later stamp"
        case let .malformedDrawerID(drawerID):
            return "drawer id '\(drawerID)' is not a hyphenated UUID"
        case .retrainBasisReasonRequired:
            return "a basis retrain is queued only with a reason"
        }
    }
}
