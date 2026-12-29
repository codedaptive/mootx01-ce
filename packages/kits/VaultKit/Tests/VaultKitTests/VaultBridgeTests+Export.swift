import Testing
import Foundation
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import VaultKit

// VaultBridgeTests: export scopes, the empty-estate export, the >50-drawer export and the end-to-end round trip.
// Over 150 lines: one suite extension keeping the export tests together; each opens its own estate and temp vault.

extension VaultBridgeTests {

    // MARK: - Export scope tests

    @Test("confirmed drawers ARE included in the default .believed scope export")
    func believedScopeIncludesConfirmedDrawers() async throws {
        // Confirmed drawers must not be silently excluded: the .believed scope
        // includes both confirmed and unconfirmed drawers.
        let (kit, handle) = try await openEstate()
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }

        // Import a note (it lands as unconfirmed by default).
        let sourceVault = try seedVault()
        defer { try? FileManager.default.removeItem(at: sourceVault) }
        let mapping = DrawerMapping()
        let bridge = VaultBridge(kit: kit, mapping: mapping)
        // One fixed instant, after the estate's open, for import, mutate and export.
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        _ = try await bridge.importVault(at: sourceVault, into: handle, now: now)

        // Confirm the drawer. `mutate` with `.confirm` moves the
        // confirmation state from unconfirmed → userConfirmed.
        let drawers = try await currentDrawers(kit, handle, now: now)
        let drawer = try #require(drawers.first)
        try await kit.mutate(handle, MutateFrame(rowID: drawer.id, kind: .confirm), now: now)

        // Export with default scope (`.believed`).
        // The confirmed drawer MUST appear in the vault.
        try await bridge.export(estate: handle, to: vault, scope: .believed, now: now)

        // The vault must contain exactly one note.
        #expect(countMDFiles(in: vault) == 1, "confirmed drawer must be exported under .believed scope")
    }

    @Test("unconfirmed scope exports only unconfirmed drawers")
    func unconfirmedScopeExportsOnlyUnconfirmed() async throws {
        let (kit, handle) = try await openEstate()
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }

        let sourceVault = try seedVault()
        defer { try? FileManager.default.removeItem(at: sourceVault) }
        let mapping = DrawerMapping()
        let bridge = VaultBridge(kit: kit, mapping: mapping)
        // One fixed instant, after the estate's open, for import, mutate and export.
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        _ = try await bridge.importVault(at: sourceVault, into: handle, now: now)

        // Confirm the drawer.
        let drawers = try await currentDrawers(kit, handle, now: now)
        let drawer = try #require(drawers.first)
        try await kit.mutate(handle, MutateFrame(rowID: drawer.id, kind: .confirm), now: now)

        // Export with .unconfirmed scope — the confirmed drawer is excluded.
        try await bridge.export(estate: handle, to: vault, scope: .unconfirmed, now: now)

        // After confirmation the drawer is NOT unconfirmed, so it must be absent.
        #expect(countMDFiles(in: vault) == 0, "confirmed drawer must be excluded under .unconfirmed scope")
    }

    // MARK: - Bricked-estate detection

    /// Export of a genuinely empty estate must succeed with 0 notes, not throw
    /// `exportBrickedEstate`. An empty estate has zero drawer rows in storage so
    /// the two-step bricked check (COUNT(*) = 0) short-circuits correctly.
    ///
    /// This test covers the non-bricked zero-note path. The bricked path (COUNT > 0
    /// and unfiltered recall returns 0) needs corrupt rows in storage; PersistenceKit's
    /// cursor tests cover that.
    @Test("export of genuinely empty estate succeeds with 0 notes (not bricked error)")
    func exportOfEmptyEstateSucceedsWithZeroNotes() async throws {
        let (kit, handle) = try await openEstate()
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }

        let mapping = DrawerMapping()
        let bridge = VaultBridge(kit: kit, mapping: mapping)
        // The estate is empty — no drawers captured, no rows in storage.
        // The export must succeed with 0 notes, not throw exportBrickedEstate.
        let report = try await bridge.export(
            estate: handle, to: vault, scope: .believed, now: Date(timeIntervalSince1970: 1_790_000_000))
        #expect(report.notesExported == 0, "empty estate exports 0 notes")
        // COUNT(*) is 0 on an empty estate — the bricked-estate path must not fire.
    }

    // MARK: - Export cap regression: >50 drawers must all be exported

    /// Regression test for an export capped at 50: without an explicit limit, the
    /// GLK overload defaults to 50, so an estate with more than 50 believed drawers
    /// would silently export only the first 50.
    ///
    /// This test builds an estate with 60 believed drawers, exports it, and asserts
    /// that the exported NoteIR count equals the believed-drawer count.
    @Test("export includes ALL believed drawers when estate exceeds 50 (regression: VK-EXPORT-FIX)")
    func exportExceedsDefaultCapOf50() async throws {
        let (kit, handle) = try await openEstate()
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }

        // Capture 60 distinct believed drawers directly via GLK.
        // Room, addedBy, and embeddingModelID are non-empty so I-5 holds.
        let targetCount = 60
        for i in 0..<targetCount {
            let frame = CaptureFrame(
                content: "Drawer number \(i): unique synthetic content for the VK-EXPORT-FIX regression test.",
                channel: .importedFile,
                room: "export-regression",
                latticeAnchor: LatticeAnchor(udcCode: "000"),
                addedBy: "vaultkit-test",
                embeddingModelID: importEmbeddingModelID
            )
            _ = try await kit.capture(handle, frame, now: Date(timeIntervalSince1970: 1_750_000_000 + Double(i)))
        }

        // Verify that we actually have 60 believed drawers before the export.
        // The explicit limit bypasses the GLK overload's default cap of 50; this
        // verifies substrate state, not the overload. The recall instant is after
        // the last capture (1_750_000_059).
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        let believed = try await kit.recall(handle, RecallFrame(
            filterChain: [
                .currentlyBelieve,
                .any([.userConfirmed, .unconfirmed, .automatedConfirmedOnly]),
                .any([.trustworthy, .requiresConfirmation]),
            ],
            hydrationLevel: .bitmapOnly,
            limit: 10_000_000
        ), now: now)
        #expect(believed.count == targetCount, "precondition: 60 believed drawers must be inserted")

        // Export via DrawerMapping.export directly so we can count NoteIRs without
        // writing to disk (the file-system round-trip is tested elsewhere).
        let mapping = DrawerMapping()
        let projection = try await mapping.export(kit: kit, handle: handle, now: now, scope: .believed)

        // Every believed drawer must appear in the export. A 50-cap regression would
        // return at most 50 here.
        #expect(projection.notes.count == believed.count, "export must return all 60 believed drawers (50-cap defect if <60)")
    }

    // MARK: - End-to-end export → import → equivalence

    @Test("export an estate, import the produced vault into a fresh estate, structural equivalence holds")
    func endToEndExportImport() async throws {
        let (kitA, handleA) = try await openEstate()
        let sourceVault = try seedVault()
        let exportVault = makeTempVault()
        defer {
            try? FileManager.default.removeItem(at: sourceVault)
            try? FileManager.default.removeItem(at: exportVault)
        }

        let mapping = DrawerMapping()
        let bridgeA = VaultBridge(kit: kitA, mapping: mapping)
        // One fixed instant, after both estates' open, for import, export and recall.
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        _ = try await bridgeA.importVault(at: sourceVault, into: handleA, now: now)

        // Export estate A to a vault, then import that vault into fresh estate B.
        try await bridgeA.export(estate: handleA, to: exportVault, scope: .believed, now: now)

        let (kitB, handleB) = try await openEstate()
        let bridgeB = VaultBridge(kit: kitB, mapping: mapping)
        let reportB = try await bridgeB.importVault(at: exportVault, into: handleB, now: now)
        #expect(reportB.drawersWritten == 1)

        let drawersA = try await currentDrawers(kitA, handleA, now: now)
        let drawersB = try await currentDrawers(kitB, handleB, now: now)
        // Same number of currently-believed drawers.
        #expect(drawersA.count == drawersB.count)

        // The original content survives the projection (B's content carries
        // A's content; rendering may append the wikilink markup).
        let aContent = try #require(drawersA.first?.content)
        let bContent = try #require(drawersB.first?.content)
        #expect(bContent.contains(aContent))

        // The reference link survives across the round-trip.
        let drawerBNames = try await resolveNames(drawersB.first!, kit: kitB, handle: handleB)
        let refsB = try await kitB.recallTunnels(handleB, wing: drawerBNames.wing)
            .filter { $0.kind == .references }
        #expect(refsB.contains { $0.label == "Benzene" })
    }
}
