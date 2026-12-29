import Testing
import Foundation
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import VaultKit

// PrivacyTierAndReceiptTests: the diary receipts that export and import write.

extension PrivacyTierAndReceiptTests {

    // MARK: - Receipts

    @Test("export writes exactly one diary receipt with accurate counts and caller-supplied now")
    func exportWritesOneReceipt() async throws {
        let (kit, handle) = try await openEstate()
        try await captureTierCorpus(kit, handle)
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }

        let bridge = VaultBridge(kit: kit)
        _ = try await bridge.export(estate: handle, to: vault, scope: .believed, now: Self.fixedNow)

        let receipts = try await kit.readDiaryEntries(
            in: handle, agentName: VaultBridge.receiptAgentName, now: Self.fixedNow)
        #expect(receipts.count == 1)
        let receipt = try #require(receipts.first)
        #expect(receipt.filedAt == Self.fixedNow)
        #expect(receipt.topic == "vault-receipt")
        #expect(receipt.entry.contains(#""operation":"vault-export""#))
        #expect(receipt.entry.contains(#""scope":"believed""#))
        #expect(receipt.entry.contains(#""notesExported":2"#))
        #expect(receipt.entry.contains(#""excludedSecretTier":1"#))
        #expect(receipt.entry.contains(#""excludedPrivateTier":1"#))
        // Spec § 5.6 decode: migration event, info severity, migration-tool actor.
        #expect(receipt.eventClass == .migration)
        #expect(receipt.severity == .info)
        #expect(receipt.actorClass == .migrationTool)
    }

    @Test("import writes exactly one diary receipt with accurate counts")
    func importWritesOneReceipt() async throws {
        let (kit, handle) = try await openEstate()
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }
        try write(
            """
            ---
            room: research
            ---
            A note that arrives.
            """,
            to: vault.appendingPathComponent("research/arrival.md"))

        let bridge = VaultBridge(kit: kit, mapping: DrawerMapping())
        _ = try await bridge.importVault(at: vault, into: handle, now: Self.fixedNow)

        let receipts = try await kit.readDiaryEntries(
            in: handle, agentName: VaultBridge.receiptAgentName, now: Self.fixedNow)
        #expect(receipts.count == 1)
        let receipt = try #require(receipts.first)
        #expect(receipt.filedAt == Self.fixedNow)
        #expect(receipt.entry.contains(#""operation":"vault-import""#))
        #expect(receipt.entry.contains(#""drawersWritten":1"#))
        #expect(receipt.entry.contains(#""drawersUpdated":0"#))
        #expect(receipt.entry.contains(#""itemsSkipped":0"#))
        #expect(receipt.eventClass == .migration)
    }

    @Test("import receipt carries drawersSkippedPartialWrite between tunnelsCreated and occurredAt")
    func importReceiptCarriesDrawersSkippedPartialWrite() async throws {
        // Pins the key order of Swift's own import receipt. The Rust port writes the same canonical JSON and pins it in its own test.
        let (kit, handle) = try await openEstate()
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }
        try write(
            """
            ---
            room: research
            ---
            A note that arrives.
            """,
            to: vault.appendingPathComponent("research/arrival.md"))

        let bridge = VaultBridge(kit: kit, mapping: DrawerMapping())
        _ = try await bridge.importVault(at: vault, into: handle, now: Self.fixedNow)

        let receipts = try await kit.readDiaryEntries(
            in: handle, agentName: VaultBridge.receiptAgentName, now: Self.fixedNow)
        #expect(receipts.count == 1)
        let receipt = try #require(receipts.first)
        #expect(receipt.entry.contains(#""drawersSkippedPartialWrite":0"#))
        #expect(receipt.entry.contains(#""tunnelsCreated":0,"drawersSkippedPartialWrite":0,"occurredAt":""#))
    }

    @Test("each run writes its own receipt — two exports, two receipts")
    func receiptsAccumulatePerRun() async throws {
        let (kit, handle) = try await openEstate()
        try await captureTierCorpus(kit, handle)
        let bridge = VaultBridge(kit: kit)
        for _ in 0..<2 {
            let vault = makeTempVault()
            defer { try? FileManager.default.removeItem(at: vault) }
            _ = try await bridge.export(estate: handle, to: vault, scope: .believed, now: Self.fixedNow)
        }
        let receipts = try await kit.readDiaryEntries(
            in: handle, agentName: VaultBridge.receiptAgentName, now: Self.fixedNow)
        #expect(receipts.count == 2)
    }
}
