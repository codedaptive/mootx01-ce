import Foundation
import os
import PersistenceKit
import SubstrateKernel
import SubstrateLib
import SubstrateTypes

package enum FactSourceRegrade {
    /// The audit verb of a re-grade event.
    static let verb = "regradeFromSource"
    /// The audit verb of a demotion: an accepted fact moved to contested by a
    /// tightening of its source (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Scope,
    /// Accepted facts).
    static let demotionVerb = "contestFromSourceRegrade"
    /// The actor a receiving device records on a re-grade it applies at the inbound seam.
    static let inboundActor = "inbound-sync"
    /// State field, adjective bits 0-5 (cookbook §2.3).
    static let stateField: Int64 = 63
    /// The access fields: adjective bits 6-23 (sensitivity 6-11,
    /// exportability 12-17, trust 18-23). A change in any of them is a
    /// re-grade, and a re-grade copies all of them from the source.
    static let accessMask: Int64 = (1 << 24) - (1 << 6)
    /// The canonical raws of the four sensitivity tiers (bits 6-11): normal,
    /// elevated, restricted, secret.
    static let sensitivityTiers: [Int64] = [0, 16, 32, 48]
    /// The declared trust raws (bits 18-23): verbatim (0) to ambient (6), the
    /// `Trust` cases and the gate's legal values for the trust slot. A raw
    /// above 6 is declared nowhere: the default recall filters and the typed
    /// reader both read it as least trusted (ambient), and no write path admits
    /// one (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Receiver, Refusals).
    static let trustValues: ClosedRange<Int64> = 0...6

}
