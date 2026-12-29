import Testing
import Foundation
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import VaultKit

// PrivacyTierAndReceiptTests: a re-import refused onto a pending head.

extension PrivacyTierAndReceiptTests {

    // MARK: - Refused update onto a pending head (R-205, S-38)
    //
    // Shared vector for the three tests below. One estate, storage kept by the test.
    //   import 1: research/arrival.md "v1"                -> drawersWritten 1
    //   the arrival drawer's head is set to Pending       (the supersede gate refuses a Pending head)
    //   import 2: research/arrival.md "v2" + second.md
    //   expect:   no throw; drawersSkippedPartialWrite 1, drawersWritten 1, drawersUpdated 0,
    //             itemsSkipped 0; the arrival lineage still holds one drawer, Pending, content "v1";
    //             second.md is written; two import receipts, the second one counting the refusal.

    @Test("a re-import onto a pending head counts the refused update and leaves the head unchanged")
    func reimportOntoPendingHeadCountsRefusedUpdate() async throws {
        let (kit, handle, storage) = try await openEstateKeepingStorage()
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }
        let lineage = try await importArrivalThenPendHead(
            kit: kit, handle: handle, storage: storage, vault: vault)

        let report = try await reimportWithSecondNote(kit: kit, handle: handle, vault: vault)

        #expect(report.drawersSkippedPartialWrite == 1)
        #expect(report.drawersWritten == 1)
        #expect(report.drawersUpdated == 0)
        #expect(report.itemsSkipped == 0)

        // The refused update wrote nothing: the arrival lineage still holds its one drawer,
        // still Pending, still at "v1".
        let arrivalDrawers = try await kit.allDrawers(in: handle).filter { $0.lineageID == lineage }
        #expect(arrivalDrawers.count == 1)
        let head = try #require(arrivalDrawers.first)
        #expect(head.content == "v1")
        #expect((head.adjectiveBitmap & 63) == Int64(State.pending.rawValue))
    }

    @Test("a refused update does not stop the import: the other note is written and the receipt is filed")
    func importContinuesPastRefusedUpdateToReceipt() async throws {
        let (kit, handle, storage) = try await openEstateKeepingStorage()
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }
        _ = try await importArrivalThenPendHead(
            kit: kit, handle: handle, storage: storage, vault: vault)

        _ = try await reimportWithSecondNote(kit: kit, handle: handle, vault: vault)

        let drawers = try await kit.allDrawers(in: handle)
        #expect(drawers.contains { $0.content == "fresh second note" },
            "second.md must be written even though the arrival update was refused")

        let receipts = try await kit.readDiaryEntries(
            in: handle, agentName: VaultBridge.receiptAgentName, now: Self.secondImportNow)
        #expect(receipts.count == 2)
        let second = try #require(receipts.first { $0.filedAt == Self.secondImportNow })
        #expect(second.entry.contains(#""operation":"vault-import""#))
    }

    @Test("the import receipt carries a nonzero drawersSkippedPartialWrite for the refused update")
    func importReceiptCarriesNonzeroDrawersSkippedPartialWrite() async throws {
        let (kit, handle, storage) = try await openEstateKeepingStorage()
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }
        _ = try await importArrivalThenPendHead(
            kit: kit, handle: handle, storage: storage, vault: vault)

        _ = try await reimportWithSecondNote(kit: kit, handle: handle, vault: vault)

        let receipts = try await kit.readDiaryEntries(
            in: handle, agentName: VaultBridge.receiptAgentName, now: Self.secondImportNow)
        let second = try #require(receipts.first { $0.filedAt == Self.secondImportNow })
        #expect(second.entry.contains(#""drawersSkippedPartialWrite":1"#))
        #expect(second.entry.contains(#""drawersWritten":1"#))
        // Same position as the zero-count receipt pinned by importReceiptCarriesDrawersSkippedPartialWrite: after tunnelsCreated, before occurredAt.
        #expect(second.entry.contains(#""drawersSkippedPartialWrite":1,"occurredAt":""#))
    }
}
