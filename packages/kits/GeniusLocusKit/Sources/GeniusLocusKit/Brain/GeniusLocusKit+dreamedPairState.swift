import Foundation
import LocusKit

extension GeniusLocusKit {
    /// Classify the pair against the estate's tunnels. Tombstoned tunnels do
    /// not count. Within a class the earliest `filedAt`, then the smallest id,
    /// wins, so the choice does not depend on store order.
    static func dreamedPairState(_ tunnels: [Tunnel], _ a: String, _ b: String) -> DreamedPairState {
        let pair = tunnels
            .filter { t in
                t.tombstonedAt == nil
                    && ((t.sourceDrawerId == a && t.targetDrawerId == b)
                        || (t.sourceDrawerId == b && t.targetDrawerId == a))
            }
            .sorted { ($0.filedAt, $0.id) < ($1.filedAt, $1.id) }
        if let t = pair.first(where: { !$0.isDreamed }) { return .declared(t.id) }
        if let t = pair.first(where: { !$0.isRetired }) { return .dreamedLive(t.id) }
        if let t = pair.first { return .dreamedRetired(t.id) }
        return .unlinked
    }
}
