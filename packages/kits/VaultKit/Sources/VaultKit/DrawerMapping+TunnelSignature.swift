import Foundation
import GeniusLocusKit
import LocusKit

// DrawerMapping.tunnelSignature, the stable signature for tunnel de-duplication.
extension DrawerMapping {

    /// Stable signature for tunnel de-duplication. Keyed on the endpoint
    /// wing/room, the target room, the raw label, and the kind — all
    /// stable across re-imports (unlike the source drawer id, which the
    /// supersession cascade re-mints). Encoded by `signatureKey` (each part's
    /// UTF-8 byte length, a colon, then the part); dedup sets hold its UTF-8
    /// bytes, so two signatures match only when every part is byte-equal.
    static func tunnelSignature(
        sourceWing: String,
        sourceRoom: String,
        targetRoom: String,
        label: String,
        kind: TunnelKind
    ) -> String {
        signatureKey([sourceWing, sourceRoom, targetRoom, label, String(kind.rawValue)])
    }
}
