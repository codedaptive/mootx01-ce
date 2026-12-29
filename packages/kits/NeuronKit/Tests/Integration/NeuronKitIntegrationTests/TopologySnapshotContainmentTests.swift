import Foundation
import Testing
import GeniusLocusKit
import LocusKit
import NeuronKit

@Suite("TopologySnapshotContainment")
struct TopologySnapshotContainmentTests {
    @Test func containment() async throws {
        try await withWarmSharedEstateLock {
            let fixture = try await SnapshotEstate.make()
            let tree = try await fixture.kit.estateNodeTree(in: fixture.handle)
            let alphaID = fixture.drawers[0].parentNodeId.lowercased()
            let betaID = fixture.drawers[1].parentNodeId.lowercased()
            let hiddenID = fixture.drawers[2].parentNodeId.lowercased()
            let secretID = fixture.drawers[3].parentNodeId.lowercased()
            let held = try #require(try await fixture.kit.drawerById(in: fixture.handle, rowID: fixture.drawers[0].id))
            #expect(held.parentNodeId.lowercased() != alphaID)
            let log = SnapshotLog()
            try await fixture.snapshot(log)
            let data = try #require(await log.records.first?.0)
            let json = try body(data)
            let wings = try #require(json["wings"] as? [[String: Any]])
            let rooms = try #require(json["rooms"] as? [[String: Any]])
            let groups = try #require(json["chestGroups"] as? [[String: Any]])
            let nodes = try #require(json["nodes"] as? [[String: Any]])
            #expect(json["topologyVersion"] as? Int == 4)
            let treeWings = tree.nodes.filter { $0.kind == .wing }
            let treeRooms = tree.nodes.filter { $0.kind == .room }
            #expect(wings.compactMap { $0["id"] as? String } == treeWings.map(\.id))
            #expect(rooms.compactMap { $0["id"] as? String } == treeRooms.map(\.id))
            let orchardWing = try #require(treeRooms.first { $0.id == betaID }?.parentId)
            for (wire, node) in zip(wings, treeWings) {
                #expect(wire["liveDrawerCount"] as? Int == (node.id == orchardWing ? 4 : 1))
                #expect(wire["hidden"] as? Bool == node.isHidden)
                #expect(wire["name"] as? String == node.displayName)
            }
            for (wire, node) in zip(rooms, treeRooms) {
                #expect(wire["wingId"] as? String == node.parentId)
                #expect(wire["liveDrawerCount"] as? Int == 1)
                #expect(wire["hidden"] as? Bool == node.isHidden)
                #expect(wire["name"] as? String == node.displayName)
            }
            #expect(groups.compactMap { $0["id"] as? String } == ["\(alphaID)/0", "\(hiddenID)/0"])
            for (group, roomID, hidden) in zip(groups, [(alphaID, false), (hiddenID, true)]).map({ ($0.0, $0.1.0, $0.1.1) }) {
                #expect(group["roomId"] as? String == roomID)
                #expect(group["liveDrawerCount"] as? Int == 1)
                #expect(group["hidden"] as? Bool == hidden)
            }
            for (index, roomID) in [alphaID, betaID, hiddenID, secretID].enumerated() {
                let node = try #require(nodes.first { ($0["id"] as? String)?.lowercased() == fixture.drawers[index].id.lowercased() })
                #expect(node["roomId"] as? String == roomID)
                #expect(node["chestGroupId"] as? String == (index == 0 || index == 2 ? "\(roomID)/0" : nil))
                #expect(node["trust"] as? String == "verbatim")
                #expect(node["state"] as? String == "active")
                #expect(node["confidence"] as? String == "high")
                #expect(node["factCount"] as? Int == 0)
            }
            let fingerprint = try #require(await log.records.first?.1)
            try await fixture.snapshot(log, previous: fingerprint)
            #expect(await log.records.count == 1)
            try await fixture.kit.close(fixture.handle)
        }
    }

    @Test func tiers() async throws {
        try await withWarmSharedEstateLock {
            let fixture = try await SnapshotEstate.make()
            let log = SnapshotLog()
            try await fixture.snapshot(log)
            let json = try body(#require(await log.records.first?.0))
            let rooms = try #require(json["rooms"] as? [[String: Any]])
            for (index, hidden, name) in [(1, false, "Beta"), (2, true, nil), (3, true, nil)] as [(Int, Bool, String?)] {
                let id = fixture.drawers[index].parentNodeId.lowercased()
                let room = try #require(rooms.first { $0["id"] as? String == id })
                #expect(room["hidden"] as? Bool == hidden)
                #expect(room["name"] as? String == name)
                if hidden { #expect(room["name"] == nil) }
            }
            let wings = try #require(json["wings"] as? [[String: Any]])
            for (index, hidden, name) in [(1, false, "Orchard"), (4, true, nil)] as [(Int, Bool, String?)] {
                let roomID = fixture.drawers[index].parentNodeId.lowercased()
                let room = try #require(rooms.first { $0["id"] as? String == roomID })
                let wingID = try #require(room["wingId"] as? String)
                let wing = try #require(wings.first { $0["id"] as? String == wingID })
                #expect(wing["hidden"] as? Bool == hidden)
                #expect(wing["name"] as? String == name)
                if hidden { #expect(wing["name"] == nil) }
            }
            let groups = try #require(json["chestGroups"] as? [[String: Any]])
            #expect(!groups.isEmpty)
            for group in groups { #expect(group["name"] == nil) }
            try await fixture.kit.close(fixture.handle)
        }
    }

    @Test func reanchorRecomputes() async throws {
        try await withWarmSharedEstateLock {
            let fixture = try await SnapshotEstate.make()
            let log = SnapshotLog()
            try await fixture.snapshot(log)
            let fingerprint = try #require(await log.records.first?.1)
            try await fixture.kit.reanchor(fixture.handle, ReanchorFrame(rowID: fixture.drawers[0].id, toRoom: "Beta"), now: fixture.now)
            try await fixture.snapshot(log, previous: fingerprint)
            let records = await log.records
            #expect(records.count == 2)
            let json = try body(#require(records.last?.0))
            let nodes = try #require(json["nodes"] as? [[String: Any]])
            let node = try #require(nodes.first { ($0["id"] as? String)?.lowercased() == fixture.drawers[0].id.lowercased() })
            #expect(node["roomId"] as? String == fixture.drawers[1].parentNodeId.lowercased())
            try await fixture.kit.close(fixture.handle)
        }
    }
}
