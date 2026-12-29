import Foundation
import MootProductIdentity
import OSLog
import PersistenceKit
import SubstrateTypes

extension InboundRowStore {
    /// A peer's erase to record in `erasure_ledger`: the drawer id as the
    /// ledger will hold it, and the estate's raw `estate_uuid` the entry's
    /// HLC is keyed on.
    struct PendingErasure: Sendable {
        let drawerID: String
        let estateText: String
    }
}
