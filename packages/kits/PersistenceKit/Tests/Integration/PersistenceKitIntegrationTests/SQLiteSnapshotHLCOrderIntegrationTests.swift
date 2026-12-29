import Foundation
import Testing
import SubstrateTypes
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport

@Suite("SQLite snapshot HLC ordering", .persistenceScratchDirectory)
struct SQLiteSnapshotHLCOrderIntegrationTests {
    @Test(arguments: pairs)
    func listSnapshotsOrdersFullHLC(pair: (HLC, HLC)) async throws {
        let storage = try await storage(with: pair)
        let rows = try await SnapshotRegistryOps.listSnapshots(rowStore: storage.rowStore)
        #expect(rows.map(\.label) == ["A", "B"])
        #expect(rows.map(\.hlc) == [pair.0, pair.1])
        await storage.close()
    }

    @Test(arguments: pairs)
    func minimumRetainableHlcUsesFullOrder(pair: (HLC, HLC)) async throws {
        let storage = try await storage(with: pair)
        #expect(try await GCPin.minimumRetainableHlc(rowStore: storage.rowStore) == pair.0)
        await storage.close()
    }

    @Test func minimumRetainableHlcThrowsOnCorruptLaterRow() async throws {
        let storage = try await storage(with: Self.pairs[0])
        do {
            _ = try await storage.rowStore.insert(table: SnapshotTables.registry, values: [
                "snapshot_id": .text("corrupt"), "hlc": .hlc(HLC(physicalTime: 1, logicalCount: 0, nodeID: 0)),
                "label": .null, "created_at": .timestamp(Date(timeIntervalSince1970: 1_700_000_000)),
                "physical_time": .text("x"), "logical_count": .int(0), "node_id": .int(0),
            ])
            let expected = StorageError.corruptStoredValue(
                table: "snapshot_registry", column: "physical_time", storedText: "x")
            await #expect(throws: expected) { try await GCPin.minimumRetainableHlc(rowStore: storage.rowStore) }
            await #expect(throws: expected) {
                try await GCPin.isPinned(rowStore: storage.rowStore, rowHlc: HLC(physicalTime: 9, logicalCount: 0, nodeID: 0))
            }
        } catch {
            await storage.close()
            throw error
        }
        await storage.close()
    }

    @Test(arguments: [
        (pairs[0], HLC(physicalTime: 1_700_000_000_000, logicalCount: 2, nodeID: 1), true),
        (pairs[0], HLC(physicalTime: 1_700_000_000_000, logicalCount: 0, nodeID: 3), false),
        (pairs[1], HLC(physicalTime: 2_199_023_255_552, logicalCount: 0, nodeID: 1), true),
        (pairs[1], HLC(physicalTime: 2_199_023_255_550, logicalCount: 0, nodeID: 1), false),
    ])
    func isPinnedUsesFullHLC(caseRow: ((HLC, HLC), HLC, Bool)) async throws {
        let storage = try await storage(with: caseRow.0)
        #expect(try await GCPin.isPinned(rowStore: storage.rowStore, rowHlc: caseRow.1) == caseRow.2)
        await storage.close()
    }
}
