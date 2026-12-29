import Testing
import Foundation
import GeniusLocusKit
@testable import VaultKit

// Rejected vault edits on a real temp vault: a held path keeps its vault text through every resident export.
// Over 150 lines: one cohesive scenario set; its gate bodies and note helpers are shared by every test here.

extension VaultResidentDiskTests {

    // MARK: - Rejected vault edits hold their path (S-33, K-502)
    //
    // A vault note the resident inbound screen rejects keeps its vault text. While the
    // rejection stands, every resident export (startup resync, estate poll, conflict
    // write-back) leaves that path byte-unchanged; other paths export as usual. Each
    // standing rejection is recorded once as a BlockedVaultImport. Re-screening the same
    // rejected text records nothing; a different rejected text records one more. The hold
    // ends when the note passes the screen, which imports it as a vault-side change, or
    // when the note leaves the path. `blockedImports` is never auto-cleared.

    /// The body a rejected vault edit carries. The estate must never import it.
    private static let gateRejectedBody = "Vault rejected body."
    /// A second rejected body, so a further edit at the same path is a different rejected text.
    private static let gateFurtherRejectedBody = "Vault further rejected body."
    /// The body of a vault edit that carries no rejecting label.
    private static let gateUnmarkedBody = "Vault unmarked body."
    /// The body of a second exportable gate note, for the path-isolation test.
    private static let gateSiblingBody = "Sibling gate body."
    /// The sibling's heading. It must differ from `gateHeading`: two drawers with one
    /// heading share a slug, and the export set gives the later one a lineage suffix,
    /// so the sibling would not sit at the path `gateNotePath` names.
    private static let gateSiblingHeading = "# Sibling gate note"

    /// The text of a gate note as a human edit leaves it: the identity keys the exporter
    /// writes (`moot_id`, `wing`, `room`), then `labels` as extra frontmatter lines, then the
    /// gate document for `body`. The exporter writes no exportability key, so the labels carry
    /// any marking a test adds.
    private func gateNoteFile(lineageID: UUID, labels: [String], body: String) -> String {
        let identity = ["moot_id: \(lineageID.uuidString)", "wing: gate", "room: conflicts"]
        return "---\n" + (identity + labels).joined(separator: "\n") + "\n---\n" + Self.gateDocument(body)
    }

    /// Writes the gate note at `noteURL` as a human edit, runs one estate poll, and expects
    /// the file to be exactly the edit: the poll must neither import nor overwrite it.
    /// Returns the text written.
    private func rejectGateEdit(
        _ service: VaultResidentService, lineageID: UUID, noteURL: URL,
        labels: [String] = ["exportability: private"], body: String = Self.gateRejectedBody
    ) async throws -> String {
        let edited = gateNoteFile(lineageID: lineageID, labels: labels, body: body)
        try edited.write(to: noteURL, atomically: true, encoding: .utf8)
        await service.exportEstateNow()
        #expect(readVaultNote(noteURL) == edited,
                "A rejected vault edit must survive the estate poll byte-for-byte. Vault note: \(readVaultNote(noteURL))")
        return edited
    }

    @Test("A rejection ends when its note leaves the path: the estate text returns and the deletion is still blocked")
    func blockedImportEndsWhenNoteLeavesPath() async throws {
        try await withResidentGate(now: Self.residentNow) { service, kit, handle, vault in
            let (lineageID, noteURL) = try await seedAndExportGate(kit, handle, service, vault: vault)
            let estateText = readVaultNote(noteURL)
            _ = try await rejectGateEdit(service, lineageID: lineageID, noteURL: noteURL)

            try FileManager.default.removeItem(at: noteURL)
            await service.checkVaultNow()
            await service.exportEstateNow()

            #expect(FileManager.default.fileExists(atPath: noteURL.path),
                    "Once the rejected note has left the path, the export must write the path again")
            #expect(readVaultNote(noteURL) == estateText,
                    "The path must hold the estate text again. Vault note: \(readVaultNote(noteURL))")
            #expect(await service.blockedDeletions.map(\.vaultPath) == [gateNotePath(lineageID: lineageID)],
                    "The vault deletion must still be recorded as a blocked deletion")
            #expect(await service.blockedImports.count == 1,
                    "blockedImports is never auto-cleared, so the rejection stays on record")
        }
    }

    /// Defends scoped hold release: screening a changed sibling must not clear the
    /// standing rejection of a path outside that watcher delta.
    @Test("A held path outside a partial screen keeps its hold")
    func blockedImportOutsidePartialScreenKeepsHold() async throws {
        try await withResidentGate(now: Self.residentNow) { service, kit, handle, vault in
            let (aLineage, aURL) = try await seedAndExportGate(kit, handle, service, vault: vault)
            let sibling = try await captureGateDrawer(
                kit, handle, body: Self.gateSiblingBody, heading: Self.gateSiblingHeading, now: Date(timeIntervalSince1970: 1_750_000_001))
            await service.exportEstateNow()
            let siblingSlug = DrawerMapping.slug(from: Self.gateSiblingHeading, id: sibling.lineageID)
            let bURL = vault.appendingPathComponent("gate/conflicts/\(siblingSlug).md")
            let rejected = try await rejectGateEdit(service, lineageID: aLineage, noteURL: aURL)
            let heldBytes = Data(rejected.utf8)
            try #require(await service.blockedImports.count == 1)

            // The rejection's poll consumed A's mtime and its export did not write A.
            // Only B changes now, so the next screen cannot release A's hold.
            try replaceVaultText(bURL, Self.gateSiblingBody, with: Self.gateVaultEdit)
            let imported = await service.checkVaultNow()
            #expect(imported.syncCount == 1, "The partial screen must actually import B's passing edit")
            let believedB = try await believedGateContents(kit, handle, lineageID: sibling.lineageID, now: Self.residentNow)
            #expect(believedB == [Self.gateSiblingHeading + "\n" + Self.gateVaultEdit])
            #expect(try Data(contentsOf: aURL) == heldBytes)
            #expect(await service.blockedImports.count == 1)

            await service.exportEstateNow()
            #expect(try Data(contentsOf: aURL) == heldBytes,
                    "A must remain held after a screen that covered B but not A")
            #expect(await service.blockedImports.count == 1,
                    "The standing rejection must neither be cleared nor recorded again")
            #expect(await service.pendingConflicts.isEmpty)
        }
    }

    /// Defends exclusion from export baselines: an estate edit while A is withheld
    /// must still conflict with a later passing vault edit under the ordinary path.
    @Test("A withheld export cannot hide a double change when the note is unmarked")
    func blockedImportWithheldExportKeepsConflictBaseline() async throws {
        try await withResidentGate(now: Self.residentNow) { service, kit, handle, vault in
            let (lineageID, noteURL) = try await seedAndExportGate(kit, handle, service, vault: vault)
            let rejected = try await rejectGateEdit(service, lineageID: lineageID, noteURL: noteURL)
            _ = try await captureGateDrawer(kit, handle, body: Self.gateEstateEdit, lineageID: lineageID, now: Date(timeIntervalSince1970: 1_750_000_001))
            await service.exportEstateNow()
            #expect(try Data(contentsOf: noteURL) == Data(rejected.utf8),
                    "An estate edit must not write or establish a new baseline at the held path")
            #expect(await service.pendingConflicts.isEmpty)

            let unmarked = gateNoteFile(lineageID: lineageID, labels: [], body: Self.gateUnmarkedBody)
            try unmarked.write(to: noteURL, atomically: true, encoding: .utf8)
            let report = await service.checkVaultNow()
            #expect(report.syncCount == 0, "The double change must not import over the estate edit")
            #expect(report.conflictsResolved == 1)
            let conflicts = await service.pendingConflicts
            #expect(conflicts.count == 1)
            let conflict = try #require(conflicts.first)
            #expect(conflict.lineageID == lineageID)
            #expect(conflict.vaultPath == gateNotePath(lineageID: lineageID))
            #expect(conflict.estateContent == Self.gateDocument(Self.gateEstateEdit))
            let believed = try await believedGateContents(kit, handle, lineageID: lineageID, now: Self.residentNow)
            #expect(believed == [Self.gateDocument(Self.gateEstateEdit)])
            #expect(readVaultNote(noteURL).contains(Self.gateEstateEdit),
                    "Passing the screen releases the hold, so conflict write-back resumes")
            #expect(!readVaultNote(noteURL).contains(Self.gateUnmarkedBody))
            #expect(await service.blockedImports.count == 1)
        }
    }

    /// Defends the full export projection for link resolution and folder indexes:
    /// withholding A must not change B's bytes or remove A from navigation.
    @Test("A held note still resolves by name and belongs to the folder index")
    func blockedImportPreservesSiblingBytesAndIndexMembership() async throws {
        try await withResidentGate(now: Self.residentNow) { service, kit, handle, vault in
            let a = try await captureGateDrawer(kit, handle, body: Self.gateOriginalBody, now: Date(timeIntervalSince1970: 1_750_000_000))
            let aSlug = DrawerMapping.slug(from: Self.gateHeading, id: a.lineageID)
            let siblingBody = Self.gateSiblingBody + " See [held note](\(aSlug).md)."
            let b = try await captureGateDrawer(
                kit, handle, body: siblingBody, heading: Self.gateSiblingHeading, now: Date(timeIntervalSince1970: 1_750_000_001))
            _ = try await kit.captureTunnel(handle, TunnelCaptureFrame(
                sourceWing: "gate", sourceRoom: "conflicts",
                targetWing: "gate", targetRoom: "conflicts",
                label: aSlug, addedBy: "conflict-gate",
                sourceDrawerId: b.id, targetDrawerId: a.id,
                kind: .references, originClass: .userExplicit
            ), now: Date(timeIntervalSince1970: 1_750_000_002))
            await service.exportEstateNow()
            let aURL = vault.appendingPathComponent(gateNotePath(lineageID: a.lineageID))
            let rejected = try await rejectGateEdit(service, lineageID: a.lineageID, noteURL: aURL)
            let bSlug = DrawerMapping.slug(from: Self.gateSiblingHeading, id: b.lineageID)
            let bPath = "gate/conflicts/\(bSlug).md"

            let unheldVault = makeTempVault(suffix: "-unheld-control")
            defer { try? FileManager.default.removeItem(at: unheldVault) }
            let control = try await VaultBridge(kit: kit).export(
                estate: handle, to: unheldVault, scope: .exportable,
                now: Self.residentNow)
            try #require(control.notesExported == 2)
            let controlURL = unheldVault.appendingPathComponent(bPath)
            let controlText = try String(contentsOf: controlURL, encoding: .utf8)
            try #require(controlText.contains("[held note](\(aSlug).md)"))
            // The reference tunnel makes the name map observable: without A's key,
            // rendering thinks the existing link is missing and appends a root link.
            #expect(try Data(contentsOf: vault.appendingPathComponent(bPath)) == Data(contentsOf: controlURL),
                    "A held export and an unheld export of the same estate must write identical B bytes")
            #expect(!readVaultNote(vault.appendingPathComponent(bPath)).contains("../../\(aSlug).md"))

            let indexPath = "gate/conflicts/index.md"
            let indexURL = vault.appendingPathComponent(indexPath)
            #expect(readVaultNote(indexURL).contains("- [\(aSlug)](\(aSlug).md)\n"),
                    "The held note still exists, so the folder index must still list it")
            #expect(try Data(contentsOf: indexURL) == Data(contentsOf: unheldVault.appendingPathComponent(indexPath)))
            #expect(try Data(contentsOf: aURL) == Data(rejected.utf8))
            #expect(await service.blockedImports.count == 1)
        }
    }

    /// Defends written-note accounting: a held path must count in neither the
    /// resident export report nor that cycle's diary-backed export receipt.
    @Test("A withheld note is excluded from resident export and receipt counts")
    func blockedImportExcludedFromExportReportAndReceipt() async throws {
        try await withResidentGate(now: Self.residentNow) { service, kit, handle, vault in
            let (lineageID, noteURL) = try await seedAndExportGate(kit, handle, service, vault: vault)
            _ = try await captureGateDrawer(
                kit, handle, body: Self.gateSiblingBody, heading: Self.gateSiblingHeading, now: Date(timeIntervalSince1970: 1_750_000_001))
            await service.exportEstateNow()
            let rejected = try await rejectGateEdit(service, lineageID: lineageID, noteURL: noteURL)
            let before = try await kit.readDiaryEntries(
                in: handle, agentName: VaultBridge.receiptAgentName, lastN: 100, now: Date(timeIntervalSince1970: 1_750_000_001))
            let previousIDs = Set(before.map(\.id))

            let report = await service.exportEstateNow()
            #expect(report.syncCount == 1, "Only the unheld sibling was exported, not A or index.md")
            let after = try await kit.readDiaryEntries(
                in: handle, agentName: VaultBridge.receiptAgentName, lastN: 100, now: Date(timeIntervalSince1970: 1_750_000_001))
            let newReceipts = after.filter { !previousIDs.contains($0.id) }
            let payloads = try newReceipts.map { receipt in
                try #require(JSONSerialization.jsonObject(with: Data(receipt.entry.utf8)) as? [String: Any])
            }
            let exports = payloads.filter { $0["operation"] as? String == "vault-export" }
            #expect(exports.count == 1, "Inspect exactly this estate poll's export receipt")
            let receipt = try #require(exports.first)
            #expect(receipt["notesExported"] as? Int == 1,
                    "The diary receipt must exclude A, just like ReconcileReport.syncCount")
            #expect(receipt["scope"] as? String == "exportable")
            #expect(receipt["destination"] as? String == vault.path)
            #expect(try Data(contentsOf: noteURL) == Data(rejected.utf8))
            #expect(await service.blockedImports.count == 1)
        }
    }

    /// Defends withholding during conflict write-back, not just estate polls:
    /// resolving B's double change must leave the independently held A untouched.
    @Test("A sibling conflict write-back cannot overwrite a held note")
    func blockedImportSurvivesSiblingConflictWriteBack() async throws {
        try await withResidentGate(now: Self.residentNow) { service, kit, handle, vault in
            let (aLineage, aURL) = try await seedAndExportGate(kit, handle, service, vault: vault)
            let b = try await captureGateDrawer(
                kit, handle, body: Self.gateSiblingBody, heading: Self.gateSiblingHeading, now: Date(timeIntervalSince1970: 1_750_000_001))
            await service.exportEstateNow()
            let bSlug = DrawerMapping.slug(from: Self.gateSiblingHeading, id: b.lineageID)
            let bURL = vault.appendingPathComponent("gate/conflicts/\(bSlug).md")
            let rejected = try await rejectGateEdit(service, lineageID: aLineage, noteURL: aURL)

            _ = try await captureGateDrawer(
                kit, handle, body: Self.gateEstateEdit, lineageID: b.lineageID, heading: Self.gateSiblingHeading, now: Date(timeIntervalSince1970: 1_750_000_002))
            try replaceVaultText(bURL, Self.gateSiblingBody, with: Self.gateVaultEdit)
            let report = await service.checkVaultNow()
            #expect(report.conflictsResolved == 1, "The vault-only tick must run B's conflict write-back")
            let conflicts = await service.pendingConflicts
            #expect(conflicts.count == 1)
            #expect(conflicts.first?.lineageID == b.lineageID)
            #expect(readVaultNote(bURL).contains(Self.gateEstateEdit))
            #expect(!readVaultNote(bURL).contains(Self.gateVaultEdit))
            #expect(try Data(contentsOf: aURL) == Data(rejected.utf8),
                    "The conflict write-back exports B, but must still withhold A")
            #expect(await service.blockedImports.count == 1)
        }
    }
}
