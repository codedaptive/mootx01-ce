import Foundation
import Testing
import GeniusLocusKit
import LocusKit
import PersistenceKit

@Suite("TopologySnapshotDeadDrawer")
struct TopologySnapshotDeadDrawerTests {
    @Test func topologySnapshotStateOnlyTombstone() async throws {
        try await withWarmSharedEstateLock {
            let fixture = try await SnapshotEstate.make()
            let log = SnapshotLog()
            let id = fixture.drawers[0].id
            try await fixture.snapshot(log)
            let before = try body(#require(await log.records.last?.0))
            let liveFingerprint = try #require(await log.records.last?.1)
            let liveNodes = try #require(before["nodes"] as? [[String: Any]])
            let live = try #require(liveNodes.first { ($0["id"] as? String)?.lowercased() == id.lowercased() })
            #expect(try #require(live["communityId"] as? Int) >= 0)
            let beforeGroups = try #require(before["chestGroups"] as? [[String: Any]])
            let groupID = try #require(live["chestGroupId"] as? String)
            #expect(beforeGroups.first { $0["id"] as? String == groupID }?["liveDrawerCount"] as? Int == 1)
            let roomID = try #require(live["roomId"] as? String)
            let beforeRooms = try #require(before["rooms"] as? [[String: Any]])
            #expect(beforeRooms.first { $0["id"] as? String == roomID }?["liveDrawerCount"] as? Int == 1)

            let store = try await DrawerStore(storage: fixture.storage, now: fixture.now)
            try await store.mutateState(drawerId: id, to: .tombstoned, via: .tombstone,
                                        changedBy: "test", now: Date(timeIntervalSince1970: 2_524_608_000))
            let stored = try #require(try await fixture.kit.drawerById(in: fixture.handle, rowID: id))
            #expect(stored.state == .tombstoned)
            #expect(stored.tombstonedAt == nil)
            try await fixture.snapshot(log)
            let after = try body(#require(await log.records.last?.0))
            let fingerprint = try #require(await log.records.last?.1)
            #expect(fingerprint != liveFingerprint)
            #expect(fingerprint.split(separator: ":")[5] == "1")
            let nodes = try #require(after["nodes"] as? [[String: Any]])
            let dead = try #require(nodes.first { ($0["id"] as? String)?.lowercased() == id.lowercased() })
            #expect(dead["state"] as? String == "tombstoned")
            #expect(dead["communityId"] as? Int == -1)
            #expect(dead["centrality"] as? Double == 0.0)
            #expect(dead["tombstonedTs"] as? String == "2050-01-01T00:00:00Z")
            let groups = try #require(after["chestGroups"] as? [[String: Any]])
            #expect(groups.first { $0["id"] as? String == groupID }?["liveDrawerCount"] as? Int == 0)
            let rooms = try #require(after["rooms"] as? [[String: Any]])
            #expect(rooms.first { $0["id"] as? String == roomID }?["liveDrawerCount"] as? Int == 0)
            try await fixture.kit.close(fixture.handle)
        }
    }

    @Test func topologySnapshotUnstampedInstantFromOwnTrail() async throws {
        try await withWarmSharedEstateLock {
            let fixture = try await SnapshotEstate.make()
            let log = SnapshotLog()
            var cases: [(name: String, drawer: Drawer, state: String?, tombstonedTs: String?)] = []
            for (name, state, timestamp) in [
                ("drawer A", "tombstoned", "2050-01-01T00:00:00Z"),
                ("drawer B", "tombstoned", "2051-01-01T00:00:00Z"),
                ("live 1", nil, nil), ("live 2", nil, nil), ("live 3", nil, nil),
                ("live 4", nil, nil), ("live 5", nil, nil), ("live 6", nil, nil),
            ] as [(String, String?, String?)] {
                let drawer = try await fixture.kit.capture(fixture.handle, CaptureFrame(
                    content: name, channel: .typed, room: "Alpha", latticeAnchor: .udc("510"),
                    addedBy: "test", embeddingModelID: "test-model", sensitivity: .normal,
                    confidence: .high, wing: "Orchard"), now: fixture.now)
                cases.append((name, drawer, state, timestamp))
            }
            try await fixture.snapshot(log)
            let fingerprint = try #require(await log.records.last?.1)
            let count = await log.records.count
            let store = try await DrawerStore(storage: fixture.storage, now: fixture.now)
            try await store.mutateState(drawerId: cases[0].drawer.id, to: .tombstoned, via: .tombstone,
                                        changedBy: "test", now: Date(timeIntervalSince1970: 2_524_608_000))
            for name in ["live 7", "live 8", "live 9"] {
                let drawer = try await fixture.kit.capture(fixture.handle, CaptureFrame(
                    content: name, channel: .typed, room: "Alpha", latticeAnchor: .udc("510"),
                    addedBy: "test", embeddingModelID: "test-model", sensitivity: .normal,
                    confidence: .high, wing: "Orchard"), now: fixture.now)
                cases.append((name, drawer, nil, nil))
            }
            try await store.mutateState(drawerId: cases[1].drawer.id, to: .tombstoned, via: .tombstone,
                                        changedBy: "test", now: Date(timeIntervalSince1970: 2_556_144_000))
            try await fixture.snapshot(log, previous: fingerprint)
            #expect(await log.records.count == count + 1)
            let snapshot = try body(#require(await log.records.last?.0))
            let nodes = try #require(snapshot["nodes"] as? [[String: Any]])
            for (name, drawer, state, timestamp) in cases {
                let node = try #require(nodes.first { ($0["id"] as? String)?.lowercased() == drawer.id.lowercased() }, "\(name)")
                if let state { #expect(node["state"] as? String == state, "\(name)") }
                if let timestamp { #expect(node["tombstonedTs"] as? String == timestamp, "\(name)") }
                else { #expect(node["tombstonedTs"] is NSNull, "\(name)") }
            }
            let afterFingerprint = try #require(await log.records.last?.1)
            #expect(afterFingerprint.split(separator: ":")[5] == "2")
            try await fixture.kit.close(fixture.handle)
        }
    }

    @Test func topologySnapshotUnreadableTrailWritesNothing() async throws {
        try await withWarmSharedEstateLock {
            let fixture = try await SnapshotEstate.make()
            let log = SnapshotLog()
            try await fixture.snapshot(log)
            let count = await log.records.count
            let fingerprint = try #require(await log.records.last?.1)

            let second = try await fixture.kit.capture(fixture.handle, CaptureFrame(
                content: "second live drawer", channel: .typed, room: "Alpha", latticeAnchor: .udc("510"),
                addedBy: "test", embeddingModelID: "test-model", sensitivity: .normal,
                confidence: .high, wing: "Orchard"), now: fixture.now)
            let rows = fixture.storage.rowStore
            var row = try #require(try await rows.query(
                table: "drawers", where: nil, orderBy: [], limit: nil, offset: nil).first).values
            guard case .bitmap(let bits) = try #require(row["adjectiveBitmap"]) else {
                Issue.record("Expected an adjective bitmap")
                return
            }
            row["id"] = .text("not-a-uuid")
            row["adjectiveBitmap"] = .bitmap((bits & ~Int64(0x3F)) | Int64(State.tombstoned.rawValue))
            row["tombstonedAt"] = .null
            _ = try await rows.insert(table: "drawers", values: row)
            #expect(try await fixture.estate.allDrawers().contains { $0.id == "not-a-uuid" })

            await #expect(throws: LocusKitError.invalidContent("rowID is not a UUID: not-a-uuid")) {
                try await fixture.snapshot(log, previous: fingerprint)
            }
            #expect(await log.records.count == count)
            #expect(await log.records.last?.1 == fingerprint)

            #expect(try await rows.delete(table: "drawers", where: .eq(
                Column(table: "drawers", name: "id"), .text("not-a-uuid"))) == 1)
            try await fixture.snapshot(log, previous: fingerprint)
            #expect(await log.records.count == count + 1)
            #expect(await log.records.last?.1 != fingerprint)
            let snapshot = try body(#require(await log.records.last?.0))
            let nodes = try #require(snapshot["nodes"] as? [[String: Any]])
            #expect(nodes.contains { ($0["id"] as? String)?.lowercased() == second.id.lowercased() })
            try await fixture.kit.close(fixture.handle)
        }
    }
}
