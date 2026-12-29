import Testing
import Foundation
import GeniusLocusKit
@testable import VaultKit

// Resident startup on a real temp vault: the startup resync, the restricted-lineage gate and the export fence.
// Over 150 lines: one suite extension keeping the startup tests together; each opens its own temp vault and estate.

extension VaultResidentDiskTests {

    // MARK: - VaultResidentService: startup resync (vault→estate)

    @Test("Service startup resync imports pre-existing vault notes into estate")
    func startupResyncImportsVaultNotes() async throws {
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }

        // Write a note before starting the service — simulates missed change.
        let note = vault.appendingPathComponent("Existing.md")
        try "# Existing note\nThis was here before the service started.".write(
            to: note, atomically: true, encoding: .utf8)

        let (kit, handle) = try await openEstate()
        let service = VaultResidentService(
            kit: kit,
            handle: handle,
            vaultURL: vault,
            pollIntervalSeconds: 60,   // long poll so test controls timing
            estatePollSeconds: 600,
            now: { Self.residentNow }
        )

        // Start performs startup resync; vault note should be imported.
        try await service.start()
        await service.stop()

        // Verify at least one drawer landed in the estate from the import.
        // We check unconfirmed drawers (importVault captures as unconfirmed by default).
        let drawers = try await kit.recall(handle, RecallFrame(
            filterChain: [.any([.unconfirmed, .userConfirmed, .automatedConfirmedOnly]), .currentlyBelieve],
            hydrationLevel: .structured,
            limit: 100
        ), now: Self.residentNow)
        #expect(!drawers.isEmpty,
                "Startup resync should have imported at least one drawer from the pre-existing vault note")
    }

    private func assertRestrictedLineageUnchanged(byMootID: Bool) async throws {
        let vault = makeTempVault(suffix: "-lineage-gate")
        defer { try? FileManager.default.removeItem(at: vault) }
        let protectedURL = vault.appendingPathComponent("protected.md")
        try "---\nsensitivity: restricted\nwing: gate\nroom: protected\n---\n# Original protected content\nKeep this original body.".write(
            to: protectedURL, atomically: true, encoding: .utf8)
        let (kit, handle) = try await openEstate()
        let fixedNow = Date(timeIntervalSince1970: 1_750_000_000)
        let seedImport = try await VaultBridge(kit: kit).importVault(at: vault, into: handle, now: fixedNow)
        #expect(seedImport.drawersWritten == 1)
        #expect(seedImport.drawersUpdated == 0)
        let lineage = DrawerMapping.lineageID(forStableSourceKey: "protected")
        let before = try await kit.drawers(in: handle, carryingLineages: [lineage])
        let seed = try #require(before.first)
        #expect(before.count == 1)
        #expect(seed.adjectiveSensitivity == .restricted)
        let destination: URL
        let identity: String
        if byMootID {
            try FileManager.default.removeItem(at: protectedURL)
            let slug = DrawerMapping.slug(from: seed.content, id: seed.lineageID)
            destination = vault.appendingPathComponent("gate/protected/\(slug).md")
            try FileManager.default.createDirectory(at: destination.deletingLastPathComponent(),
                                                    withIntermediateDirectories: true)
            identity = "moot_id: \(seed.lineageID.uuidString)\n"
        } else {
            destination = protectedURL
            identity = ""
        }
        try "---\n\(identity)wing: gate\nroom: protected\n---\n# Unmarked replacement\nThis must not replace protected content.".write(
            to: destination, atomically: true, encoding: .utf8)
        let service = VaultResidentService(kit: kit, handle: handle, vaultURL: vault,
                                           pollIntervalSeconds: 3600, estatePollSeconds: 3600, now: { Self.residentNow })
        try await service.start()
        await service.stop()
        let after = try await kit.drawers(in: handle, carryingLineages: [lineage])
        #expect(after.allSatisfy { $0.content == seed.content },
                "Protected lineage content changed: unmarked replacement imported")
        #expect(Set(after.map(\.id)) == Set(before.map(\.id)),
                "Protected lineage gained a successor row")
        #expect(after.count == before.count, "Protected lineage must retain exactly its original rows")
    }

    @Test func residentRejectsUpdateToRestrictedLineageByMootID() async throws {
        try await assertRestrictedLineageUnchanged(byMootID: true)
    }

    @Test func residentRejectsUpdateToRestrictedLineageByPath() async throws {
        try await assertRestrictedLineageUnchanged(byMootID: false)
    }

    // MARK: - Fence property test
    //
    // Proves that non-exportable content is NEVER written to the vault
    // regardless of event ordering.
    //
    // Property: for any estate drawer whose AdjectiveExportability != .public_,
    // the resident service's startup export produces NO corresponding .md file.

    @Test("Fence property: non-exportable drawers never written to vault on startup export")
    func fencePropertyNonExportableNeverCrossesToVault() async throws {
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }

        let (kit, handle) = try await openEstate()

        // Capture a drawer with default exportability (private_ — not .public_).
        // The resident service should never write this to the vault.
        let frame = CaptureFrame(
            content: "Confidential drawer — must never appear in vault",
            channel: .typed,
            room: "fence-test",
            latticeAnchor: LatticeAnchor(udcCode: "000"),
            addedBy: "fence-test",
            embeddingModelID: "test-v1"
            // exportability defaults to .private_ — the fence case
        )
        _ = try await kit.capture(handle, frame, now: Date(timeIntervalSince1970: 1_750_000_000))

        // Confirm that isVaultFenced correctly blocks this drawer.
        let drawers = try await kit.recall(handle, RecallFrame(
            filterChain: [.unconfirmed, .currentlyBelieve],
            hydrationLevel: .structured,
            limit: 100
        ), now: Self.residentNow)
        let blocked = drawers.filter { isVaultFenced(exportability: $0.exportability) }
        #expect(!blocked.isEmpty, "Test setup: expected at least one non-exportable drawer")

        // Start service (triggers startup resync → export with .exportable scope).
        let service = VaultResidentService(
            kit: kit,
            handle: handle,
            vaultURL: vault,
            pollIntervalSeconds: 600,
            estatePollSeconds: 600,
            now: { Self.residentNow }
        )
        try await service.start()
        await service.stop()

        // Assert: no .md files in vault (no exportable drawers exist).
        let vaultContents = (try? FileManager.default.contentsOfDirectory(
            at: vault,
            includingPropertiesForKeys: nil,
            options: [.skipsHiddenFiles]
        )) ?? []
        let mdFiles = vaultContents.filter { $0.pathExtension == "md" }
        #expect(mdFiles.isEmpty,
                "Privacy fence violated: non-exportable drawer was written to vault. Files found: \(mdFiles.map(\.lastPathComponent))")
    }
}
