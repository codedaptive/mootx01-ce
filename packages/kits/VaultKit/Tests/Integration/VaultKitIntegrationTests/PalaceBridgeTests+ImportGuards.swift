import Testing
import Foundation
import SQLite3
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
@testable import VaultKit

extension PalaceBridgeTests {
    // MARK: - Basic import

    @Test("fixture palace: drawers, tunnels, and KG items land in the estate")
    func fixtureImportBasic() async throws {
        let (kit, handle) = try await openEstate()
        let bridge = PalaceBridge(kit: kit)
        // The test's one instant for the import; after
        // openEstate's 1_767_225_600 open instant.
        let now = Date(timeIntervalSince1970: 1_790_000_000)

        let report = try await bridge.importPalace(
            at: PalaceImportTestSupport.fixturePalaceURL, into: handle, now: now
        )

        // Fixture has 3 mempalace_drawers chroma rows + 2 mempalace_closets rows
        // + 2 KG entities. All land as drawers. If this is 0, the chroma
        // collection names don't match the fixture (regression guard).
        #expect(report.drawersWritten >= 3, "chroma rows must land as drawers")
        // At least one tunnel created (fixture has 2 tunnel records).
        #expect(report.tunnelsCreated > 0)
        // No update on a fresh estate.
        #expect(report.drawersUpdated == 0)
    }

    // MARK: - Idempotence (content-idempotent guard)

    @Test("re-import of fixture palace is idempotent: no writes, all unchanged")
    func fixtureImportIdempotent() async throws {
        let (kit, handle) = try await openEstate()
        let bridge = PalaceBridge(kit: kit)
        let now = Date(timeIntervalSince1970: 1_790_000_000)

        let first = try await bridge.importPalace(
            at: PalaceImportTestSupport.fixturePalaceURL, into: handle, now: now
        )
        let second = try await bridge.importPalace(
            at: PalaceImportTestSupport.fixturePalaceURL, into: handle, now: now
        )

        // Second import writes nothing new.
        #expect(second.drawersWritten == 0)
        #expect(second.drawersUpdated == 0)
        // All previously-written drawers count as unchanged on re-import.
        #expect(second.drawersSkippedUnchanged == first.drawersWritten + first.drawersUpdated)
    }

    // MARK: - Tombstone guard

    @Test("tombstoned lineage is not resurrected on re-import")
    func tombstoneGuard() async throws {
        let (kit, handle) = try await openEstate()
        let bridge = PalaceBridge(kit: kit)
        let now = Date(timeIntervalSince1970: 1_790_000_000)

        // First import to get the lineage IDs into the estate.
        let first = try await bridge.importPalace(
            at: PalaceImportTestSupport.fixturePalaceURL, into: handle, now: now
        )
        #expect(first.drawersWritten > 0)

        // Withdraw one drawer (moves lineage to usedToBelieve).
        let drawers = try await kit.recall(
            handle,
            RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured, limit: 1),
            now: now
        )
        let targetDrawer = try #require(drawers.first)
        let targetLineage = targetDrawer.lineageID
        try await kit.withdraw(handle, WithdrawFrame(rowID: targetDrawer.id, reason: "test-withdrawal"), now: now)

        // Second import must not resurrect the withdrawn lineage.
        let second = try await bridge.importPalace(
            at: PalaceImportTestSupport.fixturePalaceURL, into: handle, now: now
        )
        #expect(second.drawersSkippedTombstoned >= 1)

        // Confirm the drawer is still withdrawn after re-import.
        let stillWithdrawn = try await kit.recall(
            handle,
            RecallFrame(
                filterChain: [.usedToBelieve],
                hydrationLevel: .structured,
                limit: 1_000
            ),
            now: now
        )
        #expect(stillWithdrawn.contains { $0.lineageID == targetLineage })
    }

    // MARK: - Tunnel dedup guard

    @Test("tunnel signatures are deduplicated on re-import: no duplicate tunnels")
    func tunnelDedup() async throws {
        let (kit, handle) = try await openEstate()
        let bridge = PalaceBridge(kit: kit)
        let now = Date(timeIntervalSince1970: 1_790_000_000)

        let first = try await bridge.importPalace(
            at: PalaceImportTestSupport.fixturePalaceURL, into: handle, now: now
        )
        let second = try await bridge.importPalace(
            at: PalaceImportTestSupport.fixturePalaceURL, into: handle, now: now
        )

        // Re-import creates zero additional tunnels.
        #expect(second.tunnelsCreated == 0)
        #expect(first.tunnelsCreated > 0)
    }

    // MARK: - Report receipt

    @Test("importPalace files a diary receipt entry under VaultBridge.receiptAgentName")
    func receiptEntry() async throws {
        let (kit, handle) = try await openEstate()
        let bridge = PalaceBridge(kit: kit)
        let now = Date(timeIntervalSince1970: 1_790_000_000)

        _ = try await bridge.importPalace(
            at: PalaceImportTestSupport.fixturePalaceURL, into: handle, now: now
        )

        // Verify a diary entry was filed under the vault receipt agent name.
        let entries = try await kit.readDiaryEntries(
            in: handle, agentName: VaultBridge.receiptAgentName, now: now
        )
        #expect(entries.contains { $0.topic == "vault-receipt" })
    }
}
