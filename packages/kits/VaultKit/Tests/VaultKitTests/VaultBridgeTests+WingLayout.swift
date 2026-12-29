import Testing
import Foundation
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import VaultKit

// VaultBridgeTests: the wing vault layout round trip and hint-drawer export.
// Over 150 lines: one suite extension keeping the wing round-trip and hint-drawer tests together.

extension VaultBridgeTests {

    // MARK: - Wing vault layout round-trip

    /// The wing is the top-level folder; all drawers export under their wing path.
    ///
    /// This test verifies the full round-trip export → vault layout → import:
    ///   1. Export: vault top-level folders == distinct wing names in the estate.
    ///   2. All drawers (including hint drawers) export under `<wing>/<room>/`.
    ///   3. Import: drawer content is preserved; room round-trips via frontmatter.
    ///   4. Wing is restored: each re-imported drawer lands in its original wing,
    ///      not in "Agentic Memory" (the round-trip wiring via CaptureFrame.wing).
    ///   5. Idempotency and tombstone-awareness are preserved (regression guard).
    ///
    /// The multi-wing assertion in Phase 4 is the proof that CaptureFrame.wing is
    /// wired end-to-end: a drawer captured in "User Canon" must re-import into
    /// "User Canon", and a drawer captured in "Personal" must re-import into
    /// "Personal", not both into the default wing.
    @Test("export uses wing as top-level vault folder; import restores non-default wings")
    func wingVaultLayoutRoundTrip() async throws {
        let (kit, handle) = try await openEstate()
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }

        let now = Date(timeIntervalSince1970: 1_750_000_000)

        // Capture two drawers in DIFFERENT wings via the GLK capture seam.
        // CaptureFrame.wing routes each drawer into its named wing at capture time
        // Content is distinct so slug derivation produces stable slugs.
        let userCanonFrame = CaptureFrame(
            content: "# Research Note\nOrganic chemistry primer.",
            channel: .typed,
            room: "chemistry",
            latticeAnchor: LatticeAnchor(udcCode: "540"),
            addedBy: "test",
            embeddingModelID: "none",
            eventTime: now,
            wing: "User Canon"
        )
        let personalFrame = CaptureFrame(
            content: "# Project Plan\nQuarterly roadmap.",
            channel: .typed,
            room: "roadmap",
            latticeAnchor: LatticeAnchor(udcCode: "658"),
            addedBy: "test",
            embeddingModelID: "none",
            eventTime: now,
            wing: "Personal"
        )
        _ = try await kit.capture(handle, userCanonFrame, now: now)
        _ = try await kit.capture(handle, personalFrame, now: now.addingTimeInterval(1))

        // Precondition: verify drawers landed in their respective wings. The recall
        // runs at the second capture's instant.
        let capturedDrawers = try await currentDrawers(kit, handle, now: now.addingTimeInterval(1))
        let capturedNodeNames = try await resolveNames(capturedDrawers, kit: kit, handle: handle)
        let capturedWings = Set(capturedDrawers.compactMap { capturedNodeNames[$0.parentNodeId]?.wing })
        #expect(capturedWings.contains("User Canon"), "precondition: drawer must land in 'User Canon' wing")
        #expect(capturedWings.contains("Personal"), "precondition: drawer must land in 'Personal' wing")

        // Export the estate. Two distinct wings → two top-level vault folders.
        let mapping = DrawerMapping()
        let bridge = VaultBridge(kit: kit, mapping: mapping)
        // The default scope is `.exportable`; this wing-folder
        // round-trip validates believed-tier export, so it passes `.believed`.
        let exportReport = try await bridge.export(estate: handle, to: vault, scope: .believed, now: now)
        #expect(exportReport.notesExported == 2, "both drawers must be exported")

        // --- Vault layout assertions ---
        //
        // Each wing must appear as a top-level folder in the vault.
        let fm = FileManager.default
        let topContents = try fm.contentsOfDirectory(
            at: vault, includingPropertiesForKeys: [.isDirectoryKey], options: [.skipsHiddenFiles])
        let topDirs = try topContents.filter {
            let v = try $0.resourceValues(forKeys: [.isDirectoryKey])
            return v.isDirectory == true
        }.map { $0.lastPathComponent }

        #expect(topDirs.contains("User Canon"),
                "vault must have a top-level 'User Canon' folder (wing = top-level folder)")
        #expect(topDirs.contains("Personal"),
                "vault must have a top-level 'Personal' folder (wing = top-level folder)")

        // Root-level MD files must only be OKF nav files (index.md, log.md) — no notes.
        let allMD = try fm.contentsOfDirectory(
            at: vault, includingPropertiesForKeys: nil, options: [])
            .filter { $0.pathExtension == "md" }
        let rootNotes = allMD.map { $0.deletingPathExtension().lastPathComponent }
            .filter { $0 != "index" && $0 != "log" }
        #expect(rootNotes.isEmpty, "no note files at vault root — all notes must live under a wing folder")

        // Notes under each wing folder sit in <wing>/<room>/ subfolders.
        let userCanonURL = vault.appendingPathComponent("User Canon", isDirectory: true)
        let userCanonSubdirs = try fm.contentsOfDirectory(
            at: userCanonURL, includingPropertiesForKeys: [.isDirectoryKey], options: [.skipsHiddenFiles])
            .filter { (try? $0.resourceValues(forKeys: [.isDirectoryKey]).isDirectory) == true }
            .map { $0.lastPathComponent }
        #expect(userCanonSubdirs.contains("chemistry"),
                "room 'chemistry' must be a subfolder under 'User Canon'")

        let personalURL = vault.appendingPathComponent("Personal", isDirectory: true)
        let personalSubdirs = try fm.contentsOfDirectory(
            at: personalURL, includingPropertiesForKeys: [.isDirectoryKey], options: [.skipsHiddenFiles])
            .filter { (try? $0.resourceValues(forKeys: [.isDirectoryKey]).isDirectory) == true }
            .map { $0.lastPathComponent }
        #expect(personalSubdirs.contains("roadmap"),
                "room 'roadmap' must be a subfolder under 'Personal'")

        // --- Multi-wing import round-trip (the proof CaptureFrame.wing is wired) ---
        //
        // Import the vault into a FRESH estate. Each drawer must land in its
        // original wing — not in "Agentic Memory" (the defaultWingName).
        let (kit2, handle2) = try await openEstate()
        let bridge2 = VaultBridge(kit: kit2, mapping: mapping)
        let importReport = try await bridge2.importVault(at: vault, into: handle2, now: now)
        #expect(importReport.drawersWritten == 2, "import must write both drawers from the wing-layout vault")
        #expect(importReport.drawersUpdated == 0)
        #expect(importReport.itemsSkipped == 0)

        // Each drawer must be in its ORIGINAL wing. Without CaptureFrame.wing routed
        // through makeCaptureFrame, both would land in "Agentic Memory".
        let drawers2 = try await currentDrawers(kit2, handle2, now: now)
        let importedNodeNames = try await resolveNames(drawers2, kit: kit2, handle: handle2)
        let importedWings = Set(drawers2.compactMap { importedNodeNames[$0.parentNodeId]?.wing })
        #expect(importedWings.contains("User Canon"),
                "wing round-trip: 'User Canon' drawer must re-import into 'User Canon', not defaultWingName")
        #expect(importedWings.contains("Personal"),
                "wing round-trip: 'Personal' drawer must re-import into 'Personal', not defaultWingName")
        #expect(!importedWings.contains("Agentic Memory"),
                "wing round-trip: no drawer must land in 'Agentic Memory' — each has an explicit wing")

        // Room round-trips via frontmatter `room:` key (priority 1 in makeCaptureFrame).
        let rooms2 = Set(drawers2.compactMap { importedNodeNames[$0.parentNodeId]?.room })
        #expect(rooms2.contains("chemistry"), "round-trip: room 'chemistry' must be preserved via frontmatter")
        #expect(rooms2.contains("roadmap"), "round-trip: room 'roadmap' must be preserved via frontmatter")

        // Content is preserved across the round-trip.
        let contents2 = drawers2.map(\.content)
        #expect(contents2.contains { $0.contains("Research Note") },
                "round-trip: User Canon drawer content must be preserved")
        #expect(contents2.contains { $0.contains("Project Plan") },
                "round-trip: Personal drawer content must be preserved")

        // --- Idempotency: re-import must be a no-op (skippedUnchanged) ---
        let reimportReport = try await bridge2.importVault(at: vault, into: handle2, now: now)
        #expect(reimportReport.drawersWritten == 0, "re-import into same estate must not write new drawers (idempotency)")
        #expect(reimportReport.drawersSkippedUnchanged == 2, "re-import must count both drawers as skipped-unchanged")
    }

    // MARK: - Hint-drawer export: hint drawers are normal vault entries

    /// Hint drawers (AI_Charter_Hint room) are normal drawers — they export and
    /// import like any other drawer. A provisioned estate with 7 hint drawers + 1
    /// user note must export all 8 as NoteIR entries; the AI_Charter_Hint folder
    /// appears in the vault tree; importing into a fresh estate writes all 8 drawers.
    ///
    /// This exercises hint drawers in the believed export scope and verifies
    /// that the imported hints are recalled in the target estate.
    @Test("Hint-drawer export: hint drawers (AI_Charter_Hint room) export and import as normal drawers")
    func exportIncludesHintDrawers() async throws {
        let now = Date(timeIntervalSince1970: 1_750_000_000)
        let expectedWingCount = LocusKit.defaultWings.count // 7
        let expectedTotal = expectedWingCount + 1           // 7 hints + 1 user note

        // Provision all 7 hints without a corpus: export needs rows, not semantic indexes.
        let kit1 = GeniusLocusKit()
        let owner1 = OwnerCredentials(ownerIdentifier: "hint-export-source")
        let storage1 = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        let state1 = try await EstateDatabaseClassifier.classify(storage: storage1)
        let token1: NewEstateDatabase? = if case let .new(new) = state1 { new } else { nil }
        let newDatabase1 = try #require(token1, "a fresh InMemory storage classifies as new, got \(state1)")
        let params = EstateProvisionParams(
            estateName: "HintExportSource",
            kind: .locusOnly,
            zoomWindowLow: 0,
            zoomWindowHigh: 999,
            frameworkProfile: "Test",
            syncMode: .none,
            lifetime: .ephemeral
        )
        let handle1 = try await kit1.provision(newDatabase: newDatabase1, storage: storage1, owner: owner1, params: params, now: now)

        // Capture one user-content drawer alongside the 7 hint drawers.
        let userFrame = CaptureFrame(
            content: "A regular user note for hint-export test.",
            channel: .typed,
            room: "notes",
            latticeAnchor: LatticeAnchor(udcCode: "000"),
            addedBy: "test",
            embeddingModelID: "none",
            eventTime: now
        )
        _ = try await kit1.capture(handle1, userFrame, mode: .regular, now: now)

        // Export to a temp vault — all believed drawers including hints.
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }
        let bridge1 = VaultBridge(kit: kit1, mapping: DrawerMapping())
        let exportReport = try await bridge1.export(estate: handle1, to: vault, scope: .believed, now: now)

        // All 8 drawers (7 hints + 1 user note) must be in the export.
        #expect(exportReport.notesExported == expectedTotal,
                "hint-export: export must include \(expectedTotal) entries (7 hint drawers + 1 user note); got \(exportReport.notesExported)")

        // The AI_Charter_Hint folder must appear in the vault tree.
        let vaultContents = FileManager.default.enumerator(
            at: vault,
            includingPropertiesForKeys: [.isRegularFileKey],
            options: [.skipsHiddenFiles]
        )?.allObjects as? [URL] ?? []
        let hintFiles = vaultContents.filter { $0.pathComponents.contains(LocusKit.hintRoom) }
        #expect(!hintFiles.isEmpty,
                "hint-export: vault must contain AI_Charter_Hint folder/files (hint drawers are normal entries)")

        // --- Import vault into a fresh (non-provisioned) estate ---
        let kit2 = GeniusLocusKit()
        let owner2 = OwnerCredentials(ownerIdentifier: "hint-export-target")
        let storage2 = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage2, owner: owner2, now: now)
        let handle2 = try await kit2.open(storage: storage2, owner: owner2, now: now)

        let bridge2 = VaultBridge(kit: kit2, mapping: DrawerMapping())
        let importReport = try await bridge2.importVault(at: vault, into: handle2, now: now)

        // All 8 drawers must be written (hints are not filtered on import).
        #expect(importReport.drawersWritten == expectedTotal,
                "hint-import: all \(expectedTotal) drawers (7 hints + 1 user note) must be written into the fresh estate")

        // Hint drawers appear in recall — they are normal drawers.
        let recalled = try await kit2.recall(handle2, RecallFrame(
            filterChain: [
                .currentlyBelieve,
                .any([.userConfirmed, .unconfirmed, .automatedConfirmedOnly]),
                .any([.trustworthy, .requiresConfirmation])
            ],
            hydrationLevel: .full,
            limit: 1_000_000
        ), now: now)
        let hintRecalled = recalled.filter { $0.addedBy == LocusKit.hintAddedBy }
        #expect(hintRecalled.count == expectedWingCount,
                "hint-import: \(expectedWingCount) hint drawers must appear in recall; got \(hintRecalled.count)")
    }
}
