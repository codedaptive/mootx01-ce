import Testing
import Foundation
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import VaultKit
import VaultKitTestSupport

// Tests for VaultResidentService: the fence predicate, the inbound privacy gate, the label
// screen and the lineage-lookup abort. The suite's other tests are in the
// VaultResidentServiceTests+*.swift extensions beside this file; shared helpers are in
// VaultResidentServiceSupport.swift.
// Uses an in-memory estate and an in-memory vault (MemoryResidentVaultFiles), so no
// test touches a real file. The tests that need the real disk or the real clock are
// in Tests/Integration/VaultKitIntegrationTests/VaultResidentDisk*Tests.swift.

@Suite("VaultResidentService")
struct VaultResidentServiceTests {

    // MARK: - Helpers

    /// This test's vault. Swift Testing makes a new suite instance for each test, so
    /// every test starts with an empty vault of its own.
    let files = MemoryResidentVaultFiles()

    // MARK: - isVaultFenced: fence predicate

    @Test("isVaultFenced blocks non-public exportability")
    func fenceBlocksNonPublic() {
        #expect(isVaultFenced(exportability: .private_))
    }

    @Test("isVaultFenced allows public_ exportability")
    func fenceAllowsPublic() {
        #expect(!isVaultFenced(exportability: .public_))
    }

    // MARK: - Resident inbound privacy gate (K-240)

    private func assertMarkedNoteRejected(_ marker: String, changedPath: Bool = false) async throws {
        let vault = files.vaultURL
        let publicBody = "# Public gate control\nOrdinary public content."
        let protectedBody = "# Protected gate content\nMust not cross the resident inbound gate."
        files.write(publicBody, to: vault.appendingPathComponent("public.md"))
        let protectedURL = vault.appendingPathComponent("protected.md")
        let markedNote = "---\n\(marker)\n---\n\(protectedBody)"
        if !changedPath {
            files.write(markedNote, to: protectedURL)
        }
        let (kit, handle) = try await openEstate()
        let service = VaultResidentService(kit: kit, handle: handle, files: files,
                                           pollIntervalSeconds: 3600, estatePollSeconds: 3600, now: { Self.residentNow })
        try await service.start()
        if changedPath {
            files.write(markedNote, to: protectedURL)
            await service.checkVaultNow()
        }
        await service.stop()
        let rows = try await kit.drawers(in: handle, carryingLineages: [
            DrawerMapping.lineageID(forStableSourceKey: "public"),
            DrawerMapping.lineageID(forStableSourceKey: "protected")
        ])
        #expect(rows.contains { $0.content == publicBody }, "Public control must still import")
        #expect(!rows.contains { $0.content.contains("Protected gate content") },
                "Protected content imported despite \(marker)")
    }

    @Test func residentRejectsPrivateMarkedNote() async throws {
        try await assertMarkedNoteRejected("exportability: private")
    }

    @Test func residentRejectsRestrictedMarkedNote() async throws {
        try await assertMarkedNoteRejected("sensitivity: restricted")
    }

    @Test func residentRejectsSecretMarkedNote() async throws {
        try await assertMarkedNoteRejected("sensitivity: secret")
    }

    @Test func residentRejectsMarkedNoteOnVaultChange() async throws {
        try await assertMarkedNoteRejected("sensitivity: restricted", changedPath: true)
    }

    @Test func residentImportsPublicNoteUnchanged() async throws {
        let vault = files.vaultURL
        let body = "# Public unchanged\nOrdinary unmarked note."
        files.write(body, to: vault.appendingPathComponent("public.md"))
        let (kit, handle) = try await openEstate()
        let service = VaultResidentService(kit: kit, handle: handle, files: files,
                                           pollIntervalSeconds: 3600, estatePollSeconds: 3600, now: { Self.residentNow })
        try await service.start()
        await service.stop()
        let rows = try await kit.drawers(in: handle, carryingLineages: [
            DrawerMapping.lineageID(forStableSourceKey: "public")
        ])
        #expect(rows.count == 1)
        #expect(rows.first?.content == body)
    }

    // MARK: - Resident inbound label screen (K-261)
    //
    // A present, non-empty `sensitivity` or `exportability` label that DrawerMapping
    // does not recognise rejects the note. Absent or empty labels, and recognised
    // labels, import unchanged. Every case drives the real startup resync.

    /// A note the resident gate must still import. Its file stem is its stable source key.
    private struct GateControl: Sendable {
        let key: String
        /// The frontmatter block's lines, or nil for a note with no frontmatter block.
        let frontmatter: String?

        var body: String { "# Gate control \(key)\nOrdinary content." }

        var fileContents: String {
            guard let frontmatter else { return body }
            return "---\n\(frontmatter)\n---\n\(body)"
        }
    }

    /// Writes `protected.md` with `marker` in its frontmatter and writes each control.
    /// Runs the real startup resync: the protected body must not import, and every
    /// control must import with its body intact.
    private func assertUnrecognisedLabelRejected(
        _ marker: String, controls: [GateControl]
    ) async throws {
        let vault = files.vaultURL
        let protectedBody = "# Protected gate content\nMust not cross the resident inbound gate."
        files.write("---\n\(marker)\n---\n\(protectedBody)", to: vault.appendingPathComponent("protected.md"))
        for control in controls {
            files.write(control.fileContents, to: vault.appendingPathComponent("\(control.key).md"))
        }
        let (kit, handle) = try await openEstate()
        let service = VaultResidentService(kit: kit, handle: handle, files: files,
                                           pollIntervalSeconds: 3600, estatePollSeconds: 3600, now: { Self.residentNow })
        try await service.start()
        await service.stop()
        let keys = ["protected"] + controls.map(\.key)
        let rows = try await kit.drawers(in: handle, carryingLineages: keys.map {
            DrawerMapping.lineageID(forStableSourceKey: $0)
        })
        for control in controls {
            #expect(rows.contains { $0.content == control.body },
                    "Control \(control.key) must still import")
        }
        #expect(!rows.contains { $0.content.contains("Protected gate content") },
                "Protected content imported despite \(marker)")
    }

    @Test(arguments: [
        "sensitivity: Secret",
        "sensitivity: RESTRICTED",
        "sensitivity: 'secret'",
        "sensitivity: secret # keep out",
        "sensitivity: [secret]",
    ])
    func residentRejectsUnrecognisedSensitivityLabel(_ marker: String) async throws {
        try await assertUnrecognisedLabelRejected(marker, controls: [
            GateControl(key: "normal", frontmatter: "sensitivity: normal"),
            GateControl(key: "elevated", frontmatter: "sensitivity: elevated"),
            GateControl(key: "unlabelled", frontmatter: nil),
            GateControl(key: "emptylabel", frontmatter: "sensitivity:"),
        ])
    }

    @Test(arguments: ["exportability: Private", "exportability: PUBLIC"])
    func residentRejectsUnrecognisedExportabilityLabel(_ marker: String) async throws {
        try await assertUnrecognisedLabelRejected(marker, controls: [
            GateControl(key: "public", frontmatter: "exportability: public"),
            GateControl(key: "quotedempty", frontmatter: "exportability: \"\""),
            GateControl(key: "bareempty", frontmatter: "exportability:"),
            GateControl(key: "unlabelled", frontmatter: nil),
        ])
    }

    // MARK: - K-292 (R-230): mis-cased label keys
    //
    // The screen matches the exact lowercase keys `sensitivity` and `exportability`.
    // A key that differs from them only in case (`Sensitivity`, `EXPORTABILITY`) names
    // the same label to a reader, so R-230 rejects the note whatever its value, and
    // also when the exact lowercase key sits beside it. Exact lowercase keys are unchanged.

    @Test(arguments: [
        "Sensitivity: secret",
        "EXPORTABILITY: private",
        "Sensitivity: normal",
        "sensitivity: normal\nSensitivity: secret",
    ])
    func residentRejectsMisCasedLabelKey(_ marker: String) async throws {
        try await assertUnrecognisedLabelRejected(marker, controls: [
            GateControl(key: "unlabelled", frontmatter: nil),
            GateControl(key: "normal", frontmatter: "sensitivity: normal"),
            GateControl(key: "public", frontmatter: "exportability: public"),
        ])
    }

    @Test func residentRejectsWhitespaceOnlySensitivityLabel() async throws {
        try await assertUnrecognisedLabelRejected("sensitivity: \"  \"", controls: [
            GateControl(key: "normal", frontmatter: "sensitivity: normal"),
            GateControl(key: "unlabelled", frontmatter: nil),
        ])
    }

    // The lineage lookup is a fault point. When `drawers(in:carryingLineages:)` throws,
    // the import aborts before any note of the batch is written. This is green on the
    // current code: the abort is the `try await` inside the import's `do`. The
    // forwarding storage makes the failure real, rather than a stale or closed handle.

    @Test func residentAbortsBatchWhenLineageLookupFails() async throws {
        let vault = files.vaultURL
        let owner = OwnerCredentials(ownerIdentifier: "resident-tests-\(UUID())")
        let raw = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(
            storage: raw, owner: owner, now: Date(timeIntervalSince1970: 1_767_225_600))
        let fault = LineageLookupFault()
        let kit = GeniusLocusKit()
        let handle = try await kit.open(
            storage: LineageFaultStorage(base: raw, fault: fault), owner: owner,
            now: Date(timeIntervalSince1970: 1_767_225_600))
        let service = VaultResidentService(kit: kit, handle: handle, files: files,
                                           pollIntervalSeconds: 3600, estatePollSeconds: 3600, now: { Self.residentNow })
        try await service.start()   // disarmed: the vault is still empty
        files.write("# Batch public\nOrdinary public content.", to: vault.appendingPathComponent("public.md"))
        files.write("# Batch second\nOrdinary second content.", to: vault.appendingPathComponent("second.md"))
        await fault.arm()
        await service.checkVaultNow()
        let thrown = await fault.thrownCount
        await fault.disarm()
        await service.stop()
        #expect(thrown == 1, "The armed fault must hit the batch's lineage lookup exactly once")
        let rows = try await kit.drawers(in: handle, carryingLineages: [
            DrawerMapping.lineageID(forStableSourceKey: "public"),
            DrawerMapping.lineageID(forStableSourceKey: "second")
        ])
        #expect(rows.isEmpty, "A failed lineage lookup must abort the batch: no note imported")
    }
}
