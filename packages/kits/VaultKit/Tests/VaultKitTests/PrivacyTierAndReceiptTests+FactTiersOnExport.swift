import Testing
import Foundation
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import VaultKit

// PrivacyTierAndReceiptTests: KG fact tier filtering on export.

extension PrivacyTierAndReceiptTests {

    // MARK: - KG fact tier filtering on export

    @Test("CAND-050: KG facts anchored to a secret drawer do not appear in export output")
    func cand050KGFactsExcludedWithSecretAnchor() async throws {
        let (kit, handle) = try await openEstate()

        // Capture a normal drawer and a secret drawer.
        let normalDrawer = try await kit.capture(handle, CaptureFrame(
            content: "normal drawer content",
            channel: .typed,
            room: "cand050",
            latticeAnchor: LatticeAnchor(udcCode: "000"),
            addedBy: "test",
            embeddingModelID: "test-v1",
            sensitivity: .normal
        ), now: Self.fixedNow)
        let secretDrawer = try await kit.capture(handle, CaptureFrame(
            content: "secret drawer content",
            channel: .typed,
            room: "cand050",
            latticeAnchor: LatticeAnchor(udcCode: "000"),
            addedBy: "test",
            embeddingModelID: "test-v1",
            sensitivity: .secret
        ), now: Self.fixedNow.addingTimeInterval(1))

        // Anchor KG facts to each drawer — one to the normal, one to the secret.
        _ = try await kit.captureKGFact(handle,
            subject: "tag:normal-tag", predicate: "tagged", object: "true",
            sourceDrawerID: normalDrawer.id, now: Self.fixedNow)
        _ = try await kit.captureKGFact(handle,
            subject: "tag:secret-tag", predicate: "tagged", object: "true",
            sourceDrawerID: secretDrawer.id, now: Self.fixedNow)

        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }
        let bridge = VaultBridge(kit: kit)
        let report = try await bridge.export(estate: handle, to: vault, scope: .believed, now: Self.fixedNow)

        // Normal drawer exports (1); secret drawer excluded (1).
        #expect(report.notesExported == 1)
        #expect(report.excludedSecretTier == 1)

        // The tag KG fact anchored to the normal drawer should appear in export
        // (as frontmatter `tags:`). The tag fact anchored to the secret drawer
        // must not appear in any exported markdown.
        let exported = allMarkdown(in: vault)
        #expect(exported.contains("normal-tag"), "normal drawer's tag must appear in export")
        #expect(!exported.contains("secret-tag"),
            "CAND-050 regression: secret-anchored KG fact must not appear in export")
    }

    @Test("fact tiers on export: believed")
    func factTiersOnExportBelieved() async throws {
        try await checkFactTiersOnExport(.believed)
    }

    @Test("fact tiers on export: believed including private")
    func factTiersOnExportBelievedIncludingPrivate() async throws {
        try await checkFactTiersOnExport(.believedIncludingPrivate)
    }

    @Test("fact tiers on export: exportable")
    func factTiersOnExportExportable() async throws {
        try await checkFactTiersOnExport(.exportable)
    }

    @Test("fact tiers on export: confirmed")
    func factTiersOnExportConfirmed() async throws {
        try await checkFactTiersOnExport(.confirmed)
    }

    @Test("fact tiers on export: unconfirmed")
    func factTiersOnExportUnconfirmed() async throws {
        try await checkFactTiersOnExport(.unconfirmed)
    }
}
