import Testing
import Foundation
import LocusKit
import GeniusLocusKit
@testable import VaultKit

@Suite("Keyless KG rows")
struct KeylessKGRowTests {
    struct Case: Sendable, CustomStringConvertible {
        let description: String
        let rows: String
        let skipped: Int
    }

    static let cases: [Case] = [
        Case(description: "empty entity id", rows: "INSERT INTO entities (id, name) VALUES ('', 'Gamma');", skipped: 1),
        Case(description: "empty entity id and name", rows: "INSERT INTO entities (id, name) VALUES ('', '');", skipped: 1),
        Case(description: "NULL entity id", rows: "INSERT INTO entities (id, name) VALUES (NULL, 'Delta');", skipped: 1),
        Case(description: "empty triple id", rows: "INSERT INTO triples (id, subject, predicate, object) VALUES ('', 'Gamma', 'likes', 'Delta');", skipped: 1),
        Case(description: "NULL triple id", rows: "INSERT INTO triples (id, subject, predicate, object) VALUES (NULL, 'Gamma', 'likes', 'Delta');", skipped: 1),
        Case(description: "combined", rows: """
            INSERT INTO entities (id, name) VALUES ('', 'Gamma'), (NULL, 'Delta'), (NULL, 'Epsilon');
            INSERT INTO triples (id, subject, predicate, object)
                VALUES ('', 'Gamma', 'likes', 'Delta'), (NULL, 'Delta', 'likes', 'Epsilon');
            """, skipped: 5),
    ]

    @Test(arguments: cases)
    func directImportRefusesKeylessKGRows(_ example: Case) async throws {
        let root = try PalaceImportTestSupport.keylessKGPalace(extraRows: example.rows)
        defer { try? FileManager.default.removeItem(at: root) }
        let (kit, handle) = try await PalaceBridgeTests().openEstate()
        let report = try await PalaceBridge(kit: kit).importPalace(
            at: root, into: handle, now: PalaceImportTestSupport.fixedNow)
        #expect(report.itemsSkipped == example.skipped)
        #expect(report.drawersWritten == 1)
        #expect(report.drawersUpdated == 0)
        #expect(report.fdcClassified == 0)
        #expect(report.fdcUnclassified == 2)
        #expect(report.tunnelsCreated == 0)
        #expect(report.drawersSkippedUnchanged == 0)
        #expect(report.drawersSkippedTombstoned == 0)
        #expect(report.drawersSkippedPartialWrite == 0)
        #expect(report.enqueuedForEncode == 0)
        #expect(report.fieldsDropped.isEmpty)
        let drawers = try await PalaceBridgeTests().currentDrawersAll(
            kit: kit, handle: handle, now: PalaceImportTestSupport.fixedNow)
        #expect(drawers.count == 1)
        #expect(drawers.map(\.lineageID) == [DrawerMapping.lineageID(forStableSourceKey: "entity-normal")])
        #expect(!drawers.contains { $0.lineageID == DrawerMapping.lineageID(forStableSourceKey: "") })
        let facts = try await kit.recallKGFacts(handle)
        #expect(facts.count == 1)
        #expect(facts.contains { $0.subject == "Alpha" && $0.predicate == "knows" && $0.object == "Beta" && $0.foreignRecordID == "triple-normal" })
        if example.description == "combined" {
            let receipts = try await kit.readDiaryEntries(
                in: handle, agentName: VaultBridge.receiptAgentName, now: PalaceImportTestSupport.fixedNow)
            let receipt = try #require(receipts.first { $0.topic == "vault-receipt" })
            let fields = try #require(try JSONSerialization.jsonObject(with: Data(receipt.entry.utf8)) as? [String: Any])
            #expect(fields["itemsSkipped"] as? Int == 5)
        }
    }

    @Test(arguments: cases)
    func memPalaceImportRefusesKeylessKGRows(_ example: Case) async throws {
        let root = try PalaceImportTestSupport.keylessKGPalace(extraRows: example.rows)
        defer { try? FileManager.default.removeItem(at: root) }
        let (kit, handle) = try await PalaceBridgeTests().openEstate()
        let report = try await VaultBridge(kit: kit).importMemPalace(
            at: root, into: handle, now: PalaceImportTestSupport.fixedNow)
        #expect(report.itemsSkipped == example.skipped)
        #expect(report.drawersWritten == 2)
        #expect(report.drawersUpdated == 0)
        #expect(report.fdcClassified == 0)
        #expect(report.fdcUnclassified == 2)
        #expect(report.tunnelsCreated == 0)
        #expect(report.drawersSkippedUnchanged == 0)
        #expect(report.drawersSkippedTombstoned == 0)
        #expect(report.drawersSkippedPartialWrite == 0)
        #expect(report.enqueuedForEncode == 0)
        #expect(report.fieldsDropped.isEmpty)
        let drawers = try await PalaceBridgeTests().currentDrawersAll(
            kit: kit, handle: handle, now: PalaceImportTestSupport.fixedNow)
        #expect(drawers.count == 2)
        #expect(Set(drawers.map(\.lineageID)) == Set([
            DrawerMapping.lineageID(forStableSourceKey: "entity-normal"),
            DrawerMapping.lineageID(forStableSourceKey: "triple-normal"),
        ]))
        #expect(!drawers.contains { $0.lineageID == DrawerMapping.lineageID(forStableSourceKey: "") })
        if example.description == "combined" {
            let receipts = try await kit.readDiaryEntries(
                in: handle, agentName: VaultBridge.receiptAgentName, now: PalaceImportTestSupport.fixedNow)
            let receipt = try #require(receipts.first { $0.topic == "vault-receipt" })
            let fields = try #require(try JSONSerialization.jsonObject(with: Data(receipt.entry.utf8)) as? [String: Any])
            #expect(fields["itemsSkipped"] as? Int == 5)
        }
    }

    @Test func vaultImportRefusesKeylessKGRows() async throws {
        let combined = try #require(Self.cases.first { $0.description == "combined" })
        let root = try PalaceImportTestSupport.keylessKGPalace(extraRows: combined.rows)
        defer { try? FileManager.default.removeItem(at: root) }
        let (kit, handle) = try await PalaceBridgeTests().openEstate()
        let report = try await VaultBridge(kit: kit, adapter: MemPalaceChromaAdapter()).importVault(
            at: root, into: handle, now: PalaceImportTestSupport.fixedNow)
        #expect(report.itemsSkipped == 5)
        #expect(report.drawersWritten == 2)
        #expect(report.drawersUpdated == 0)
        #expect(report.fdcClassified == 0)
        #expect(report.fdcUnclassified == 2)
        #expect(report.tunnelsCreated == 0)
        #expect(report.drawersSkippedUnchanged == 0)
        #expect(report.drawersSkippedTombstoned == 0)
        #expect(report.drawersSkippedPartialWrite == 0)
        #expect(report.enqueuedForEncode == 0)
        #expect(report.fieldsDropped.isEmpty)
        let drawers = try await PalaceBridgeTests().currentDrawersAll(
            kit: kit, handle: handle, now: PalaceImportTestSupport.fixedNow)
        #expect(drawers.count == 2)
        #expect(Set(drawers.map(\.lineageID)) == Set([
            DrawerMapping.lineageID(forStableSourceKey: "entity-normal"),
            DrawerMapping.lineageID(forStableSourceKey: "triple-normal"),
        ]))
        #expect(!drawers.contains { $0.lineageID == DrawerMapping.lineageID(forStableSourceKey: "") })
        let receipts = try await kit.readDiaryEntries(
            in: handle, agentName: VaultBridge.receiptAgentName, now: PalaceImportTestSupport.fixedNow)
        let receipt = try #require(receipts.first { $0.topic == "vault-receipt" })
        let fields = try #require(try JSONSerialization.jsonObject(with: Data(receipt.entry.utf8)) as? [String: Any])
        #expect(fields["itemsSkipped"] as? Int == 5)
    }
}
