import EngramLib
import Foundation
import QueueKit
import SubstrateTypes
import MootProductIdentity
import LocusKit
import OSLog
import SubstrateML

extension GeniusLocusKit {

    /// The owed set of one open estate, kept between batches so a debt read
    /// never lists the tree twice per open. Insertion order is the scoring
    /// order; a container is held once, keyed by its lowercased node id.
    struct AnomalySweepOwed: Sendable {
        /// Whether the tree has been walked once for this open.
        var listed = false
        private var order: [String] = []
        private var byId: [String: AnomalyContainer] = [:]

        mutating func insert(_ container: AnomalyContainer) {
            let key = container.nodeId.lowercased()
            if byId.updateValue(container, forKey: key) == nil { order.append(key) }
        }

        mutating func remove(_ container: AnomalyContainer) {
            let key = container.nodeId.lowercased()
            guard byId.removeValue(forKey: key) != nil else { return }
            order.removeAll { $0 == key }
        }

        var containers: [AnomalyContainer] { order.compactMap { byId[$0] } }
    }

    /// The in-kit half of a dirty mark: the container joins the retained
    /// owed set of this open.
    func noteAnomalySweepOwed(_ container: AnomalyContainer, for handle: EstateHandle) {
        anomalySweepOwedByHandle[handle, default: AnomalySweepOwed()].insert(container)
    }
}
