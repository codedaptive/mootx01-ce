// Fixtures for TopologySnapshotGrowthTests.swift and TopologySnapshotEncodingTests.swift.

import Foundation
import GeniusLocusKit
import LocusKit
import Testing
@testable import NeuronKit

let growthNow = Date(timeIntervalSince1970: 1_750_000_000)
let growthEstate = UUID(uuid: (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1))
let emptyTree = EstateNodeTree(rootId: "", nodes: [])
let tunnelKeys = ["kind", "lifecycle", "strength", "contested", "retired", "endorsed", "sensitivity"]

func growthDrawer(_ id: String, sensitivity: Int64 = 0, dead: Bool = false, code: String = "000") -> Drawer {
    Drawer(id: id, content: id, parentNodeId: "room", addedBy: "test", filedAt: growthNow,
           embeddingModelID: "none", tombstonedAt: dead ? growthNow : nil,
           adjectiveBitmap: sensitivity << 6, lineageID: growthEstate, udcCode: code)
}

func growthTunnel(_ source: String = "a", target: String = "b", id: String? = nil, kind: TunnelKind = .references,
                  operational: Int64 = 0, sensitivity: Int64 = 0, dead: Bool = false) -> Tunnel {
    Tunnel(id: id ?? source, sourceWing: "wing", sourceRoom: "room", sourceDrawerId: source,
           targetWing: "wing", targetRoom: "room", targetDrawerId: target, label: "link", kind: kind,
           adjectiveBitmap: sensitivity << 6, operationalBitmap: operational, addedBy: "test",
           filedAt: growthNow, tombstonedAt: dead ? growthNow : nil)
}

private actor GrowthPayload {
    var data: Data?
    func set(_ data: Data) { self.data = data }
}

func snapshot(_ fake: FakeGovernorGraphSubstrate) async throws -> [String: Any] {
    let captured = GrowthPayload()
    _ = try await AutonomicGovernor.topologySnapshotDuty(substrate: fake.substrate, now: growthNow) {
        _, _, data, _ in await captured.set(data)
    }
    let data = try #require(await captured.data)
    return try #require(JSONSerialization.jsonObject(with: data) as? [String: Any])
}

actor GrowthCallCount {
    var count = 0
    func bump() { count += 1 }
}
