import Testing
import Foundation
import SQLite3
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
@testable import VaultKit

extension PalaceRefusedBatchTests {
    // MARK: - Chroma window refusal

    @Test("a refused chroma update is counted, the other rows commit, and the import reaches its receipt")
    func refusedChromaUpdateIsCountedAndImportContinues() async throws {
        let (kit, handle, storage) = try await openEstateKeepingStorage()

        let (report, pendedLineage) = try await runRefusedChromaScenario(
            kit: kit, handle: handle, storage: storage)

        #expect(report.drawersSkippedPartialWrite == 1)
        #expect(report.drawersUpdated == Self.chromaRows.count - 1)
        #expect(report.drawersWritten == 0)
        #expect(report.itemsSkipped == 0)

        // The refused update wrote nothing: the pended lineage still holds its one drawer,
        // still Pending, still at its import-1 content.
        let pended = try await kit.allDrawers(in: handle).filter { $0.lineageID == pendedLineage }
        #expect(pended.count == 1)
        let head = try #require(pended.first)
        #expect(head.content == Self.chromaRows[0].content)
        #expect((head.adjectiveBitmap & 63) == Int64(State.pending.rawValue))
    }

    // MARK: - KG entity refusal

    @Test("a refused KG entity update is counted, leaves its lineage unchanged, and the import reaches its receipt")
    func refusedKGEntityUpdateIsCountedAndImportContinues() async throws {
        let (kit, handle, storage) = try await openEstateKeepingStorage()
        let bridge = PalaceBridge(kit: kit)
        let entityID = "refused-batch-entity-1"

        let firstPalace = try makeKGPalace(entityID: entityID, name: "a")
        defer { try? FileManager.default.removeItem(at: firstPalace) }
        let first = try await bridge.importPalace(at: firstPalace, into: handle, now: PalaceImportTestSupport.fixedNow)
        #expect(first.drawersWritten == 1, "fixture: import 1 must write the entity")

        let lineage = DrawerMapping.lineageID(forStableSourceKey: entityID)
        try await pendHead(of: lineage, kit: kit, handle: handle, storage: storage)

        let secondPalace = try makeKGPalace(entityID: entityID, name: "b")
        defer { try? FileManager.default.removeItem(at: secondPalace) }
        let report = try await bridge.importPalace(
            at: secondPalace, into: handle, now: Self.secondImportNow)

        #expect(report.drawersSkippedPartialWrite == 1)
        #expect(report.drawersUpdated == 0)
        #expect(report.drawersWritten == 0)
        #expect(report.itemsSkipped == 0)

        // The entity lineage is unchanged: one drawer, still Pending, still named "a".
        let entity = try await kit.allDrawers(in: handle).filter { $0.lineageID == lineage }
        #expect(entity.count == 1)
        let head = try #require(entity.first)
        #expect(head.content == "a")
        #expect((head.adjectiveBitmap & 63) == Int64(State.pending.rawValue))

        // Both imports filed a receipt. The second is the one that carries the refusal.
        let receipts = try await kit.readDiaryEntries(
            in: handle, agentName: VaultBridge.receiptAgentName, now: Self.secondImportNow)
        #expect(receipts.count == 2)
        let second = try #require(receipts.first { $0.filedAt == Self.secondImportNow })
        #expect(second.entry.contains(#""operation":"palace-bridge-import""#))
    }

    // MARK: - Receipt key order

    @Test("the palace receipt carries drawersSkippedPartialWrite between tunnelsCreated and occurredAt, nonzero after a refusal")
    func palaceReceiptCarriesDrawersSkippedPartialWrite() async throws {
        // Clean import of one row. The palace has no tunnels.json, so tunnelsCreated is exactly 0.
        let (cleanKit, cleanHandle, _) = try await openEstateKeepingStorage()
        let cleanPalace = try makeChromaPalace(rows: [Self.chromaRows[0]], exportabilityLabel: "public")
        defer { try? FileManager.default.removeItem(at: cleanPalace) }
        let clean = try await PalaceBridge(kit: cleanKit).importPalace(
            at: cleanPalace, into: cleanHandle, now: PalaceImportTestSupport.fixedNow)
        #expect(clean.drawersWritten == 1)
        #expect(clean.tunnelsCreated == 0)
        #expect(clean.drawersSkippedPartialWrite == 0)

        let cleanReceipts = try await cleanKit.readDiaryEntries(
            in: cleanHandle, agentName: VaultBridge.receiptAgentName, now: PalaceImportTestSupport.fixedNow)
        #expect(cleanReceipts.count == 1)
        let cleanReceipt = try #require(cleanReceipts.first)
        #expect(cleanReceipt.entry.contains(#""operation":"palace-bridge-import""#))
        #expect(cleanReceipt.entry.contains(#""tunnelsCreated":0,"drawersSkippedPartialWrite":0,"occurredAt":""#))

        // The refused re-import of the chroma scenario: the second receipt counts the refusal.
        let (kit, handle, storage) = try await openEstateKeepingStorage()
        _ = try await runRefusedChromaScenario(kit: kit, handle: handle, storage: storage)

        let receipts = try await kit.readDiaryEntries(
            in: handle, agentName: VaultBridge.receiptAgentName, now: Self.secondImportNow)
        let second = try #require(receipts.first { $0.filedAt == Self.secondImportNow })
        #expect(second.entry.contains(#""operation":"palace-bridge-import""#))
        #expect(second.entry.contains(#""drawersSkippedPartialWrite":1,"occurredAt":""#))
    }

    // MARK: - Non-typed errors keep throwing

    @Test("a non-typed captureBatch error still throws out of importPalace")
    func nonTypedCaptureErrorStillThrows() async throws {
        let (kit, handle, storage) = try await openEstateKeepingStorage()
        let bridge = PalaceBridge(kit: kit)
        let firstPalace = try makeChromaPalace(rows: [Self.chromaRows[0]], exportabilityLabel: "public")
        defer { try? FileManager.default.removeItem(at: firstPalace) }
        _ = try await bridge.importPalace(at: firstPalace, into: handle, now: PalaceImportTestSupport.fixedNow)

        // Mark the estate root node non-active. NodeStore.rootNode() matches only the active root
        // (depth 0, parent_id NULL, lifecycle 0), so captureBatch throws
        // LocusKitError.databaseUnavailable("captureBatch: estate root node not found ..."). The
        // verb layer wraps it as underlyingEstateFailure, which is not the typed refusal and must
        // propagate.
        let marked = try await storage.rowStore.update(
            table: "nodes",
            values: ["lifecycle": .int(1)],
            where: .and([
                .isNull(Column(table: "nodes", name: "parent_id")),
                .eq(Column(table: "nodes", name: "depth"), .int(0)),
                .eq(Column(table: "nodes", name: "lifecycle"), .int(0)),
            ]))
        #expect(marked == 1, "fixture: exactly one root node must be marked non-active")

        // Changed content, so the row reaches captureBatch instead of the content-idempotent skip.
        let secondPalace = try makeChromaPalace(
            rows: [PalaceImportTestSupport.ChromaRow(embeddingID: Self.chromaRows[0].embeddingID, content: "row one changed body")],
            exportabilityLabel: "public")
        defer { try? FileManager.default.removeItem(at: secondPalace) }
        do {
            _ = try await bridge.importPalace(at: secondPalace, into: handle, now: Self.secondImportNow)
            Issue.record("expected the captureBatch error to propagate out of importPalace")
        } catch {
            // Only the root-node guard in captureBatch produces this text. A typed refusal reads
            // "discipline violation", and an earlier snapshot read cannot produce this message.
            #expect("\(error)".contains("captureBatch: estate root node not found"),
                    "the error must come from the captureBatch root-node guard: \(error)")
        }
    }
}
