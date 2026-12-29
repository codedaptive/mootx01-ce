import Testing
import Foundation
@testable import VaultKit

// VaultResidentService conflict gate tests: vault and estate both changed one note.
// Over 150 lines: one cohesive scenario set; every test uses the gate helpers.

extension VaultResidentServiceTests {

    // MARK: - Conflict gate (vault and estate both changed one note)
    //
    // Law (VAULTKIT_SPEC.md § 6, Resident vault sync, "Conflict policy"): when the vault
    // and the estate both changed the same note since the last sync, the estate version
    // is written to the vault, and the event is recorded as one ResidentConflict in
    // pendingConflicts, never resolved silently. The vault tick is checkVaultNow(); the
    // estate poll is exportEstateNow(). Each test runs them in the order it names.
    // The service's own export writes bump mtimes, so the watcher reports them as
    // changes too. The assertions read the vault, the estate and pendingConflicts,
    // never the watcher callbacks.

    /// Both sides edit the note between syncs, and the two ticks run in the order given.
    /// The estate version must reach the vault, the vault edit must not survive, the
    /// estate must keep its edit, and exactly one conflict must be recorded.
    private func assertConflictGate(vaultTickFirst: Bool) async throws {
        try await withResidentGate(now: Self.residentNow) { service, kit, handle, vault in
            let (lineageID, noteURL) = try await seedAndExportGate(kit, handle, service, vault: vault)
            try editVaultGateBody(noteURL, to: Self.gateVaultEdit)
            _ = try await captureGateDrawer(kit, handle, body: Self.gateEstateEdit, lineageID: lineageID, now: Date(timeIntervalSince1970: 1_750_000_001))
            let detectingReport: ReconcileReport
            let followingReport: ReconcileReport
            if vaultTickFirst {
                detectingReport = await service.checkVaultNow()
                followingReport = await service.exportEstateNow()
                #expect(detectingReport.syncCount == 0)
            } else {
                detectingReport = await service.exportEstateNow()
                followingReport = await service.checkVaultNow()
                #expect(detectingReport.syncCount == 1)
            }
            #expect(detectingReport.conflictsResolved == 1)
            #expect(detectingReport.vaultDeletionsBlocked == 0)
            #expect(followingReport.conflictsResolved == 0)
            #expect(followingReport.vaultDeletionsBlocked == 0)

            let conflicts = await service.pendingConflicts
            #expect(conflicts.count == 1,
                    "Vault and estate both changed the note: exactly one ResidentConflict must be recorded (found \(conflicts.count))")
            #expect(conflicts.first?.lineageID == lineageID,
                    "The conflict must name the drawer's lineage")
            #expect(conflicts.first?.vaultPath == gateNotePath(lineageID: lineageID),
                    "The conflict must name the note's vault-relative path")
            #expect(conflicts.first?.estateContent.contains(Self.gateEstateEdit) == true,
                    "The conflict must carry the estate content that was written back")

            let vaultText = readVaultNote(noteURL)
            #expect(vaultText.contains(Self.gateEstateEdit),
                    "The estate version must be written to the vault. Vault note: \(vaultText)")
            #expect(!vaultText.contains(Self.gateVaultEdit),
                    "The vault edit must not survive the estate write-back. Vault note: \(vaultText)")

            let believed = try await believedGateContents(kit, handle, lineageID: lineageID, now: Self.residentNow)
            #expect(believed == [Self.gateDocument(Self.gateEstateEdit)],
                    "The estate drawer must keep the estate edit, not the vault edit. Believed: \(believed)")
            #expect(await service.checkVaultNow() == ReconcileReport())
            let unchanged = await service.exportEstateNow()
            #expect(unchanged == ReconcileReport(syncCount: 1))
            #expect(await service.pendingConflicts == conflicts,
                    "An unchanged tick must not record the same conflict again")
        }
    }

    @Test("Conflict gate: vault tick first records one ResidentConflict and the estate version wins")
    func conflictGateVaultTickFirst() async throws {
        try await assertConflictGate(vaultTickFirst: true)
    }

    @Test("Conflict gate: estate poll first records one ResidentConflict and the estate version wins")
    func conflictGateEstatePollFirst() async throws {
        try await assertConflictGate(vaultTickFirst: false)
    }

    @Test("Conflict gate: a vault rename or copy plus an estate edit records one conflict",
          arguments: [false, true], [false, true])
    func conflictGateVaultPathChangeWithEstateEdit(copy: Bool, editBody: Bool) async throws {
        try await withResidentGate(now: Self.residentNow) { service, kit, handle, vault in
            let (lineageID, oldURL) = try await seedAndExportGate(kit, handle, service, vault: vault)
            let newURL = oldURL.deletingLastPathComponent().appendingPathComponent("human-path.md")
            if copy {
                try files.copy(oldURL, to: newURL)
            } else {
                try files.move(oldURL, to: newURL)
            }
            if editBody {
                try editVaultGateBody(newURL, to: Self.gateVaultEdit)
            }
            _ = try await captureGateDrawer(kit, handle, body: Self.gateEstateEdit, lineageID: lineageID, now: Date(timeIntervalSince1970: 1_750_000_001))

            let report = await service.checkVaultNow()
            #expect(report.conflictsResolved == 1)
            #expect(report.syncCount == 0)
            let conflicts = await service.pendingConflicts
            #expect(conflicts.count == 1)
            #expect(conflicts.first?.lineageID == lineageID)
            #expect(conflicts.first?.vaultPath == "gate/conflicts/human-path.md")
            #expect(conflicts.first?.estateContent == Self.gateDocument(Self.gateEstateEdit))
            #expect(try await believedGateContents(kit, handle, lineageID: lineageID, now: Self.residentNow) ==
                    [Self.gateDocument(Self.gateEstateEdit)],
                    "The renamed or copied vault text must not overwrite the estate edit")
            #expect(readVaultNote(oldURL).contains(Self.gateEstateEdit),
                    "The exportable estate version must write back at its projected path")
            #expect(await service.checkVaultNow() == ReconcileReport())
            #expect(await service.pendingConflicts == conflicts,
                    "The same new-path change must not record another conflict")
        }
    }

    /// The fence keeps a non-exportable drawer out of the vault, so its double change
    /// writes nothing back. One conflict is recorded and the baseline advances: the vault
    /// keeps its text, the estate keeps its edit, a later vault-only edit imports without
    /// a second conflict, and a new double change is a new event.
    @Test("Conflict gate: a non-exportable lineage records one conflict and a later vault-only edit imports")
    func conflictGateNonExportableLineage() async throws {
        try await withResidentGate(now: Self.residentNow) { service, kit, handle, vault in
            let (lineageID, noteURL) = try await seedAndExportGate(kit, handle, service, vault: vault)
            let firstVaultEdit = "First vault edit."
            try editVaultGateBody(noteURL, to: firstVaultEdit)
            #expect(await service.checkVaultNow() == ReconcileReport(syncCount: 1))
            let imported = try await kit.drawers(in: handle, carryingLineages: [lineageID])
                .filter(\.isCurrentlyBelieved)
            try #require(imported.map(\.content) == [Self.gateDocument(firstVaultEdit)],
                         "Setup: the vault-only edit must import")
            try #require(imported.allSatisfy { isVaultFenced(exportability: $0.exportability) },
                         "Setup: an imported vault edit leaves the drawer non-exportable")

            _ = try await captureGateDrawer(
                kit, handle, body: Self.gateEstateEdit, lineageID: lineageID, exportability: .private_, now: Date(timeIntervalSince1970: 1_750_000_001)
            )
            try replaceVaultText(noteURL, firstVaultEdit, with: Self.gateVaultEdit)
            #expect(await service.checkVaultNow() == ReconcileReport(conflictsResolved: 1))
            let conflicts = await service.pendingConflicts
            #expect(conflicts.count == 1)
            #expect(conflicts.first?.lineageID == lineageID)
            #expect(conflicts.first?.vaultPath == gateNotePath(lineageID: lineageID))
            #expect(conflicts.first?.estateContent == Self.gateDocument(Self.gateEstateEdit),
                    "The conflict keeps the estate body the fence holds back")
            #expect(readVaultNote(noteURL).contains(Self.gateVaultEdit),
                    "Nothing is written back for a fenced lineage: the vault keeps its text")
            #expect(!readVaultNote(noteURL).contains(Self.gateEstateEdit),
                    "The fenced estate edit must not reach the vault")
            #expect(try await believedGateContents(kit, handle, lineageID: lineageID, now: Self.residentNow) ==
                    [Self.gateDocument(Self.gateEstateEdit)],
                    "The vault text must not be imported over the estate edit")
            #expect(await service.exportEstateNow() == ReconcileReport())
            #expect(await service.pendingConflicts == conflicts,
                    "An unchanged tick must not record the same conflict again")

            let thirdVaultEdit = "Third vault edit."
            try replaceVaultText(noteURL, Self.gateVaultEdit, with: thirdVaultEdit)
            #expect(await service.checkVaultNow() == ReconcileReport(syncCount: 1),
                    "A vault-only edit after the conflict imports")
            #expect(await service.pendingConflicts == conflicts,
                    "A vault-only edit after the conflict must not record a second conflict")
            #expect(try await believedGateContents(kit, handle, lineageID: lineageID, now: Self.residentNow) ==
                    [Self.gateDocument(thirdVaultEdit)])
            #expect(!readVaultNote(noteURL).contains(Self.gateEstateEdit))

            let fourthEstateEdit = "Fourth estate edit."
            let fourthVaultEdit = "Fourth vault edit."
            _ = try await captureGateDrawer(
                kit, handle, body: fourthEstateEdit, lineageID: lineageID, exportability: .private_, now: Date(timeIntervalSince1970: 1_750_000_002)
            )
            try replaceVaultText(noteURL, thirdVaultEdit, with: fourthVaultEdit)
            #expect(await service.checkVaultNow() == ReconcileReport(conflictsResolved: 1))
            let repeated = await service.pendingConflicts
            #expect(repeated.count == 2, "A new double change is a new event")
            #expect(repeated.first == conflicts.first)
            #expect(repeated.last?.estateContent == Self.gateDocument(fourthEstateEdit))
            #expect(readVaultNote(noteURL).contains(fourthVaultEdit))
            #expect(try await believedGateContents(kit, handle, lineageID: lineageID, now: Self.residentNow) ==
                    [Self.gateDocument(fourthEstateEdit)])
        }
    }

    /// Successful write-back advances the baseline, but does not suppress a later event.
    @Test("Conflict gate: two double changes on one lineage append two conflict events")
    func conflictGateRepeatedEvents() async throws {
        try await withResidentGate(now: Self.residentNow) { service, kit, handle, vault in
            let (lineageID, noteURL) = try await seedAndExportGate(kit, handle, service, vault: vault)
            try editVaultGateBody(noteURL, to: Self.gateVaultEdit)
            _ = try await captureGateDrawer(kit, handle, body: Self.gateEstateEdit, lineageID: lineageID, now: Date(timeIntervalSince1970: 1_750_000_001))
            #expect(await service.exportEstateNow() == ReconcileReport(syncCount: 1, conflictsResolved: 1))
            let first = await service.pendingConflicts
            try #require(first.count == 1)
            let secondVaultEdit = "Second vault edit."
            let secondEstateEdit = "Second estate edit."
            files.write(readVaultNote(noteURL).replacingOccurrences(of: Self.gateEstateEdit, with: secondVaultEdit),
                        to: noteURL)
            _ = try await captureGateDrawer(kit, handle, body: secondEstateEdit, lineageID: lineageID, now: Date(timeIntervalSince1970: 1_750_000_002))
            #expect(await service.checkVaultNow() == ReconcileReport(conflictsResolved: 1))
            let conflicts = await service.pendingConflicts
            #expect(conflicts.count == 2)
            #expect(conflicts.first == first.first)
            #expect(conflicts.last?.lineageID == first.first?.lineageID,
                    "Each event is appended even though both carry the same lineage ID")
            #expect(conflicts.last?.estateContent == Self.gateDocument(secondEstateEdit))
            #expect(readVaultNote(noteURL).contains(secondEstateEdit))
            #expect(!readVaultNote(noteURL).contains(secondVaultEdit))
            #expect(await service.exportEstateNow() == ReconcileReport(syncCount: 1))
            #expect(await service.pendingConflicts == conflicts)
        }
    }
}
