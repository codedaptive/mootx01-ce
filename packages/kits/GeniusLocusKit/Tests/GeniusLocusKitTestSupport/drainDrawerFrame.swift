import Foundation
import LocusKit
import GeniusLocusKit

public func drainDrawerFrame(_ i: Int, rooms: Int) -> CaptureFrame {
    CaptureFrame(content: "drain drawer \(i) harbour ferry tide crossing lantern orchard",
        channel: .typed, room: "room-\(i % rooms)", latticeAnchor: .udc("000"),
        addedBy: "drain", embeddingModelID: "deterministic", sensitivity: .normal, wing: "bench")
}
