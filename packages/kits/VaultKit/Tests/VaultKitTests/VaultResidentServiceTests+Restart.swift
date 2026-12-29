import Testing
import Foundation
import GeniusLocusKit
@testable import VaultKit

// VaultResidentService restart classification tests: changes made while the service was stopped.
// Over 150 lines: one suite extension keeping the restart cases together; some stop, change and restart the service; the K-543 cases add an unreadable startup note.

extension VaultResidentServiceTests {

    // MARK: - Restart classification (changes made while the service was stopped)
    //
    // S-35 classifies unstamped notes against estate rows. S-36 uses a usable manifest
    // stamp to detect changes on both sides across a restart and record the conflict.
    // Each test stops the service, makes changes, and starts it on the same estate and vault.

    /// A vault edit made while stopped, with the estate unchanged since the last sync, is a
    /// vault-only change. The startup import takes it, the startup export does not overwrite
    /// it first, and no conflict is recorded.
    @Test("Restart: a vault edit made while stopped imports at the next start with no conflict")
    func restartImportsVaultEditMadeWhileStopped() async throws {
        try await withResidentGate(now: Self.residentNow) { service, kit, handle, vault in
            let (lineageID, noteURL) = try await seedAndExportGate(kit, handle, service, vault: vault)
            await service.stop()
            try editVaultGateBody(noteURL, to: Self.gateVaultEdit)
            try await service.start()

            let believed = try await believedGateContents(kit, handle, lineageID: lineageID, now: Self.residentNow)
            #expect(believed == [Self.gateDocument(Self.gateVaultEdit)],
                    "The vault edit made while stopped must import at start. Believed: \(believed)")
            let vaultText = readVaultNote(noteURL)
            #expect(vaultText.contains(Self.gateVaultEdit),
                    "The startup export must not overwrite the vault edit before it is imported. Vault note: \(vaultText)")
            #expect(await service.pendingConflicts.isEmpty,
                    "A vault-only edit made while stopped is not a conflict")
        }
    }

    /// An estate edit made while stopped, with the vault text still equal to a superseded
    /// row, is an estate-only change. The startup import skips the note, the startup export
    /// writes the estate version, and no conflict is recorded.
    @Test("Restart: an agent edit made while stopped survives the startup resync and is exported")
    func restartExportsAgentEditMadeWhileStopped() async throws {
        try await withResidentGate(now: Self.residentNow) { service, kit, handle, vault in
            let (lineageID, noteURL) = try await seedAndExportGate(kit, handle, service, vault: vault)
            await service.stop()
            _ = try await captureGateDrawer(kit, handle, body: Self.gateEstateEdit, lineageID: lineageID, now: Date(timeIntervalSince1970: 1_750_000_001))
            try #require(readVaultNote(noteURL).contains(Self.gateOriginalBody),
                         "Setup: the stopped service must leave the vault note untouched")
            try await service.start()

            let believed = try await believedGateContents(kit, handle, lineageID: lineageID, now: Self.residentNow)
            #expect(believed == [Self.gateDocument(Self.gateEstateEdit)],
                    "The estate edit made while stopped must survive the startup import. Believed: \(believed)")
            let vaultText = readVaultNote(noteURL)
            #expect(vaultText.contains(Self.gateEstateEdit),
                    "The startup export must write the estate edit to the vault. Vault note: \(vaultText)")
            #expect(!vaultText.contains(Self.gateOriginalBody),
                    "The superseded body must not survive the startup export. Vault note: \(vaultText)")
            #expect(await service.pendingConflicts.isEmpty,
                    "An estate-only edit made while stopped is not a conflict")
        }
    }

    /// S-36: a stamped double change records the conflict and writes the estate version back.
    @Test("Restart: a stamped double change records a conflict and keeps the estate version")
    func restartRecordsConflictWhenBothChangedWithStamp() async throws {
        try await withResidentGate(now: Self.residentNow) { service, kit, handle, vault in
            let (lineageID, noteURL) = try await seedAndExportGate(kit, handle, service, vault: vault)
            await service.stop()
            try editVaultGateBody(noteURL, to: Self.gateVaultEdit)
            _ = try await captureGateDrawer(kit, handle, body: Self.gateEstateEdit, lineageID: lineageID, now: Date(timeIntervalSince1970: 1_750_000_001))
            try await service.start()

            let believed = try await believedGateContents(kit, handle, lineageID: lineageID, now: Self.residentNow)
            #expect(believed == [Self.gateDocument(Self.gateEstateEdit)])
            let conflicts = await service.pendingConflicts
            #expect(conflicts.count == 1)
            #expect(conflicts.first?.lineageID == lineageID)
            #expect(conflicts.first?.estateContent == Self.gateDocument(Self.gateEstateEdit))
            let vaultText = readVaultNote(noteURL)
            #expect(vaultText.contains(Self.gateEstateEdit))
            #expect(!vaultText.contains(Self.gateVaultEdit))
        }
    }

    /// Shared setup for the K-543 tests. The service stops, the gate lineage is edited while
    /// it is stopped, and a second vault note becomes unreadable before start(). The startup
    /// import throws on that note before it imports anything, so the startup export is
    /// deferred and the gate note keeps its superseded text. Returns the unreadable note's
    /// URL. The gate note itself is never made unreadable, because its text is under test.
    private func restartWithUnreadableStartupNote(
        _ service: VaultResidentService, _ kit: GeniusLocusKit, _ handle: EstateHandle,
        lineageID: UUID, noteURL: URL, vault: URL
    ) async throws -> URL {
        await service.stop()
        _ = try await captureGateDrawer(kit, handle, body: Self.gateEstateEdit, lineageID: lineageID, now: Date(timeIntervalSince1970: 1_750_000_001))
        let unreadableURL = vault.appendingPathComponent("offline.md")
        files.write("Offline vault note.", to: unreadableURL)
        files.setUnreadable(true, unreadableURL)
        try await service.start()
        try #require(readVaultNote(noteURL).contains(Self.gateOriginalBody),
                     "Setup: the failed startup import must defer the startup export, so the vault note keeps its text")
        let believed = try await believedGateContents(kit, handle, lineageID: lineageID, now: Self.residentNow)
        try #require(believed == [Self.gateDocument(Self.gateEstateEdit)],
                     "Setup: the failed startup import must import nothing. Believed: \(believed)")
        return unreadableURL
    }

    /// The K-543 expectations, checked after the vault is readable again and an import and
    /// export have run. The estate edit made while stopped is believed and written to the
    /// vault. The superseded body is neither believed nor left in the vault note.
    private func expectEstateEditSurvivesRecovery(
        _ kit: GeniusLocusKit, _ handle: EstateHandle, lineageID: UUID, noteURL: URL
    ) async throws {
        let believed = try await believedGateContents(kit, handle, lineageID: lineageID, now: Self.residentNow)
        #expect(believed == [Self.gateDocument(Self.gateEstateEdit)],
                "A superseded vault body must not import over the estate edit made while stopped. Believed: \(believed)")
        let vaultText = readVaultNote(noteURL)
        #expect(vaultText.contains(Self.gateEstateEdit),
                "The export must write the estate edit to the vault. Vault note: \(vaultText)")
        #expect(!vaultText.contains(Self.gateOriginalBody),
                "The superseded body must not survive the export. Vault note: \(vaultText)")
    }

    /// K-543, retry path. A failed startup import keeps its full-vault scope, and the next
    /// export retries that scope. The retry is the startup import again, so it classifies
    /// the gate note the same way (S-35): a body equal to a superseded row waits for export.
    @Test("Restart: a failed startup import's export retry does not import a superseded vault body (K-543, retry path)")
    func restartRetryDoesNotImportSupersededVaultBody() async throws {
        try await withResidentGate(now: Self.residentNow) { service, kit, handle, vault in
            let (lineageID, noteURL) = try await seedAndExportGate(kit, handle, service, vault: vault)
            let unreadableURL = try await restartWithUnreadableStartupNote(
                service, kit, handle, lineageID: lineageID, noteURL: noteURL, vault: vault
            )
            // Restoring access changes permissions only: no new mtime, so the watcher reports no delta.
            files.setUnreadable(false, unreadableURL)
            await service.exportEstateNow()
            try await expectEstateEditSurvivesRecovery(kit, handle, lineageID: lineageID, noteURL: noteURL)
        }
    }

    /// K-543, watcher path. A watcher import that follows a failed startup import takes over
    /// the full-vault scope, so it classifies the gate note the same way as the startup import.
    @Test("Restart: a watcher import during a failed startup import does not import a superseded vault body (K-543, watcher path)")
    func restartWatcherImportDoesNotImportSupersededVaultBody() async throws {
        try await withResidentGate(now: Self.residentNow) { service, kit, handle, vault in
            let (lineageID, noteURL) = try await seedAndExportGate(kit, handle, service, vault: vault)
            let unreadableURL = try await restartWithUnreadableStartupNote(
                service, kit, handle, lineageID: lineageID, noteURL: noteURL, vault: vault
            )
            files.setUnreadable(false, unreadableURL)
            let unrelatedURL = vault.appendingPathComponent("unrelated.md")
            files.write("Unrelated vault note.", to: unrelatedURL)
            await service.checkVaultNow()
            // The watcher delta is the new note alone. The import must run, or the export below
            // is deferred and the expectations would fail for a reason other than the import.
            let unrelated = try await believedGateContents(
                kit, handle, lineageID: DrawerMapping.lineageID(forStableSourceKey: "unrelated"),
                now: Self.residentNow
            )
            try #require(unrelated == ["Unrelated vault note."],
                         "Setup: the watcher import must run and import the new note. Believed: \(unrelated)")
            await service.exportEstateNow()
            try await expectEstateEditSurvivesRecovery(kit, handle, lineageID: lineageID, noteURL: noteURL)
        }
    }

    /// Control, K-543, export retry path. Both notes enter a failed non-startup batch,
    /// which aborts before importing the gate note. Its lineage is then captured twice
    /// while exports are deferred, so it has no baseline and its vault body is superseded.
    /// Restoring permissions creates no watcher delta: the export retries the failed scope
    /// as an ordinary import, without startup classification, and the vault body imports.
    @Test("Control: a retry after a failed later import imports a vault body equal to a superseded row (K-543)")
    func restartControlLaterFailureRetryImportsWithoutClassification() async throws {
        try await withResidentGate(now: Self.residentNow) { service, kit, handle, vault in
            _ = try await seedAndExportGate(kit, handle, service, vault: vault)
            let firstBody = "Later lineage first body."
            let secondBody = "Later lineage second body."
            let laterLineage = UUID()
            // Create the gate note before the failing poll so its path is in the failed scope.
            let laterNoteURL = vault.appendingPathComponent(gateNotePath(lineageID: laterLineage))
            files.write("---\nmoot_id: \(laterLineage.uuidString)\nwing: gate\nroom: conflicts\n---\n"
                        + Self.gateDocument(firstBody), to: laterNoteURL)
            let laterURL = vault.appendingPathComponent("later.md")
            files.write("Later vault note.", to: laterURL)
            files.setUnreadable(true, laterURL)
            try #require(await service.checkVaultNow() == ReconcileReport())
            let failedRows = try await kit.drawers(in: handle, carryingLineages: [laterLineage])
            try #require(failedRows.isEmpty,
                         "Setup: the unreadable note must abort the batch before the gate note imports")
            try #require(await service.exportEstateNow() == ReconcileReport(),
                         "An unreadable later vault note must defer the export")

            // A new lineage, superseded once: v1 is the superseded row and v2 is believed.
            // Nothing exports it, so it has no baseline.
            _ = try await captureGateDrawer(kit, handle, body: firstBody, lineageID: laterLineage, now: Date(timeIntervalSince1970: 1_750_000_001))
            _ = try await captureGateDrawer(kit, handle, body: secondBody, lineageID: laterLineage, now: Date(timeIntervalSince1970: 1_750_000_002))
            let rows = try await kit.drawers(in: handle, carryingLineages: [laterLineage])
            let firstIsSuperseded = rows.contains {
                $0.state == .superseded && $0.content == Self.gateDocument(firstBody)
            }
            try #require(firstIsSuperseded, "Setup: the first body must be a superseded row")
            let believedBefore = try await believedGateContents(kit, handle, lineageID: laterLineage, now: Self.residentNow)
            try #require(believedBefore == [Self.gateDocument(secondBody)],
                         "Setup: the second body must be believed before the import. Believed: \(believedBefore)")

            // Permissions alone do not change mtime; neither note is rewritten after the failed poll.
            files.setUnreadable(false, laterURL)
            try #require(await service.checkVaultNow() == ReconcileReport(),
                         "Setup: restoring permissions must leave no watcher delta for the final export")
            let believedAfterDrain = try await believedGateContents(kit, handle, lineageID: laterLineage, now: Self.residentNow)
            try #require(believedAfterDrain == [Self.gateDocument(secondBody)],
                         "Setup: the watcher must not import the gate note before the export retry. Believed: \(believedAfterDrain)")
            await service.exportEstateNow()

            let believed = try await believedGateContents(kit, handle, lineageID: laterLineage, now: Self.residentNow)
            #expect(believed == [Self.gateDocument(firstBody)],
                    "The retry after a failed later import must import the vault body as an ordinary import. Believed: \(believed)")
        }
    }
}
