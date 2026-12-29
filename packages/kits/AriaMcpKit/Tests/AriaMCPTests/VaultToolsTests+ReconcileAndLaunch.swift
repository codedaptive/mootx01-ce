// VaultToolsTests+ReconcileAndLaunch.swift: reconcile without a manifest, the legacy-manifest review gate, job launches and an unknown job id.
import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import VaultKit
import AriaMCPTestSupport
@testable import AriaMCP

extension VaultToolsTests {

    // MARK: - Reconcile / drift

    @Test func reconcileWithoutManifestIsAnErrorResult() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "v2-nomanifest"))
        let vault = makeVaultScratchDir(in: ScratchDirectory.active)
        try FileManager.default.createDirectory(
            at: vault, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: vault) }
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        let result = try await dispatcher.dispatch(
            name: "moot_vault_reconcile", arguments: vaultArgs(["vaultPath": vault.path]))
        let obj = try #require(result.objectValue)
        #expect(obj["isError"] == .bool(true))
        let error = try #require(obj["structuredContent"]?.objectValue?["error"]?.objectValue)
        #expect(error["code"] == .string("vault_manifest_missing"))
        #expect(error["message"] == .string("No export manifest is available; run moot_vault_export first."))
    }

    // MARK: - Legacy manifest and review gate

    /// Legacy manifest, part 1 (part 2, `legacyManifestModifiedNoteIsSurfacedAndApplyImportsIt`,
    /// is in Tests/Integration/AriaMCPIntegrationTests/VaultToolsTests+ManifestGates.swift:99): a legacy manifest (no `version` key) matching
    /// the disk exactly would hide every note (all hash equal, nothing surfaced).
    /// Prior hashes are unavailable after such a reset, so the safe classification
    /// is changed / needs review for every note, never "unchanged".
    @Test func legacyManifestSurfacesAllNotesAsNeedsReview() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "v2-legacy-dryrun"))
        let vault = makeVaultScratchDir(in: ScratchDirectory.active)
        try FileManager.default.createDirectory(at: vault, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: vault) }

        // Two hand-written notes on disk; the estate holds neither.
        for name in ["LegacyOne.md", "LegacyTwo.md"] {
            try "# \(name)".write(
                to: vault.appendingPathComponent(name), atomically: true, encoding: .utf8)
        }
        // Legacy manifest: stamps the CURRENT disk hashes, no `version` key —
        // exactly what a manifest reset leaves behind.
        let moot = vault.appendingPathComponent(".moot", isDirectory: true)
        try FileManager.default.createDirectory(at: moot, withIntermediateDirectories: true)
        try Data(#"{"exportedAt":"2026-01-01T00:00:00Z","noteCount":2,"files":{"LegacyOne.md":{"sha256":"3117681fd0e3ac05ef71d4b1c81cef76383d6357cc8a38694e81684bdf0d035b"},"LegacyTwo.md":{"sha256":"c433d9e16afc475df2a09d01b480a4f8924d537ddb5ee794c8da9e6830847fb2"}}}"#.utf8)
            .write(to: moot.appendingPathComponent("export-manifest.json"))

        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        let result = try await dispatcher.dispatch(
            name: "moot_vault_reconcile", arguments: vaultArgs(["vaultPath": vault.path]))
        let data = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)

        // The manifest diff itself shows zero drift — that is the trap. The
        // candidate listing (every note on a legacy manifest — VaultTools+ReconcileSnapshot.swift's
        // `reconcileSnapshot`, `candidatePaths = Set(current.keys)` when
        // `manifestCertifies` is false) is what surfaces the notes.
        #expect(data["added"] == .array([]))
        #expect(data["modified"] == .array([]))
        #expect(data["deleted"] == .array([]))
        let candidates = try #require(data["candidates"]?.arrayValue)
        #expect(candidates.count == 2)
        #expect(candidates[0].objectValue?["stable_source_key"] == .string("LegacyOne"))
        #expect(candidates[0].objectValue?["vault_path"] == .string("LegacyOne.md"))
        #expect(candidates[1].objectValue?["stable_source_key"] == .string("LegacyTwo"))
        #expect(candidates[1].objectValue?["vault_path"] == .string("LegacyTwo.md"))
        #expect(data["candidate_count"] == .integer(2))
        #expect(data["applied"] == nil)

        // Dry-run wrote nothing: estate empty, manifest still legacy on disk.
        let drawers = try await kit.recall(
            handle, RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured), now: pinnedCaptureInstant)
        #expect(drawers.isEmpty)
        let stillLegacy = try #require(try VaultExportManifest.read(vaultURL: vault))
        #expect(stillLegacy.version == nil, "dry-run must not rewrite the manifest")
    }

    // MARK: - Async vault import jobs

    @Test func import_returns_job_id_immediately() async throws {
        // An empty vault is sufficient — hashAllNotes returns zero and the
        // tool should return with a job_id before the background Task runs.
        let vault = makeVaultScratchDir(in: ScratchDirectory.active)
        try FileManager.default.createDirectory(at: vault, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: vault) }

        let kit = GeniusLocusKit()
        let handle = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "v2-async-import-quick"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        let result = try await dispatcher.dispatch(
            name: "moot_vault_import", arguments: vaultArgs(["vaultPath": vault.path]))
        let obj = try #require(result.objectValue)
        #expect(obj["isError"] == .bool(false))
        let data = try #require(obj["structuredContent"]?.objectValue?["data"]?.objectValue)
        #expect(data["job_id"]?.stringValue != nil)
        #expect(data["status"] == .string("running"))
        #expect(data["kind"] == nil)
        #expect(data["vault_path"] == nil)
        #expect(data["note_count"] == .integer(0))
    }

    // MARK: - Async vault export jobs

    @Test func export_returns_job_id_immediately() async throws {
        let vault = makeVaultScratchDir(in: ScratchDirectory.active)
        defer { try? FileManager.default.removeItem(at: vault) }

        let kit = GeniusLocusKit()
        let handle = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "v2-async-export-quick"))
        try await captureVaultNote(kit, handle, content: "Async export note.", room: "test")
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        let result = try await dispatcher.dispatch(
            name: "moot_vault_export", arguments: vaultArgs(["vaultPath": vault.path]))
        let obj = try #require(result.objectValue)
        #expect(obj["isError"] == .bool(false))
        let data = try #require(obj["structuredContent"]?.objectValue?["data"]?.objectValue)
        #expect(data["job_id"]?.stringValue != nil)
        #expect(data["status"] == .string("running"))
        #expect(data["kind"] == nil)
        #expect(data["vault_path"] == nil)
        #expect(data["scope"] == .string("exportable"))
    }

    // MARK: - Unknown job ID

    @Test func vault_job_unknown_id_returns_error() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "v2-unknown-job"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        let fakeID = UUID().uuidString
        let result = try await dispatcher.dispatch(
            name: "moot_vault_job", arguments: vaultArgs(["job_id": fakeID]))
        let obj = try #require(result.objectValue)
        #expect(obj["isError"] == .bool(true))
        // AriaV2VaultLifecycleAuthority.execute throws .unknownJob (a plain
        // Swift error, not AriaV2DataMobilityLower.Failure), which falls
        // through to AriaV2DataMobility.execute's generic catch — the same
        // shape a throwing preflight (see import_throwing_preflight_releases_slot)
        // hits, both surfacing the generic "mobility_unavailable" code.
        let error = try #require(obj["structuredContent"]?.objectValue?["error"]?.objectValue)
        #expect(error["code"] == .string("mobility_unavailable"))
    }
}
