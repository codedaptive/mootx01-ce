import Testing
import Foundation
import CryptoKit
import LocusKit
import GeniusLocusKit
@testable import VaultKit

// The digest-bearing audit receipt (phase 8). The deferred encode enqueue
// (phase 7) needs a provisioned estate; its test is in the integration target.
@Suite("JsonImportBridge enqueue + receipt")
struct JsonImportReceiptTests: JsonImportEstateSuite {

    static let estateOwner = "jsonimportbridge-tests"

    @Test("receipt carries the seed digest and the exact counts")
    func receiptWithDigest() async throws {
        let (kit, handle) = try await openEstate()
        let bridge = JsonImportBridge(kit: kit)
        let now = Date(timeIntervalSince1970: 1_790_000_000)

        let report = try await bridge.importSeed(
            at: Self.fixtureSeedURL, into: handle, now: now)

        // Digest is the SHA-256 of the exact input bytes.
        let data = try Data(contentsOf: Self.fixtureSeedURL)
        let expected = SHA256.hash(data: data).map { String(format: "%02x", $0) }.joined()
        #expect(report.seedSha256 == expected)

        // One receipt in the diary, in the established receipt shape plus
        // seedSha256.
        let receipts = try await kit.readDiaryEntries(
            in: handle, agentName: VaultBridge.receiptAgentName, now: now)
        #expect(receipts.count == 1)
        let receipt = try #require(receipts.first)
        #expect(receipt.topic == "vault-receipt")
        #expect(receipt.filedAt == now)
        #expect(receipt.entry.contains(#""operation":"json-import""#))
        #expect(receipt.entry.contains(#""seedName":"fixture-valid-seed""#))
        #expect(receipt.entry.contains(#""drawersWritten":3"#))
        #expect(receipt.entry.contains(#""factsWritten":2"#))
        #expect(receipt.entry.contains(#""tunnelsCreated":2"#))
        #expect(receipt.entry.contains(#""seedSha256":"\#(expected)""#))
    }

    @Test("a failed import files NO receipt (zero writes includes the diary)")
    func noReceiptOnFailure() async throws {
        let (kit, handle) = try await openEstate()
        let bridge = JsonImportBridge(kit: kit)

        // Occupy r0001's lineage so the lineage-collision refusal fires.
        _ = try await kit.capture(handle, CaptureFrame(
            content: "occupies r0001",
            channel: .importedFile,
            room: "rm",
            latticeAnchor: LatticeAnchor(udcCode: "000"),
            addedBy: "test",
            embeddingModelID: "no-embedding",
            lineageID: DrawerMapping.lineageID(forStableSourceKey: "r0001")), now: Date(timeIntervalSince1970: 1_790_000_000))

        _ = try? await bridge.importSeed(
            at: Self.fixtureSeedURL, into: handle, now: Date(timeIntervalSince1970: 1_790_000_000))

        let receipts = try await kit.readDiaryEntries(
            in: handle, agentName: VaultBridge.receiptAgentName, now: Date(timeIntervalSince1970: 1_790_000_000))
        #expect(receipts.isEmpty)
    }
}
