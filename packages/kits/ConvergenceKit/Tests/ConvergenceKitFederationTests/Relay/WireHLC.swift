// WireHLC.swift — ConvergenceKitFederationTests
// The fake relay server's side of the wire JSON (spec §1.2): an envelope's HLC fields.

import Foundation

struct WireHLC: Codable {
    let physicalTime: Int64
    let logicalCount: Int32
    let nodeID: Int32
}
