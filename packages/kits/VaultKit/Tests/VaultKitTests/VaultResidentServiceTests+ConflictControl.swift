import Testing
import Foundation
@testable import VaultKit

// VaultResidentService conflict gate controls: one-sided changes (rename, copy, estate-only) record no conflict.

extension VaultResidentServiceTests {

    /// A human rename with a body edit is a vault-only change, so it imports with no
    /// conflict. The moot_id lineage's export path is the old file, and the body differs,
    /// so the import's moot_id hijack guard (DrawerMapping.buildNoteFrame) files the edit
    /// under the new path's lineage, and the moot_id lineage keeps its prior content.
    @Test("Control: a vault-only rename with a body edit imports under its path lineage without a conflict")
    func conflictControlVaultRenameWithEdit() async throws {
        try await withResidentGate(now: Self.residentNow) { service, kit, handle, vault in
            let (lineageID, oldURL) = try await seedAndExportGate(kit, handle, service, vault: vault)
            let newURL = oldURL.deletingLastPathComponent().appendingPathComponent("human-renamed.md")
            try files.move(oldURL, to: newURL)
            try editVaultGateBody(newURL, to: Self.gateVaultEdit)
            let pathLineage = DrawerMapping.lineageID(forStableSourceKey: "gate/conflicts/human-renamed")
            try #require(pathLineage != lineageID)

            let report = await service.checkVaultNow()
            #expect(report.syncCount == 1, "The rename imports one note")
            #expect(report.conflictsResolved == 0)
            #expect(await service.pendingConflicts.isEmpty,
                    "A vault-only rename with a body edit must import without a conflict")
            #expect(try await believedGateContents(kit, handle, lineageID: pathLineage, now: Self.residentNow) ==
                    [Self.gateDocument(Self.gateVaultEdit)],
                    "The hijack guard must file the vault edit under the new path's lineage")
            #expect(try await believedGateContents(kit, handle, lineageID: lineageID, now: Self.residentNow) ==
                    [Self.gateDocument(Self.gateOriginalBody)],
                    "The moot_id lineage must keep its prior believed content")
        }
    }

    /// An unchanged body passes the moot_id hijack guard, so the note stays in its
    /// moot_id lineage and nothing is filed under the new path's lineage.
    @Test("Control: a vault-only rename or copy with unchanged text has no conflict", arguments: [false, true])
    func conflictControlVaultPathChangeWithoutEdit(copy: Bool) async throws {
        try await withResidentGate(now: Self.residentNow) { service, kit, handle, vault in
            let (lineageID, oldURL) = try await seedAndExportGate(kit, handle, service, vault: vault)
            let newURL = oldURL.deletingLastPathComponent().appendingPathComponent("human-path.md")
            if copy {
                try files.copy(oldURL, to: newURL)
            } else {
                try files.move(oldURL, to: newURL)
            }

            let report = await service.checkVaultNow()
            #expect(report.conflictsResolved == 0)
            #expect(await service.pendingConflicts.isEmpty)
            #expect(try await believedGateContents(kit, handle, lineageID: lineageID, now: Self.residentNow) ==
                    [Self.gateDocument(Self.gateOriginalBody)])
            let pathLineage = DrawerMapping.lineageID(forStableSourceKey: "gate/conflicts/human-path")
            #expect(try await kit.drawers(in: handle, carryingLineages: [pathLineage]).isEmpty,
                    "An unchanged body must stay in the moot_id lineage, not its path lineage")
        }
    }

    /// A human copy with a body edit follows the rename rule: no conflict, and the moot_id
    /// hijack guard files the edit under the copy's path lineage. The original file and
    /// the moot_id lineage's prior content stay.
    @Test("Control: a vault-only copy with a body edit imports under its path lineage without a conflict")
    func conflictControlVaultCopyWithEdit() async throws {
        try await withResidentGate(now: Self.residentNow) { service, kit, handle, vault in
            let (lineageID, oldURL) = try await seedAndExportGate(kit, handle, service, vault: vault)
            let newURL = oldURL.deletingLastPathComponent().appendingPathComponent("human-copy.md")
            try files.copy(oldURL, to: newURL)
            try editVaultGateBody(newURL, to: Self.gateVaultEdit)
            let pathLineage = DrawerMapping.lineageID(forStableSourceKey: "gate/conflicts/human-copy")
            try #require(pathLineage != lineageID)

            #expect(await service.checkVaultNow() == ReconcileReport(syncCount: 1),
                    "The copy imports one note")
            #expect(await service.pendingConflicts.isEmpty,
                    "A vault-only copy with a body edit must import without a conflict")
            #expect(try await believedGateContents(kit, handle, lineageID: pathLineage, now: Self.residentNow) ==
                    [Self.gateDocument(Self.gateVaultEdit)],
                    "The hijack guard must file the vault edit under the copy's path lineage")
            #expect(try await believedGateContents(kit, handle, lineageID: lineageID, now: Self.residentNow) ==
                    [Self.gateDocument(Self.gateOriginalBody)],
                    "The moot_id lineage must keep its prior believed content")
            #expect(readVaultNote(oldURL).contains(Self.gateOriginalBody),
                    "Importing the copy must leave the original file as it was")
        }
    }

    /// Importing an unchanged copy does not move the moot_id lineage's baseline path;
    /// only an export does. A later edit to the original imports into the moot_id
    /// lineage, and after the next estate poll an edit to the copy imports under the
    /// copy's path lineage (the moot_id hijack guard). Both are vault-only changes, so
    /// neither is a conflict.
    @Test("Control: after a vault-only copy without an edit, edits to the original and the copy import with no conflict")
    func conflictControlVaultCopyThenEditEither() async throws {
        try await withResidentGate(now: Self.residentNow) { service, kit, handle, vault in
            let (lineageID, oldURL) = try await seedAndExportGate(kit, handle, service, vault: vault)
            let copyURL = oldURL.deletingLastPathComponent().appendingPathComponent("human-copy.md")
            try files.copy(oldURL, to: copyURL)
            let copied = await service.checkVaultNow()
            #expect(copied == ReconcileReport(), "An unchanged copy imports nothing new")

            let originalEdit = "Original file edit."
            try editVaultGateBody(oldURL, to: originalEdit)
            let originalEdited = await service.checkVaultNow()
            #expect(originalEdited == ReconcileReport(syncCount: 1),
                    "An edit to the original after a vault-only copy imports, not conflicts")
            var conflicts = await service.pendingConflicts
            #expect(conflicts.isEmpty,
                    "An edit to the original after a vault-only copy must not be a conflict")
            #expect(try await believedGateContents(kit, handle, lineageID: lineageID, now: Self.residentNow) ==
                    [Self.gateDocument(originalEdit)],
                    "The original's edit must import into the moot_id lineage")

            let exported = await service.exportEstateNow()
            #expect(exported == ReconcileReport(),
                    "The imported revision defaults to private, so the estate poll writes nothing")
            #expect(readVaultNote(oldURL).contains(originalEdit),
                    "The estate poll must not overwrite the original's imported edit")
            try editVaultGateBody(copyURL, to: Self.gateVaultEdit)
            let copyEdited = await service.checkVaultNow()
            #expect(copyEdited == ReconcileReport(syncCount: 1),
                    "An edit to the copy after an estate poll imports, not conflicts")
            conflicts = await service.pendingConflicts
            #expect(conflicts.isEmpty,
                    "An edit to the copy after an estate poll must not be a conflict")
            let pathLineage = DrawerMapping.lineageID(forStableSourceKey: "gate/conflicts/human-copy")
            try #require(pathLineage != lineageID)
            #expect(try await believedGateContents(kit, handle, lineageID: pathLineage, now: Self.residentNow) ==
                    [Self.gateDocument(Self.gateVaultEdit)],
                    "The hijack guard must file the copy's edit under the copy's path lineage")
            #expect(try await believedGateContents(kit, handle, lineageID: lineageID, now: Self.residentNow) ==
                    [Self.gateDocument(originalEdit)],
                    "The moot_id lineage must keep the original's imported edit")
        }
    }

    /// Importing an unchanged rename does not move the moot_id lineage's baseline path.
    /// The next estate poll rewrites the projected path, and a later edit to the renamed
    /// file imports under its path lineage (the moot_id hijack guard) with no conflict.
    @Test("Control: after a vault-only rename without an edit and an estate poll, an edit to the renamed file imports with no conflict")
    func conflictControlVaultRenameThenEdit() async throws {
        try await withResidentGate(now: Self.residentNow) { service, kit, handle, vault in
            let (lineageID, oldURL) = try await seedAndExportGate(kit, handle, service, vault: vault)
            let newURL = oldURL.deletingLastPathComponent().appendingPathComponent("human-renamed.md")
            try files.move(oldURL, to: newURL)
            let renamed = await service.checkVaultNow()
            #expect(renamed == ReconcileReport(), "An unchanged rename imports nothing new")
            let exported = await service.exportEstateNow()
            #expect(exported == ReconcileReport(syncCount: 1))
            #expect(readVaultNote(oldURL).contains(Self.gateOriginalBody),
                    "The estate poll rewrites the moot_id lineage at its projected path")

            try editVaultGateBody(newURL, to: Self.gateVaultEdit)
            let renamedEdited = await service.checkVaultNow()
            #expect(renamedEdited == ReconcileReport(syncCount: 1),
                    "An edit to the renamed file after an estate poll imports, not conflicts")
            let conflicts = await service.pendingConflicts
            #expect(conflicts.isEmpty,
                    "An edit to the renamed file after an estate poll must not be a conflict")
            let pathLineage = DrawerMapping.lineageID(forStableSourceKey: "gate/conflicts/human-renamed")
            try #require(pathLineage != lineageID)
            #expect(try await believedGateContents(kit, handle, lineageID: pathLineage, now: Self.residentNow) ==
                    [Self.gateDocument(Self.gateVaultEdit)],
                    "The hijack guard must file the renamed file's edit under its path lineage")
            #expect(try await believedGateContents(kit, handle, lineageID: lineageID, now: Self.residentNow) ==
                    [Self.gateDocument(Self.gateOriginalBody)],
                    "The moot_id lineage must keep its prior believed content")
        }
    }

    /// An estate-only edit is not a double change, even with an own-write mtime delta.
    @Test("Control: an estate-only edit reaches the vault with no conflict")
    func conflictControlEstateOnly() async throws {
        try await withResidentGate(now: Self.residentNow) { service, kit, handle, vault in
            let (lineageID, noteURL) = try await seedAndExportGate(kit, handle, service, vault: vault)
            _ = try await captureGateDrawer(kit, handle, body: Self.gateEstateEdit, lineageID: lineageID, now: Date(timeIntervalSince1970: 1_750_000_001))
            let imported = await service.checkVaultNow()
            let exported = await service.exportEstateNow()
            #expect(imported == ReconcileReport())
            #expect(exported == ReconcileReport(syncCount: 1))

            let conflicts = await service.pendingConflicts
            #expect(conflicts.isEmpty,
                    "An estate-only edit is not a conflict (found \(conflicts.count))")
            let vaultText = readVaultNote(noteURL)
            #expect(vaultText.contains(Self.gateEstateEdit),
                    "The estate edit must reach the vault. Vault note: \(vaultText)")
            let believed = try await believedGateContents(kit, handle, lineageID: lineageID, now: Self.residentNow)
            #expect(believed == [Self.gateDocument(Self.gateEstateEdit)],
                    "The estate drawer must keep its own edit. Believed: \(believed)")
        }
    }
}
