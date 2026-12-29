import LatticeLib
import LocusKit

struct LatticeScoreItem: Sendable {
    enum Outcome: Sendable, Equatable {
        case scored
        case negative
        case deferred
        case waitingResource(reason: String)
    }

    let source: Drawer
    let revision: SourceRevision
    let work: WorkKey
    let upgrade: ProviderUpgradeTicket?
    let replacing: String?
    let firstOwedAt: Int64
    let localDeviceID: String
    let score: LatticeScoreResult
}
