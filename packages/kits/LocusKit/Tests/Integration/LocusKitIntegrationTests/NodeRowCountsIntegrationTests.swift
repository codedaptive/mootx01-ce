import Foundation
import LocusKit
import Testing

@Suite(.scratchDirectory)
struct NodeRowCountsIntegrationTests {
    @Test func countsIncludeTombstonedNodeRows() async throws {
        let now = Date(timeIntervalSince1970: 4_000_000_000)
        let estate = try await Estate.create(
            storage: TestStorage.sqliteThrowing(TestStorage.tempURL()),
            owner: OwnerCredentials(ownerIdentifier: "node-count-owner"),
            now: now
        )
        let nodeStore = await estate.nodeStore
        let root = try await nodeStore.createRoot(displayName: "Estate", now: now)
        let baseline = try await estate.countNodeRows()
        let tombstonedBaseline = try await estate.countTombstonedNodeRows()

        let node = try await nodeStore.createNode(
            displayName: "Counted node", parentId: root.id, now: now
        )
        let allAfterCreate = try await estate.countNodeRows()
        let tombstonedAfterCreate = try await estate.countTombstonedNodeRows()
        #expect(allAfterCreate == baseline + 1)
        #expect(tombstonedAfterCreate == tombstonedBaseline)

        _ = try await nodeStore.tombstoneNode(id: node.id, now: now)
        let allAfterTombstone = try await estate.countNodeRows()
        let tombstonedAfterTombstone = try await estate.countTombstonedNodeRows()
        #expect(allAfterTombstone == baseline + 1)
        #expect(tombstonedAfterTombstone == tombstonedBaseline + 1)
    }
}
