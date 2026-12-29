import Testing
import Foundation
@testable import VaultKit

// VaultResidentService blocked import tests: rejected vault edits hold their path.
// Over 150 lines: one cohesive scenario set; its gate bodies and note helpers are shared by every test here.

extension VaultResidentServiceTests {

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
        files.write(edited, to: noteURL)
        await service.exportEstateNow()
        #expect(readVaultNote(noteURL) == edited,
                "A rejected vault edit must survive the estate poll byte-for-byte. Vault note: \(readVaultNote(noteURL))")
        return edited
    }

    @Test("A rejected vault edit survives the estate poll and is recorded once")
    func blockedImportSurvivesEstatePoll() async throws {
        try await withResidentGate(now: Self.residentNow) { service, kit, handle, vault in
            let (lineageID, noteURL) = try await seedAndExportGate(kit, handle, service, vault: vault)
            _ = try await rejectGateEdit(service, lineageID: lineageID, noteURL: noteURL)
            #expect(await service.blockedImports.count == 1,
                    "A standing rejection must be recorded once as a blocked import")
            #expect(await service.blockedImports.first?.vaultPath == gateNotePath(lineageID: lineageID),
                    "The blocked import must name the rejected note's vault-relative path")
            let believed = try await believedGateContents(kit, handle, lineageID: lineageID, now: Self.residentNow)
            #expect(believed == [Self.gateDocument(Self.gateOriginalBody)],
                    "A rejected edit must not reach the estate. Believed: \(believed)")
        }
    }

    @Test("Unmarking a rejected note imports its vault text and resumes the export")
    func blockedImportUnmarkingImportsAndResumesExport() async throws {
        try await withResidentGate(now: Self.residentNow) { service, kit, handle, vault in
            let (lineageID, noteURL) = try await seedAndExportGate(kit, handle, service, vault: vault)
            _ = try await rejectGateEdit(service, lineageID: lineageID, noteURL: noteURL)

            // Unmark: the same identity with no rejecting label, and a new body.
            let unmarked = gateNoteFile(lineageID: lineageID, labels: [], body: Self.gateUnmarkedBody)
            files.write(unmarked, to: noteURL)
            await service.exportEstateNow()
            let believed = try await believedGateContents(kit, handle, lineageID: lineageID, now: Self.residentNow)
            #expect(believed == [Self.gateDocument(Self.gateUnmarkedBody)],
                    "The unmarked vault text must import as a vault-side change. Believed: \(believed)")

            _ = try await captureGateDrawer(kit, handle, body: Self.gateEstateEdit, lineageID: lineageID, now: Date(timeIntervalSince1970: 1_750_000_001))
            await service.exportEstateNow()
            let vaultText = readVaultNote(noteURL)
            #expect(vaultText.contains(Self.gateEstateEdit),
                    "The export must resume once the hold ends. Vault note: \(vaultText)")
        }
    }

    @Test("A standing rejection is recorded once: a re-screen adds nothing, a new rejected text adds one")
    func blockedImportRecordedOncePerStandingRejection() async throws {
        try await withResidentGate(now: Self.residentNow) { service, kit, handle, vault in
            let (lineageID, noteURL) = try await seedAndExportGate(kit, handle, service, vault: vault)
            let rejected = try await rejectGateEdit(service, lineageID: lineageID, noteURL: noteURL)

            // No change on either side: neither tick records the standing rejection again.
            await service.exportEstateNow()
            await service.checkVaultNow()
            #expect(readVaultNote(noteURL) == rejected,
                    "With no change, the export must leave the rejected note unchanged. Vault note: \(readVaultNote(noteURL))")
            #expect(await service.blockedImports.count == 1,
                    "With no change since the rejection, the count must stay at one")

            // Re-save the same rejected text: a re-screen of identical text records nothing new.
            files.write(rejected, to: noteURL)
            await service.checkVaultNow()
            #expect(await service.blockedImports.count == 1,
                    "Re-screening the same rejected text must record nothing new")

            // A different rejected text at the same path is one more standing rejection.
            let further = gateNoteFile(lineageID: lineageID, labels: ["exportability: private"],
                                       body: Self.gateFurtherRejectedBody)
            files.write(further, to: noteURL)
            await service.checkVaultNow()
            #expect(await service.blockedImports.count == 2,
                    "A different rejected text must record one more blocked import")
            await service.exportEstateNow()
            #expect(readVaultNote(noteURL) == further,
                    "The further rejected text must survive the estate poll. Vault note: \(readVaultNote(noteURL))")
        }
    }

    @Test("A rejected note holds only its own path: a sibling note still exports the estate edit")
    func blockedImportHoldsOnlyItsOwnPath() async throws {
        try await withResidentGate(now: Self.residentNow) { service, kit, handle, vault in
            let (aLineage, aURL) = try await seedAndExportGate(kit, handle, service, vault: vault)
            let sibling = try await captureGateDrawer(
                kit, handle, body: Self.gateSiblingBody, heading: Self.gateSiblingHeading, now: Date(timeIntervalSince1970: 1_750_000_001))
            await service.exportEstateNow()
            let siblingSlug = DrawerMapping.slug(from: Self.gateSiblingHeading, id: sibling.lineageID)
            let bURL = vault.appendingPathComponent("gate/conflicts/\(siblingSlug).md")
            try #require(readVaultNote(bURL).contains(Self.gateSiblingBody),
                         "Setup: the estate poll must export the sibling gate drawer")

            let rejectedA = gateNoteFile(lineageID: aLineage, labels: ["exportability: private"],
                                         body: Self.gateRejectedBody)
            files.write(rejectedA, to: aURL)
            _ = try await captureGateDrawer(
                kit, handle, body: Self.gateEstateEdit, lineageID: sibling.lineageID, heading: Self.gateSiblingHeading, now: Date(timeIntervalSince1970: 1_750_000_002))
            await service.exportEstateNow()

            #expect(readVaultNote(bURL).contains(Self.gateEstateEdit),
                    "The sibling note on another path must export the estate edit. Vault note: \(readVaultNote(bURL))")
            #expect(readVaultNote(aURL) == rejectedA,
                    "The rejected note must stay unchanged while its sibling exports. Vault note: \(readVaultNote(aURL))")
            #expect(await service.blockedImports.map(\.vaultPath) == [gateNotePath(lineageID: aLineage)],
                    "Only the rejected note's path may be recorded as a blocked import")
        }
    }

    @Test("A blocked import records the note's vault path and detection time")
    func blockedImportRecordCarriesPathAndDetectionTime() async throws {
        try await withResidentGate(now: Self.residentNow) { service, kit, handle, vault in
            let (lineageID, noteURL) = try await seedAndExportGate(kit, handle, service, vault: vault)
            let rejected = gateNoteFile(lineageID: lineageID, labels: ["exportability: private"],
                                        body: Self.gateRejectedBody)
            files.write(rejected, to: noteURL)
            await service.checkVaultNow()

            let record = try #require(await service.blockedImports.first,
                                      "The rejection must record a blocked import")
            #expect(await service.blockedImports.count == 1)
            #expect(record.vaultPath == gateNotePath(lineageID: lineageID),
                    "vaultPath must be the vault-relative path with its .md extension")
            #expect(record.vaultPath.hasSuffix(".md"))
            #expect(record.detectedAt == Self.residentNow,
                    "detectedAt must be the service clock's instant at detection")
            #expect(Mirror(reflecting: record).children.map { $0.label } == ["vaultPath", "detectedAt", "reason"],
                    "The record must carry exactly vaultPath, detectedAt and its reason, with no note text (S-545)")
            #expect(record.reason == .screenRejected)
            #expect(record == BlockedVaultImport(vaultPath: record.vaultPath, detectedAt: record.detectedAt))
            #expect(record != BlockedVaultImport(vaultPath: "other/Note.md", detectedAt: record.detectedAt))
        }
    }

    @Test("A rejection made while stopped is held by the startup export, and recorded once across restarts")
    func blockedImportHoldsAcrossRestart() async throws {
        try await withResidentGate(now: Self.residentNow) { service, kit, handle, vault in
            let (lineageID, noteURL) = try await seedAndExportGate(kit, handle, service, vault: vault)
            await service.stop()
            let rejected = gateNoteFile(lineageID: lineageID, labels: ["exportability: private"],
                                        body: Self.gateRejectedBody)
            files.write(rejected, to: noteURL)

            try await service.start()
            #expect(readVaultNote(noteURL) == rejected,
                    "The startup export must leave the rejected note unchanged. Vault note: \(readVaultNote(noteURL))")
            #expect(await service.blockedImports.count == 1,
                    "The startup resync must record the standing rejection once")

            await service.stop()
            try await service.start()
            #expect(readVaultNote(noteURL) == rejected,
                    "A second startup must leave the rejected note unchanged. Vault note: \(readVaultNote(noteURL))")
            #expect(await service.blockedImports.count == 1,
                    "A restart with no edit must record nothing new")
        }
    }

    @Test("Every screen rejection reason holds its path", arguments: [
        "exportability: private",
        "sensitivity: secret",
        "Sensitivity: normal",
        "exportability: PUBLIC",
    ])
    func blockedImportHoldsForEveryRejectionReason(_ label: String) async throws {
        try await withResidentGate(now: Self.residentNow) { service, kit, handle, vault in
            let (lineageID, noteURL) = try await seedAndExportGate(kit, handle, service, vault: vault)
            _ = try await rejectGateEdit(service, lineageID: lineageID, noteURL: noteURL, labels: [label])
            #expect(await service.blockedImports.count == 1,
                    "The rejection by `\(label)` must be recorded once as a blocked import")
        }
    }
}
