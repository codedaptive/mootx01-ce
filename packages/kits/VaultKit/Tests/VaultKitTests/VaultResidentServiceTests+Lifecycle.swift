import Testing
import Foundation
import GeniusLocusKit
@testable import VaultKit
import VaultKitTestSupport

// VaultResidentService lifecycle tests: blocked vault deletions, a missing vault, failed import recovery.

extension VaultResidentServiceTests {

    // MARK: - VaultResidentService: vault deletion blocked

    @Test("Service reports blocked vault deletions without erasing estate drawers")
    func vaultDeletionBlocked() async throws {
        let note = files.vaultURL.appendingPathComponent("ToDelete.md")
        files.write("# Delete me\nThis note is deleted from the vault, never from the estate.", to: note)

        let (kit, handle) = try await openEstate()
        let service = VaultResidentService(
            kit: kit,
            handle: handle,
            files: files,
            pollIntervalSeconds: 600,  // the timer never fires; the test polls
            estatePollSeconds: 600,
            now: { Self.residentNow }
        )
        try await service.start()

        // Delete the vault note, then run the watcher's poll cycle directly.
        // checkVaultNow returns after the service has applied the poll's
        // deltas, so the test waits on no timer.
        try files.remove(note)
        await service.checkVaultNow()
        await service.stop()

        let blocked = await service.blockedDeletions
        #expect(blocked.map(\.vaultPath) == ["ToDelete.md"],
                "Vault deletion should be reported as blocked exactly once")

        // The deletion is reported, never applied: the drawer the startup
        // resync imported from the note is still in the estate.
        let drawers = try await kit.recall(handle, RecallFrame(
            filterChain: [.any([.unconfirmed, .userConfirmed, .automatedConfirmedOnly]), .currentlyBelieve],
            hydrationLevel: .full,
            limit: 100
        ), now: Self.residentNow)
        #expect(drawers.contains(where: { $0.content.contains("never from the estate") }),
                "Blocked vault deletion must not erase the estate drawer")
    }

    // MARK: - VaultResidentService: vault not found throws

    @Test("Service start throws VaultResidentError.vaultNotFound for non-existent vault")
    func startThrowsForMissingVault() async throws {
        let (kit, handle) = try await openEstate()
        let noVault = FileManager.default.temporaryDirectory
            .appendingPathComponent("no-such-vault-\(UUID().uuidString)", isDirectory: true)
        let service = VaultResidentService(
            kit: kit, handle: handle, files: MemoryResidentVaultFiles(root: noVault, rootExists: false),
            now: { Self.residentNow })

        await #expect(throws: VaultResidentError.self) {
            try await service.start()
        }
    }

    // MARK: - Failed import recovery

    @Test("Failed watcher batches merge paths and do not read unchanged notes on retry")
    func residentMergesFailedImportPaths() async throws {
        try await withResidentGate(now: Self.residentNow) { service, kit, handle, vault in
            let (lineageID, noteURL) = try await seedAndExportGate(kit, handle, service, vault: vault)
            let secondHeading = "# Second failed import"
            let second = try await captureGateDrawer(kit, handle, body: Self.gateOriginalBody, heading: secondHeading, now: Date(timeIntervalSince1970: 1_750_000_001))
            await service.exportEstateNow()
            let secondURL = vault.appendingPathComponent(
                "gate/conflicts/\(DrawerMapping.slug(from: secondHeading, id: second.lineageID)).md"
            )
            let unchangedURL = vault.appendingPathComponent("unchanged.md")
            files.write("Unchanged vault-only note.", to: unchangedURL)
            await service.checkVaultNow()
            files.setUnreadable(true, unchangedURL)
            try editVaultGateBody(noteURL, to: Self.gateVaultEdit)
            files.setUnreadable(true, noteURL)
            #expect(await service.checkVaultNow() == ReconcileReport())
            try editVaultGateBody(secondURL, to: Self.gateVaultEdit)
            files.setUnreadable(true, secondURL)
            #expect(await service.checkVaultNow() == ReconcileReport())

            files.setUnreadable(false, noteURL)
            files.setUnreadable(false, secondURL)
            #expect(await service.checkVaultNow() == ReconcileReport())
            let recovered = await service.exportEstateNow()
            #expect(recovered == ReconcileReport(), "Reimported notes default to private, so none are exported")
            // Both edits must import despite unchanged.md still being unreadable.
            #expect(try await believedGateContents(kit, handle, lineageID: lineageID, now: Self.residentNow) ==
                    [Self.gateDocument(Self.gateVaultEdit)])
            #expect(try await believedGateContents(kit, handle, lineageID: second.lineageID, now: Self.residentNow) ==
                    [secondHeading + "\n" + Self.gateVaultEdit])
            #expect(await service.pendingConflicts.isEmpty)
        }
    }

    /// Estate polls must import pending vault-only edits before writing anything.
    @Test("Control: a vault-only edit survives an estate poll and imports with no conflict")
    func conflictControlVaultOnly() async throws {
        try await withResidentGate(now: Self.residentNow) { service, kit, handle, vault in
            let (lineageID, noteURL) = try await seedAndExportGate(kit, handle, service, vault: vault)
            try editVaultGateBody(noteURL, to: Self.gateVaultEdit)
            let exported = await service.exportEstateNow()
            let imported = await service.checkVaultNow()
            #expect(exported.conflictsResolved == 0)
            #expect(exported.vaultDeletionsBlocked == 0)
            #expect(imported == ReconcileReport())

            let conflicts = await service.pendingConflicts
            #expect(conflicts.isEmpty,
                    "A vault-only edit is not a conflict (found \(conflicts.count))")
            let vaultText = readVaultNote(noteURL)
            #expect(vaultText.contains(Self.gateVaultEdit),
                    "The estate poll must not overwrite an unimported vault edit. Vault note: \(vaultText)")
            let believed = try await believedGateContents(kit, handle, lineageID: lineageID, now: Self.residentNow)
            #expect(believed == [Self.gateDocument(Self.gateVaultEdit)],
                    "The vault edit must import into the estate. Believed: \(believed)")
        }
    }
}
