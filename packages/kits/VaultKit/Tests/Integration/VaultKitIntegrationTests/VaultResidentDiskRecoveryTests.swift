import Testing
import Foundation
@testable import VaultKit

// Resident recovery on a real temp vault: an estate rename against the old vault path, and retried failed imports.
// Over 150 lines: one suite extension keeping the recovery scenarios together; they share the conflict-gate helpers.

extension VaultResidentDiskTests {

    /// A renamed estate heading still conflicts with edits to its last synced path. Once
    /// the lineage syncs at its new path, a later edit to the old file is a conflict too:
    /// it is not imported, and the same old-file text does not record it again.
    @Test("Conflict gate: an estate rename conflicts with the old vault path without deleting it")
    func conflictGateEstateRename() async throws {
        try await withResidentGate(now: Self.residentNow) { service, kit, handle, vault in
            let (lineageID, oldURL) = try await seedAndExportGate(kit, handle, service, vault: vault)
            try editVaultGateBody(oldURL, to: Self.gateVaultEdit)
            let heading = "# Renamed conflict gate note"
            _ = try await captureGateDrawer(
                kit, handle, body: Self.gateEstateEdit, lineageID: lineageID, heading: heading, now: Date(timeIntervalSince1970: 1_750_000_001)
            )
            let report = await service.exportEstateNow()
            #expect(report == ReconcileReport(syncCount: 1, conflictsResolved: 1))
            let conflicts = await service.pendingConflicts
            #expect(conflicts.count == 1)
            #expect(conflicts.first?.lineageID == lineageID)
            #expect(conflicts.first?.vaultPath == gateNotePath(lineageID: lineageID))
            #expect(conflicts.first?.estateContent == heading + "\n" + Self.gateEstateEdit)
            let newPath = "gate/conflicts/\(DrawerMapping.slug(from: heading, id: lineageID)).md"
            #expect(readVaultNote(vault.appendingPathComponent(newPath)).contains(Self.gateEstateEdit))
            #expect(FileManager.default.fileExists(atPath: oldURL.path),
                    "An estate rename must not delete the old vault file")
            #expect(try await believedGateContents(kit, handle, lineageID: lineageID, now: Self.residentNow) ==
                    [heading + "\n" + Self.gateEstateEdit])
            #expect(await service.checkVaultNow() == ReconcileReport())
            #expect(await service.pendingConflicts == conflicts)

            let staleEdit = "Stale old-file edit."
            try replaceVaultText(oldURL, Self.gateVaultEdit, with: staleEdit)
            #expect(await service.checkVaultNow() == ReconcileReport(conflictsResolved: 1),
                    "An edit at a path the lineage no longer syncs at is a conflict, not an import")
            let stale = await service.pendingConflicts
            #expect(stale.count == 2)
            #expect(stale.first == conflicts.first)
            #expect(stale.last?.lineageID == lineageID)
            #expect(stale.last?.vaultPath == gateNotePath(lineageID: lineageID),
                    "The stale-path conflict names the old file")
            #expect(stale.last?.estateContent == heading + "\n" + Self.gateEstateEdit)
            #expect(readVaultNote(oldURL).contains(staleEdit))
            #expect(try await believedGateContents(kit, handle, lineageID: lineageID, now: Self.residentNow) ==
                    [heading + "\n" + Self.gateEstateEdit],
                    "The old-file edit must not reach the renamed lineage")
            let oldPathLineage = DrawerMapping.lineageID(
                forStableSourceKey: String(gateNotePath(lineageID: lineageID).dropLast(".md".count))
            )
            #expect(try await kit.drawers(in: handle, carryingLineages: [oldPathLineage]).isEmpty,
                    "The old-file edit must not be filed under its path lineage")

            // A new modification date with the same old-file text is not a new event.
            try FileManager.default.setAttributes(
                [.modificationDate: Date(timeIntervalSince1970: 1_750_000_000)], ofItemAtPath: oldURL.path
            )
            #expect(await service.checkVaultNow() == ReconcileReport())
            #expect(await service.exportEstateNow() == ReconcileReport(syncCount: 1))
            #expect(await service.pendingConflicts == stale)
        }
    }

    // MARK: - Failed import recovery

    @Test("Estate polls retry a failed vault import without another vault change")
    func residentRetriesFailedVaultImportWithoutNewDelta() async throws {
        try await withResidentGate(now: Self.residentNow) { service, kit, handle, vault in
            let (lineageID, noteURL) = try await seedAndExportGate(kit, handle, service, vault: vault)
            let otherHeading = "# Estate-only retry control"
            let other = try await captureGateDrawer(kit, handle, body: Self.gateOriginalBody, heading: otherHeading, now: Date(timeIntervalSince1970: 1_750_000_001))
            await service.exportEstateNow()
            await service.checkVaultNow()
            let otherURL = vault.appendingPathComponent(
                "gate/conflicts/\(DrawerMapping.slug(from: otherHeading, id: other.lineageID)).md"
            )
            try editVaultGateBody(noteURL, to: Self.gateVaultEdit)
            let editedAt = try noteURL.resourceValues(forKeys: [.contentModificationDateKey]).contentModificationDate
            try FileManager.default.setAttributes([.posixPermissions: 0o000], ofItemAtPath: noteURL.path)
            defer { try? FileManager.default.setAttributes([.posixPermissions: 0o600], ofItemAtPath: noteURL.path) }
            #expect(throws: (any Error).self) {
                _ = try ObsidianAdapter().toIR(vaultURL: vault, includingPaths: [gateNotePath(lineageID: lineageID)])
            }
            #expect(await service.checkVaultNow() == ReconcileReport())
            _ = try await captureGateDrawer(
                kit, handle, body: Self.gateEstateEdit, lineageID: other.lineageID, heading: otherHeading, now: Date(timeIntervalSince1970: 1_750_000_002)
            )
            #expect(await service.exportEstateNow() == ReconcileReport(),
                    "An unreadable vault edit must defer all estate exports")
            #expect(readVaultNote(otherURL).contains(Self.gateOriginalBody))
            #expect(try await believedGateContents(kit, handle, lineageID: lineageID, now: Self.residentNow) ==
                    [Self.gateDocument(Self.gateOriginalBody)])

            // Restoring access changes permissions, not the contents or the watcher mtime.
            try FileManager.default.setAttributes([.posixPermissions: 0o600], ofItemAtPath: noteURL.path)
            #expect(readVaultNote(noteURL).contains(Self.gateVaultEdit),
                    "The deferred export must preserve the unimported vault edit")
            #expect(try noteURL.resourceValues(forKeys: [.contentModificationDateKey]).contentModificationDate == editedAt)
            #expect(await service.checkVaultNow() == ReconcileReport(), "There is no new vault delta to import")
            let recovered = await service.exportEstateNow()
            // Reimport defaults to private; only the separate estate edit is exported.
            #expect(recovered == ReconcileReport(syncCount: 1))
            #expect(try await believedGateContents(kit, handle, lineageID: lineageID, now: Self.residentNow) ==
                    [Self.gateDocument(Self.gateVaultEdit)], "The estate poll must retry the lost delta")
            #expect(readVaultNote(noteURL).contains(Self.gateVaultEdit))
            #expect(readVaultNote(otherURL).contains(Self.gateEstateEdit),
                    "The separate estate-only edit must export once the import recovers")
            #expect(await service.pendingConflicts.isEmpty)
        }
    }

    @Test("A failed full-vault startup import stays full-vault across watcher failures")
    func residentRetriesFailedFullVaultImport() async throws {
        let vault = makeTempVault(suffix: "-startup-retry")
        defer { try? FileManager.default.removeItem(at: vault) }
        let noteURL = vault.appendingPathComponent("offline.md")
        try "Offline vault note.".write(to: noteURL, atomically: true, encoding: .utf8)
        try FileManager.default.setAttributes([.posixPermissions: 0o000], ofItemAtPath: noteURL.path)
        defer { try? FileManager.default.setAttributes([.posixPermissions: 0o600], ofItemAtPath: noteURL.path) }
        #expect(throws: (any Error).self) { _ = try ObsidianAdapter().toIR(vaultURL: vault) }
        let (kit, handle) = try await openEstate()
        let service = VaultResidentService(kit: kit, handle: handle, vaultURL: vault,
                                           pollIntervalSeconds: 3600, estatePollSeconds: 3600, now: { Self.residentNow })
        try await service.start()
        do {
            #expect(try await believedGateContents(
                kit, handle, lineageID: DrawerMapping.lineageID(forStableSourceKey: "offline"),
                now: Self.residentNow
            ).isEmpty)
            let changedURL = vault.appendingPathComponent("changed.md")
            try "New watcher note.".write(to: changedURL, atomically: true, encoding: .utf8)
            try FileManager.default.setAttributes([.posixPermissions: 0o000], ofItemAtPath: changedURL.path)
            defer { try? FileManager.default.setAttributes([.posixPermissions: 0o600], ofItemAtPath: changedURL.path) }
            #expect(await service.checkVaultNow() == ReconcileReport())
            try FileManager.default.setAttributes([.posixPermissions: 0o600], ofItemAtPath: changedURL.path)
            try FileManager.default.setAttributes([.posixPermissions: 0o600], ofItemAtPath: noteURL.path)
            #expect(await service.checkVaultNow() == ReconcileReport())
            let control = try await captureGateDrawer(kit, handle, body: Self.gateEstateEdit, now: Date(timeIntervalSince1970: 1_750_000_000))
            let recovered = await service.exportEstateNow()
            #expect(recovered.syncCount >= 1)
            #expect(try await believedGateContents(
                kit, handle, lineageID: DrawerMapping.lineageID(forStableSourceKey: "offline"),
                now: Self.residentNow
            ) == ["Offline vault note."])
            #expect(try await believedGateContents(
                kit, handle, lineageID: DrawerMapping.lineageID(forStableSourceKey: "changed"),
                now: Self.residentNow
            ) == ["New watcher note."])
            #expect(readVaultNote(vault.appendingPathComponent(gateNotePath(lineageID: control.lineageID)))
                .contains(Self.gateEstateEdit))
        } catch {
            await service.stop()
            throw error
        }
        await service.stop()
    }
}
