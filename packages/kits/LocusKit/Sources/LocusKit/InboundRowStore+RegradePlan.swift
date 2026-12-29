import Foundation
import MootProductIdentity
import OSLog
import PersistenceKit
import SubstrateTypes

extension InboundRowStore {
    /// A re-grade an inbound drawer row carries. `held` is false when this
    /// device did not hold the drawer: its facts were filed elsewhere, before
    /// it arrived, so each takes the stricter of what it carries and the drawer
    /// (`FactSourceRegrade.arrived`), never a wholesale copy that could widen
    /// it. A held drawer's change is a re-grade, so its facts take its access
    /// fields (`FactSourceRegrade.regraded`), each raised to the fact's
    /// filed-access floor, as the origin's re-grade applies them to its own copies.
    /// `prior` is the held drawer's stored adjective bitmap; nil when the
    /// drawer is not held or its bitmap cannot be read, which the re-grade
    /// treats as a tightening (accepted facts in scope).
    struct RegradePlan: Sendable {
        let sourceID: String
        let held: Bool
        let prior: Int64?
    }
}
