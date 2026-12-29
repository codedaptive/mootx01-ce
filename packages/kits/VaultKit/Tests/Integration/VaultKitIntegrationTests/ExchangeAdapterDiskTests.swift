import Testing
import Foundation
import LocusKit
import GeniusLocusKit
@testable import VaultKit
import VaultKitTestSupport

// ExchangeAdapter tests that write export files to temp directories: the
// write-side round trips, directory creation, the bridge → adapter export
// path with its tier filtering and receipt. Each test removes the temp
// directory it creates.

@Suite("ExchangeAdapter disk")
struct ExchangeAdapterDiskTests {

    /// Path of the shared golden fixture in `Tests/VaultKitTests/Fixtures`,
    /// resolved relative to this source file so no Package.swift resource
    /// processing is needed.
    static var fixtureURL: URL {
        URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .appendingPathComponent("VaultKitTests/Fixtures/exchange_export_golden.json")
    }

    /// A scratch file URL inside a fresh temporary directory. The helper does
    /// not remove that directory; each caller removes
    /// `url.deletingLastPathComponent()` in a `defer` placed right after the call.
    private func tempExportURL(_ file: String = "golden-palace.json") throws -> URL {
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("vk-export-01-\(UUID().uuidString)")
        return dir.appendingPathComponent(file)
    }

    @Test("round-trip: toIR(fromIR(x)) == x over the golden fixture notes")
    func roundTripGoldenFixture() throws {
        let adapter = ExchangeAdapter()
        let notes = try adapter.toIR(vaultURL: Self.fixtureURL)
        let out = try tempExportURL()
        defer { try? FileManager.default.removeItem(at: out.deletingLastPathComponent()) }
        try adapter.fromIR(notes, to: out)
        let reread = try adapter.toIR(vaultURL: out)
        #expect(reread == notes)
    }

    @Test("round-trip: generated format-representable notes survive unchanged")
    func roundTripGeneratedNotes() throws {
        let adapter = ExchangeAdapter()
        // Format-representable fields only: id, content (single markdown
        // block), tags, facts, pathComponents (originalPath = joined view),
        // scope, kind. Includes unicode, slashes, and quotes in content.
        let generated = [
            NoteIR(
                stableSourceKey: "gen-001",
                body: [Block(kind: "markdown", text: "Slash /path/ and \"quotes\" and ünïcödé ✓")],
                tags: ["a", "b"],
                originalPath: "x/y",
                facts: [
                    FactIR(subject: "s", predicate: "p", object: "o"),
                    FactIR(subject: "s2", predicate: "p2", object: "o2",
                           validFrom: "2024-01-02T03:04:05.000Z",
                           validTo: "2025-01-02T03:04:05.000Z",
                           confidence: 0.5),
                ],
                pathComponents: ["x", "y"],
                scope: ["userId": "u-1", "agentId": "ag-2"],
                kind: "journal"
            ),
            NoteIR(
                stableSourceKey: "gen-000-flat",
                body: [Block(kind: "markdown", text: "flat legacy shape")]
            ),
        ]
        let out = try tempExportURL("generated.json")
        defer { try? FileManager.default.removeItem(at: out.deletingLastPathComponent()) }
        try adapter.fromIR(generated, to: out)
        let reread = try adapter.toIR(vaultURL: out)
        // toIR returns sorted by stableSourceKey; compare against the
        // same canonical order.
        #expect(reread == generated.sorted { $0.stableSourceKey < $1.stableSourceKey })
    }

    @Test("fromIR derives the corpus name from the destination filename")
    func fromIRDerivesNameFromFilename() throws {
        let adapter = ExchangeAdapter()
        let out = try tempExportURL("my-estate.json")
        defer { try? FileManager.default.removeItem(at: out.deletingLastPathComponent()) }
        try adapter.fromIR([NoteIR(stableSourceKey: "n1", body: [Block(text: "x")])], to: out)
        let decoded = try adapter.decode(Data(contentsOf: out))
        #expect(decoded.name == "my-estate")
    }

    @Test("fromIR creates intermediate directories and writes deterministically")
    func fromIRCreatesDirectoriesAndIsDeterministic() throws {
        let adapter = ExchangeAdapter()
        let notes = try adapter.toIR(vaultURL: Self.fixtureURL)
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent("vk-export-01-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: root) }
        let dir = root.appendingPathComponent("deep/nested")
        let out = dir.appendingPathComponent("palace.json")
        try adapter.fromIR(notes, to: out)
        let firstBytes = try Data(contentsOf: out)
        try FileManager.default.removeItem(at: out)
        // Same notes in reversed order: identical bytes (canonical sort).
        try adapter.fromIR(notes.reversed(), to: out)
        let secondBytes = try Data(contentsOf: out)
        #expect(firstBytes == secondBytes)
    }

    // MARK: - End-to-end: bridge → adapter write side
    // The tier machinery exercised through the write side:
    // VaultBridge.export filters tiers and writes the receipt BEFORE the
    // adapter sees notes; the adapter serializes exactly what it is handed.

    /// Fixed operation instant so receipt assertions are deterministic.
    private static let fixedNow = Date(timeIntervalSince1970: 1_765_000_000)

    /// Capture the shared four-drawer tier corpus (same content strings
    /// as `PrivacyTierAndReceiptTests`).
    private func captureTierCorpus(_ kit: GeniusLocusKit, _ handle: EstateHandle) async throws {
        let tiers: [(String, AdjectiveSensitivity)] = [
            ("normal note", .normal),
            ("elevated note", .elevated),
            ("restricted note", .restricted),
            ("secret note", .secret),
        ]
        for (index, (content, sensitivity)) in tiers.enumerated() {
            _ = try await kit.capture(handle, CaptureFrame(
                content: content,
                channel: .typed,
                room: "tiers",
                latticeAnchor: LatticeAnchor(udcCode: "000"),
                addedBy: "exchange-export-tests",
                embeddingModelID: "test-v1",
                sensitivity: sensitivity
            ), now: Self.fixedNow.addingTimeInterval(Double(index)))
        }
    }

    @Test("bridge export through the write side: secret never present, private absent by default, receipt written")
    func bridgeExportEnforcesTiersAndWritesReceipt() async throws {
        let (kit, handle) = try await ExchangeAdapterTestSupport.openEstate()
        try await captureTierCorpus(kit, handle)
        let out = FileManager.default.temporaryDirectory
            .appendingPathComponent("vk-export-01-\(UUID().uuidString)")
            .appendingPathComponent("estate.json")
        defer { try? FileManager.default.removeItem(at: out.deletingLastPathComponent()) }

        let bridge = VaultBridge(kit: kit, adapter: ExchangeAdapter())
        // The default scope is `.exportable`; this test checks the believed-tier
        // write path, so it passes `.believed` explicitly.
        let report = try await bridge.export(estate: handle, to: out, scope: .believed, now: Self.fixedNow)

        // Tier partition flows through unchanged.
        #expect(report.notesExported == 2)
        #expect(report.excludedPrivateTier == 1)
        #expect(report.excludedSecretTier == 1)
        #expect(report.scope == .believed)

        // The written document is the external tool's export shape: it
        // decodes through the adapter's own read side, and the document
        // text carries no excluded-tier content anywhere (body, facts,
        // keys — nothing).
        let document = try #require(String(data: Data(contentsOf: out), encoding: .utf8))
        #expect(document.contains("normal note"))
        #expect(document.contains("elevated note"))
        #expect(!document.contains("restricted note"))
        #expect(!document.contains("secret note"))
        let reread = try ExchangeAdapter().toIR(vaultURL: out)
        #expect(reread.count == 2)

        // The audit receipt landed in the estate diary.
        let receipts = try await kit.readDiaryEntries(
            in: handle, agentName: VaultBridge.receiptAgentName, now: Self.fixedNow)
        #expect(receipts.count == 1)
        let receipt = try #require(receipts.first)
        #expect(receipt.filedAt == Self.fixedNow)
        #expect(receipt.entry.contains(#""operation":"vault-export""#))
        #expect(receipt.entry.contains(#""notesExported":2"#))
        #expect(receipt.entry.contains(#""excludedSecretTier":1"#))
        #expect(receipt.entry.contains(#""excludedPrivateTier":1"#))
    }

    @Test("bridge export with explicit private opt-in scope: restricted present, secret still never")
    func bridgeExportPrivateOptInThroughWriteSide() async throws {
        let (kit, handle) = try await ExchangeAdapterTestSupport.openEstate()
        try await captureTierCorpus(kit, handle)
        let out = FileManager.default.temporaryDirectory
            .appendingPathComponent("vk-export-01-\(UUID().uuidString)")
            .appendingPathComponent("estate.json")
        defer { try? FileManager.default.removeItem(at: out.deletingLastPathComponent()) }

        let bridge = VaultBridge(kit: kit, adapter: ExchangeAdapter())
        let report = try await bridge.export(
            estate: handle, to: out, scope: .believedIncludingPrivate, now: Self.fixedNow)

        #expect(report.notesExported == 3)
        #expect(report.excludedPrivateTier == 0)
        #expect(report.excludedSecretTier == 1)

        let document = try #require(String(data: Data(contentsOf: out), encoding: .utf8))
        #expect(document.contains("restricted note"))
        #expect(!document.contains("secret note"))
    }
}
