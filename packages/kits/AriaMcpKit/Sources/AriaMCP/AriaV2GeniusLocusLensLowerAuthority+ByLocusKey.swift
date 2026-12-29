// AriaV2GeniusLocusLensLowerAuthority+ByLocusKey.swift — drawers keyed by LocusID.key.

import AriaMCPWire
import CognitionKit
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateML
import SubstrateTypes

extension AriaV2GeniusLocusLensLowerAuthority {
    /// Drawers keyed by `LocusID.key` of their stored id, so a lens row is
    /// matched to its drawer whichever spelling the row or the estate holds.
    /// When two stored rows share one key, the one whose stored id sorts first
    /// wins, so the choice does not depend on read order.
    static func byLocusKey(_ drawers: [Drawer]) -> [String: Drawer] {
        Dictionary(drawers.sorted { $0.id < $1.id }.map { (LocusID.key($0.id), $0) },
                   uniquingKeysWith: { first, _ in first })
    }

    /// `byLocusKey(_:)` over a read keyed by stored id.
    static func byLocusKey(_ drawers: [String: Drawer]) -> [String: Drawer] {
        byLocusKey(Array(drawers.values))
    }
}
