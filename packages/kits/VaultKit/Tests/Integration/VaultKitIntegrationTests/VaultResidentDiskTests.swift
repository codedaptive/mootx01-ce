import Testing
import Foundation
import GeniusLocusKit
@testable import VaultKit

// Integration tests for VaultWatcher and VaultResidentService on a real temp vault
// directory (rule 11: a unit test touches no real file). Each test in this suite needs the real
// disk or the real clock: it writes and reads real files, reads real modification
// dates or permissions, runs a public-init service or VaultBridge on disk, or waits on
// real timers and sleeps. The resident tests that run on an in-memory vault are in
// Tests/VaultKitTests/VaultResidentServiceTests*.swift.
//
// This file holds the suite's declaration and its shared helpers; the tests are in
// VaultResidentDisk*Tests.swift beside it.

@Suite("VaultResidentService (disk)")
struct VaultResidentDiskTests {

    // MARK: - Helpers

    func openEstate() async throws -> (GeniusLocusKit, EstateHandle) {
        try await openResidentTestEstate(ownerPrefix: "resident-tests")
    }

    func makeTempVault(suffix: String = "") -> URL {
        let url = FileManager.default.temporaryDirectory
            .appendingPathComponent("resident-test-\(UUID().uuidString)\(suffix)", isDirectory: true)
        try? FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
        return url
    }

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

    /// Default heading for the gate notes. The rename case overrides it because
    /// changing this heading changes the exported path.
    static let gateHeading = "# Conflict gate note"
    static let gateOriginalBody = "Estate original body."
    static let gateEstateEdit = "Estate edit text."
    static let gateVaultEdit = "Vault edit text."
    /// The resident clock and recall instant: after the estate's open and every gate capture,
    /// so the service's writes and the recalls follow the data each test writes.
    static let residentNow = Date(timeIntervalSince1970: 1_790_000_000)

    /// The whole gate note for a body: the heading, a newline, then the body.
    static func gateDocument(_ body: String) -> String {
        gateHeading + "\n" + body
    }

    /// Starts a resident service over a fresh vault and estate, runs `body`, and stops
    /// the service on every path. The default intervals are long, so a test drives its
    /// ticks by hand; a timed-tick test passes short ones to run the real timer loops.
    /// `now` is the service clock's fixed instant.
    func withResidentGate(
        pollIntervalSeconds: Int = 3600, estatePollSeconds: Int = 3600, now: Date,
        _ body: (VaultResidentService, GeniusLocusKit, EstateHandle, URL) async throws -> Void
    ) async throws {
        let vault = makeTempVault(suffix: "-conflict-gate")
        defer { try? FileManager.default.removeItem(at: vault) }
        let (kit, handle) = try await openEstate()
        let service = VaultResidentService(kit: kit, handle: handle, vaultURL: vault,
                                           pollIntervalSeconds: pollIntervalSeconds,
                                           estatePollSeconds: estatePollSeconds, now: { now })
        try await service.start()
        do {
            try await body(service, kit, handle, vault)
        } catch {
            await service.stop()
            throw error
        }
        await service.stop()
    }

    /// Captures a drawer in wing `gate`, room `conflicts`, public unless `exportability`
    /// says otherwise. A `lineageID` supersedes that lineage; overriding `heading`
    /// changes its exported path. `now` is the fixed instant for this write.
    func captureGateDrawer(
        _ kit: GeniusLocusKit, _ handle: EstateHandle, body: String, lineageID: UUID? = nil,
        heading: String = Self.gateHeading, exportability: AdjectiveExportability = .public_,
        now: Date
    ) async throws -> Drawer {
        try await kit.capture(handle, CaptureFrame(
            content: heading + "\n" + body,
            channel: .typed,
            room: "conflicts",
            latticeAnchor: LatticeAnchor(udcCode: "000"),
            addedBy: "conflict-gate",
            embeddingModelID: "test-v1",
            lineageID: lineageID,
            exportability: exportability,
            wing: "gate"
        ), now: now)
    }

    /// The exported note's vault-relative path, `<wing>/<room>/<slug>.md`, the stable
    /// source key the exporter writes. The slug comes from the first heading.
    func gateNotePath(lineageID: UUID) -> String {
        "gate/conflicts/\(DrawerMapping.slug(from: Self.gateHeading, id: lineageID)).md"
    }

    /// Reads a vault note. An unreadable note reads as empty, so the content check fails.
    func readVaultNote(_ url: URL) -> String {
        (try? String(contentsOf: url, encoding: .utf8)) ?? ""
    }

    /// Replaces the gate body in a vault note. The frontmatter (moot_id, wing, room) and
    /// the heading stay as the exporter wrote them.
    func editVaultGateBody(_ url: URL, to body: String) throws {
        try replaceVaultText(url, Self.gateOriginalBody, with: body)
    }

    /// Replaces `old` with `new` in a vault note, leaving the rest of the file as it is.
    /// The precondition fails when `old` is absent, so an edit cannot silently miss.
    func replaceVaultText(_ url: URL, _ old: String, with new: String) throws {
        let text = try String(contentsOf: url, encoding: .utf8)
        try #require(text.contains(old), "Setup: the vault note must contain \(old). Vault note: \(text)")
        try text.replacingOccurrences(of: old, with: new)
            .write(to: url, atomically: true, encoding: .utf8)
    }

    /// The content of every estate drawer in `lineageID` recalled at `now`, the recall instant.
    func believedGateContents(
        _ kit: GeniusLocusKit, _ handle: EstateHandle, lineageID: UUID, now: Date
    ) async throws -> [String] {
        let drawers = try await kit.recall(handle, RecallFrame(
            filterChain: [.any([.unconfirmed, .userConfirmed, .automatedConfirmedOnly]), .currentlyBelieve],
            hydrationLevel: .full,
            limit: 100
        ), now: now)
        return drawers.filter { $0.lineageID == lineageID }.map(\.content)
    }

    /// Seeds one public gate drawer, exports it with one estate poll, and returns its
    /// lineage and the exported note's location. The precondition reads the note the
    /// export wrote, so a failed export fails here, not later.
    func seedAndExportGate(
        _ kit: GeniusLocusKit, _ handle: EstateHandle, _ service: VaultResidentService, vault: URL
    ) async throws -> (lineageID: UUID, noteURL: URL) {
        let seed = try await captureGateDrawer(kit, handle, body: Self.gateOriginalBody, now: Date(timeIntervalSince1970: 1_750_000_000))
        await service.exportEstateNow()
        let noteURL = vault.appendingPathComponent(gateNotePath(lineageID: seed.lineageID))
        try #require(readVaultNote(noteURL).contains(Self.gateOriginalBody),
                     "Setup: the estate poll must export the public gate drawer")
        return (seed.lineageID, noteURL)
    }
}
